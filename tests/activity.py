"""SPEC-009 browser tests with a controlled clock."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
from playwright.sync_api import sync_playwright, expect
from agents import dashboard, CLI
from urllib.parse import urlsplit


def put(root, key, state, kind="task"):
    data = dict(version=1, id=key, type=kind, title="PRIVATE_TITLE")
    if state is not None:
        data["status"] = state
    (root / (key + ".md")).write_text("---\nathanor: " + json.dumps(data) + "\n---\n")


def exercise(p, url, root):
    def refresh():
        with p.expect_response("**/api/project"):
            p.click("#refresh")
        expect(p.locator("#refresh")).to_be_enabled()

    put(root, "A", "Review")
    put(root, "B", None)
    p.clock.install()
    p.goto(url)
    p.click("#activity")
    view = p.locator("#activity-view")
    expect(view).to_contain_text("Baseline")
    p.clock.fast_forward(3600000)
    refresh()
    p.locator("#intervention").select_option(label="Review")
    expect(view).to_contain_text("1h 0m")
    view.get_by_role("button", name="A", exact=True).first.click()
    expect(p.locator("#detail")).to_be_visible()
    p.keyboard.press("Escape")
    put(root, "A", "Done")
    put(root, "C", "Done", "spec")
    (root / "B.md").unlink()
    refresh()
    p.locator("#completion").select_option(label="Done")
    expect(p.locator("#throughput")).to_have_text("1")
    expect(view).to_contain_text("Removed")
    expect(view).to_contain_text("Added")
    put(root, "A", "Review")
    refresh()
    (root / "A.md").write_text("---\nathanor: [\n---\n")
    refresh()
    expect(view).to_contain_text("Skipped")
    put(root, "A", "Done")
    refresh()
    expect(p.locator("#throughput")).to_have_text("2")
    p.locator("#activity-type").select_option(label="spec")
    expect(p.locator("#throughput")).to_have_text("0")
    assert p.evaluate("document.documentElement.scrollWidth <= innerWidth")
    p.reload()
    p.click("#activity")
    p.locator("#completion").select_option(label="Done")
    expect(p.locator("#throughput")).to_have_text("2")
    stored = p.evaluate("JSON.stringify(localStorage)")
    assert "PRIVATE_TITLE" not in stored
    p.route("**/api/project", lambda r: r.fulfill(status=503), times=1)
    refresh()
    assert p.evaluate("JSON.stringify(localStorage)") == stored
    refresh()
    p.evaluate("""() => {
        const key = localStorage.key(0);
        const baseline = JSON.parse(localStorage.getItem(key))[0];
        const rows = Array.from({length:100}, (_,i)=>({...baseline,at:i+1}));
        localStorage.setItem(key, JSON.stringify(rows));
    }""")
    refresh()
    assert p.evaluate("JSON.parse(localStorage.getItem(localStorage.key(0))).length") == 100
    assert p.evaluate("JSON.parse(localStorage.getItem(localStorage.key(0)))[0].at") == 2
    assert p.evaluate("JSON.parse(localStorage.getItem(localStorage.key(0))).at(-1).at") > 100
    p.evaluate("localStorage.setItem(localStorage.key(0), 'invalid')")
    refresh()
    expect(view).to_contain_text("Storage unavailable")
    p.once("dialog", lambda d: d.accept())
    p.click("#clear-history")
    expect(view).to_contain_text("No samples")
    assert p.evaluate("localStorage.length") == 0
    p.evaluate("() => { Storage.prototype.setItem = () => { throw Error('quota'); }; }")
    refresh()
    expect(view).to_contain_text("No sample saved")
    p.add_init_script("Object.defineProperty(window,'localStorage',{get(){throw Error('denied')}})")
    p.reload()
    p.click("#activity")
    expect(view).to_contain_text("Storage unavailable")
    p.click("#browse")
    expect(p.locator("#rows button")).to_have_count(2)


with sync_playwright() as api:
    browser = api.chromium.launch(executable_path=shutil.which("chromium"))
    for width in (375, 1280):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            subprocess.run(["git", "init", "-q", root], check=True)
            page = browser.new_page(viewport={"width": width, "height": 850})
            page.set_default_timeout(4000)
            with dashboard(root, "--agents") as default:
                page.goto(default)
                expect(page.locator("#workspace")).to_be_visible()
                assert page.evaluate("localStorage.length") == 0
            with dashboard(root, "--history") as url:
                exercise(page, url, root)
            page.close()
    with tempfile.TemporaryDirectory() as tmp:
        a, b = Path(tmp)/"a", Path(tmp)/"b"
        for root in (a,b):
            subprocess.run(["git","init","-q",root],check=True)
        put(a,"X","Choose status")
        put(a,"Y","Choose status (declared)")
        put(b,"X","Review")
        page = browser.new_page()
        with dashboard(a,"--history") as url:
            page.goto(url)
            page.click("#activity")
            expect(page.locator("#completion option")).to_have_text(
                ["Choose status","Choose status (declared)","Choose status (declared) (declared)"])
            saved = page.evaluate("JSON.stringify(localStorage)")
        other = subprocess.Popen([CLI,"serve",b,"--history","--port",str(urlsplit(url).port)],stdout=subprocess.PIPE,text=True)
        try:
            assert other.stdout.readline().strip() == url
            page.reload()
            page.click("#activity")
            assert page.evaluate("localStorage.length") == 2
            page.once("dialog",lambda d:d.accept())
            page.click("#clear-history")
            assert page.evaluate("JSON.stringify(localStorage)") == saved
        finally:
            other.terminate()
            other.wait(timeout=5)
        page.close()
    browser.close()
print("Activity checks passed")
