"""Run with Python Playwright, Chromium and a debug build on Unix."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
from urllib.error import HTTPError
from urllib.request import Request, urlopen

from playwright.sync_api import expect, sync_playwright
from agents import dashboard, get


def delivery(url, key, code=200, **headers):
    req = Request(url + "api/delivery", headers={"X-Athanor-Request": "model",
                  "X-Athanor-Snapshot": key, **headers})
    try:
        with urlopen(req, timeout=13) as response:
            assert code == response.status
            raw = response.read()
            assert b"SECRET" not in raw
            return json.loads(raw)
    except HTTPError as e:
        assert e.code == code


def sample(n):
    head = "a" * 40
    checks = [{"__typename": "CheckRun", "status": "COMPLETED", "conclusion": "FAILURE"},
              {"__typename": "StatusContext", "state": "SUCCESS"}]
    commit = dict(oid=head, statusCheckRollup=dict(contexts=dict(totalCount=2, nodes=checks)))
    reviews = [dict(state="APPROVED", commit=dict(oid=head)),
               dict(state="CHANGES_REQUESTED", commit=dict(oid="b" * 40))]
    return dict(number=n, headRefName="<img src=x>", baseRefName="main", headRefOid=head,
                state={2: "MERGED", 3: "CLOSED"}.get(n, "OPEN"), isDraft=n == 4,
                reviews=dict(totalCount=2, nodes=reviews), body="SECRET",
                commits=dict(nodes=[dict(commit=commit)]))


with tempfile.TemporaryDirectory() as tmp:
    base = Path(tmp)
    root = base / "repo"
    subprocess.run(["git", "init", "-q", root], check=True)
    gh = base / "gh"
    gh.write_text("""#!/usr/bin/env python3
import sys,pathlib
p=pathlib.Path(__file__).parent
assert sys.argv[1:3] == ["api","graphql"]
assert "github.com" in sys.argv and "owner=owner" in sys.argv and "repo=repo" in sys.argv
with (p/"args").open("a") as f: print(repr(sys.argv),file=f)
value=(p/"response").read_text()
if value=="timeout":
    import time
    time.sleep(15)
print(value)
""")
    gh.chmod(0o700)
    os.environ["PATH"] = tmp + os.pathsep + os.environ["PATH"]
    for n in range(15):
        fields = dict(version=1, id=f"T{n}", title="Test", type="task", status="work",
                      github={"pull_request": "SECRET" if not n else min(n, 13)})
        (root / f"{n}.md").write_text("---\nathanor: " + json.dumps(fields) + "\n---\n")
    repository = dict(nameWithOwner="owner/repo", **{f"p{i}": sample(i) for i in range(1, 13)})
    repository["p5"]["reviews"]["totalCount"] = 31
    repository["p6"]["commits"]["nodes"][0]["commit"]["oid"] = "c" * 40
    repository["p7"]["reviews"] = dict(totalCount=0, nodes=[])
    repository["p7"]["commits"]["nodes"][0]["commit"]["statusCheckRollup"] = None
    response = base / "response"
    response.write_text(json.dumps({"data": {"repository": repository}}))
    with dashboard(root, "--agents") as url:
        delivery(url, get(url)["snapshot"], 404)
    with dashboard(root, "--github", "owner/repo") as url:
        project = get(url)
        assert "assignments" not in project
        token = project["snapshot"]
        for route, method, status in (("agents", "GET", 404), ("delivery", "GET", 409), ("delivery", "POST", 405)):
            try:
                urlopen(Request(url + "api/" + route, method=method, headers={"X-Athanor-Request": "model"}))
                raise AssertionError("unexpected access")
            except HTTPError as error:
                assert error.code == status
        delivery(url, "unknown", 409)
        delivery(url, token, 403, Origin="https://other.example")
        data = delivery(url, token)
        assert delivery(url, token) == data
        args = (base / "args").read_text()
        assert len(args.splitlines()) == 1 and "p13:" not in args
        assert data["coverage"] == "partial"
        assert data["invalid"] == ["T0"]
        rows = data["pulls"]
        assert [r["state"] for r in rows[:4]] == ["OPEN", "MERGED", "CLOSED", "DRAFT"]
        assert rows[0]["checks"] == {"FAILURE": 1, "SUCCESS": 1}
        assert rows[0]["reviews"] == {"APPROVED": 1} and rows[0]["earlier"] == 1
        assert rows[4]["partial"] and rows[5]["state"] == "UNAVAILABLE"
        assert rows[6]["checks"] == {} and rows[6]["reviews"] == {}
        assert rows[-1]["sources"] == ["T13", "T14"]
        original = response.read_text()
        for invalid in (original.ljust(2 * 1024 * 1024 + 1), "timeout"):
            response.write_text(invalid)
            assert delivery(url, get(url)["snapshot"])["coverage"] == "unavailable"
        response.write_text(original)
        with sync_playwright() as pw:
            browser = pw.chromium.launch(executable_path=shutil.which("chromium"))
            for width in [375, 1280]:
                page = browser.new_page(viewport={"width": width, "height": 850})
                page.set_default_timeout(4000)
                page.goto(url)
                page.click("#delivery")
                panel = page.locator("#delivery-view")
                expect(panel).to_contain_text("MERGED")
                assert not panel.locator("img").count()
                assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")
                panel.get_by_role("button", name="T1", exact=True).click()
                expect(page.locator("#detail")).to_contain_text("FAILURE")
                page.keyboard.press("Escape")
                saved = response.read_text()
                response.write_text("SECRET")
                page.click("#refresh")
                expect(panel).to_contain_text("Unavailable")
                expect(panel).not_to_contain_text("MERGED")
                response.write_text(saved)
                page.close()
            with dashboard(root,"--agents","--github","owner/repo") as both:
                page = browser.new_page()
                page.goto(both)
                page.click("#delivery")
                page.click("#agents")
                expect(page.locator("#delivery-view")).to_be_hidden()
                expect(page.locator("#agent-view")).to_be_visible()
            browser.close()
print("Delivery checks passed")
