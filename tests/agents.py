"""SPEC-007 Unix process and browser tests. Requires websockets 16 and Playwright."""
from concurrent.futures import ThreadPoolExecutor
from contextlib import contextmanager
from datetime import datetime, timezone
import os
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
import threading
import time
from urllib.request import Request, urlopen

from playwright.sync_api import expect, sync_playwright
from websockets.sync.server import unix_serve
from websockets.exceptions import ConnectionClosed

CLI = Path(os.getenv("CARGO_TARGET_DIR", "target")).resolve() / "debug" / "athanor"


@contextmanager
def dashboard(root, *flags):
    p = subprocess.Popen([CLI, "serve", root, "--port", "0", *flags],
                         stdout=subprocess.PIPE, text=True)
    try:
        url = p.stdout.readline().strip()
        assert url
        yield url
    finally:
        p.terminate()
        p.wait(timeout=5)


def get(url, snapshot=None):
    headers = {"X-Athanor-Request": "model"}
    if snapshot:
        headers["X-Athanor-Snapshot"] = snapshot
    with urlopen(Request(url + ("api/agents" if snapshot else "api/project"),
                         headers=headers), timeout=8) as response:
        raw = response.read()
        assert b"PRIVATE" not in raw
        return json.loads(raw)


def exercise(root, socket):
    task = root / "t.md"
    def declare(role):
        task.write_text("""---
athanor:
  version: 1
  id: T
  type: task
  title: Work
  agents:
    - {provider: codex, thread_id: a, role: '%s'}
    - {provider: codex, thread_id: PRIVATE}
---
""" % role)
    declare("Review")
    nested = root / "nested"
    nested.mkdir()
    (nested / ".git").mkdir()
    (root / "escape").symlink_to(root.parent)
    module = root / "module"
    module.mkdir()
    subprocess.run(["git", "-C", root, "update-index", "--add", "--cacheinfo",
                    "160000", "1" * 40, "module"], check=True)
    calls = []
    mode = "complete"
    states = {"a": ["active", ["waitingOnUserInput", "future", "waitingOnApproval"]],
              "b": ["idle", []], "c": ["active", []], "d": ["systemError", []],
              "e": ["notLoaded", []], "f": ["active", ["future"]]}
    excluded = {"PRIVATE1": nested, "PRIVATE2": root.parent, "PRIVATE3": root / "escape",
                "PRIVATE4": root / "missing", "PRIVATE5": "relative", "PRIVATE6": module}

    def serve(ws):
        try:
            for message in ws:
                req = json.loads(message)
                method = req["method"]
                calls.append(method)
                if method == "initialized":
                    continue
                if method == "initialize":
                    if mode == "down":
                        return
                    if mode == "malformed":
                        ws.send("{")
                        return
                    if mode == "timeout":
                        time.sleep(6)
                        return
                    if mode == "slow":
                        time.sleep(.5)
                    ws.send(json.dumps({"method": "approval", "id": 999}))
                    ws.send(json.dumps({"method": "event"}))
                    ws.send(json.dumps({"id": -1, "result": {}}))
                    result = {"userAgent": "fake"}
                elif method == "thread/loaded/list":
                    page = req["params"].get("cursor")
                    result = {"data": ["a", "a"] if not page else list(states) + list(excluded),
                              "nextCursor": "next" if not page or mode == "loop" else None}
                    if mode == "empty":
                        result = {"data": [], "nextCursor": None}
                else:
                    assert method == "thread/read"
                    key = req["params"]["threadId"]
                    assert req["params"]["includeTurns"] is False and key != "PRIVATE"
                    if mode == "partial" and key == "b":
                        ws.send(json.dumps({"id": req["id"], "error": {"message": "PRIVATE"}}))
                        continue
                    status, flags = states.get(key, ["idle", []])
                    result = {"thread": {"id": key, "cwd": str(excluded.get(key, root)),
                              "preview": "PRIVATE", "agentNickname": "<img src=x>",
                              "model": "demo", "updatedAt": 1700000000,
                              "status": {"type": status, "activeFlags": flags}}}
                ws.send(json.dumps({"id": req["id"], "result": result}))
        except ConnectionClosed:
            pass

    with unix_serve(serve, str(socket)) as server, dashboard(root, "--codex-socket", socket) as url:
        threading.Thread(target=server.serve_forever, daemon=True).start()
        old = get(url)["snapshot"]
        declare("Build")
        new = get(url)["snapshot"]
        mode = "slow"
        with ThreadPoolExecutor(2) as pool:
            first, second = pool.map(lambda key: get(url, key), [old, new])
        assert calls.count("initialize") == 1 and calls.count("thread/read") == 12
        assert first["assignments"][0]["role"] == "Review"
        assert second["assignments"][0]["role"] == "Build"
        assert [t["id"] for t in first["threads"]] == list("acdefb")
        assert [t["activity"] for t in first["threads"]] == [
            "waiting", "working", "error", "unknown", "unknown", "idle"]
        for mode, expected in [("loop", "partial"), ("partial", "partial"),
                               ("down", "unavailable"), ("malformed", "unavailable"),
                               ("empty", "complete")]:
            response = get(url, new)
            assert response["coverage"] == expected
            if mode == "empty":
                assert not response["threads"]
        mode = "timeout"
        started = time.monotonic()
        with ThreadPoolExecutor(1) as pool:
            slow = pool.submit(get, url, new)
            time.sleep(.25)
            assert get(url)["snapshot"] and not slow.done()
            assert slow.result()["coverage"] == "unavailable"
        assert time.monotonic() - started < 5.5
        mode = "complete"
        socket.parent.chmod(0o755)
        assert get(url, new)["coverage"] == "unavailable"
        socket.parent.chmod(0o700)
        mode = "complete"
        moved = root.with_name("original")
        replacement = root.with_name("replacement")
        subprocess.run(["git", "init", "-q", replacement], check=True)
        root.rename(moved)
        root.symlink_to(replacement)
        assert get(url, new)["coverage"] == "unavailable"
        root.unlink()
        moved.rename(root)
        alias = socket.with_name("alias")
        alias.symlink_to(socket)
        with dashboard(root, "--codex-socket", alias) as unsafe:
            assert get(unsafe, get(unsafe)["snapshot"])["coverage"] == "unavailable"
        with sync_playwright() as api, dashboard(root, "--agents") as offline:
            browser = api.chromium.launch(executable_path=shutil.which("chromium"))
            for width in (375, 1280):
                declare("Build")
                p = browser.new_page(viewport={"width": width, "height": 850})
                p.set_default_timeout(4000)
                p.clock.install()
                polls = []
                p.on("request", lambda req: polls.append(req.url) if req.url.endswith("/api/agents") else None)
                p.goto(offline)
                p.click("#agents")
                panel = p.locator("#agent-view")
                expect(panel).to_contain_text("Unavailable")
                expect(panel).to_contain_text("Build")
                assert not polls and not panel.get_by_text("Retry").is_visible()
                p.goto(url)
                p.fill("#query", "Work")
                p.click("#rows button")
                p.locator("#detail").get_by_role("button", name="Build").first.press("Enter")
                expect(panel).to_be_visible()
                expect(panel).to_contain_text("approval")
                expect(panel).to_contain_text("input")
                assert not panel.locator("img").count()
                assert p.evaluate("document.documentElement.scrollWidth <= innerWidth")
                p.get_by_role("checkbox").check()
                expect(panel).not_to_contain_text("Unassigned")
                p.get_by_role("checkbox").uncheck()
                panel.get_by_role("button", name="T · Build").first.click()
                p.keyboard.press("Escape")
                p.click("#browse")
                expect(p.locator("#query")).to_have_value("Work")
                p.click("#agents")
                mode = "down"
                p.clock.fast_forward(16000)
                expect(panel).to_contain_text("Stale")
                declare("Changed")
                p.click("#refresh")
                expect(panel).to_contain_text("Changed")
                expect(panel).to_contain_text("Unavailable")
                expect(panel).not_to_contain_text("Build")
                mode = "complete"
                panel.get_by_text("Retry").click()
                expect(panel).to_contain_text("Working")
                expect(p.locator("#agents")).to_contain_text("1 waiting")
                p.evaluate("Object.defineProperty(document,'hidden',{value:true,configurable:true})")
                before = len(polls)
                p.clock.fast_forward(31000)
                expect(panel).to_contain_text("Stale")
                expect(p.locator("#agents")).not_to_contain_text("1 waiting")
                assert len(polls) == before
                declare("Hidden refresh")
                p.click("#refresh")
                expect(panel).to_contain_text("Hidden refresh")
                expect(panel).not_to_contain_text("Changed")
                assert len(polls) == before
                mode = "empty"
                # The Rust process uses real time. Resynchronise before its next timestamp.
                p.clock.set_system_time(datetime.now(timezone.utc))
                p.evaluate("delete document.hidden; document.dispatchEvent(new Event('visibilitychange'))")
                expect(panel).to_contain_text("0 waiting")
                expect(panel).not_to_contain_text("Working")
                mode = "complete"
                p.close()
            browser.close()
        server.shutdown()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        base = Path(tmp).resolve()
        root = base / "project"
        subprocess.run(["git", "init", "-q", root], check=True)
        exercise(root, base / "control.sock")
    print("SPEC-007 process and browser checks passed")
