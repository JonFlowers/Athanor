"""SPEC-006 browser acceptance. Run after cargo build with Python Playwright."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

from playwright.sync_api import expect, sync_playwright

CLI = Path(os.getenv("CARGO_TARGET_DIR", "target")).resolve() / "debug" / (
    "athanor.exe" if os.name == "nt" else "athanor"
)


def exercise(page, url, repo, width):
    def put(name, identifier, **extra):
        fields = dict(version=1, id=identifier, type="task", title="Send email")
        fields.update(extra)
        content = "---\nathanor: " + json.dumps(fields) + "\n---\nPRIVATE_BODY"
        (repo / name).write_text(content, encoding="utf-8")

    def button(label):
        return page.get_by_role("button", name=label, exact=True)

    def refresh():
        with page.expect_response("**/api/model"):
            button("Refresh").click()
        expect(button("Refresh")).to_be_enabled()

    def fits():
        assert page.evaluate("document.documentElement.scrollWidth <= innerWidth")

    def screenshot(name):
        if dest := os.getenv("DASHBOARD_SCREENSHOTS"):
            page.screenshot(path=f"{dest}/{name}-{width}.png", full_page=True)

    rows = page.locator("#rows button")
    detail = page.locator("#detail")
    search = page.get_by_role("searchbox")
    status = page.locator("#status")
    kind = page.locator("#type")
    # A7, A9. No model yet, then an empty but successful result.
    page.route("**/api/model", lambda route: route.fulfill(status=503, body="{}"), times=1)
    page.goto(url)
    expect(button("Retry")).to_be_visible()
    expect(page.locator("#metrics")).to_be_hidden()
    button("Retry").click()
    expect(page.locator("main")).to_contain_text("athanor:")
    button("Needs attention").click()
    expect(page.locator("#issues")).to_contain_text("No issues")
    button("Browse").click()
    put("bad.md", "bad", title="")
    refresh()
    expect(page.locator("#issues")).to_contain_text("bad.md")
    (repo / "bad.md").unlink()

    # A3–A5. Both meanings of No status, all six link directions.
    put("send.md", "T", parent="S", depends_on=["D"], relates_to=["R"], status="in review")
    put("spec.md", "S", title="Delivery", type="intent", status="No status")
    put("Checks.md", "D", title="Confirm receipt")
    put("review.md", "R", title="Review evidence", type="review")
    refresh()
    button("Browse").click()
    expect(rows).to_have_count(4)
    expect(page.locator("#metrics strong")).to_have_text(["4","3","0","0"])
    status.select_option(label="No status")
    expect(rows).to_have_count(2)
    status.select_option(label="No status (declared)")
    expect(rows).to_have_count(1)
    expect(rows).to_contain_text("Delivery")
    button("Clear").click()
    search.fill("CheCKs.MD")
    expect(rows).to_have_count(1)
    expect(rows).to_contain_text("receipt")
    search.fill("[")
    expect(page.locator("main")).to_contain_text("No matches")
    search.fill("SeNd")
    kind.select_option(label="task")
    status.select_option(label="in review")
    expect(rows).to_have_count(1)
    expect(page.locator("#metrics strong")).to_have_text(["4","3","0","0"])
    rows.focus()
    page.keyboard.press("Enter")
    expect(detail).to_contain_text("send.md")
    for title in ["Delivery", "Confirm receipt", "Review evidence"]:
        detail.get_by_role("button").filter(has_text=title).click()
        expect(detail.locator("h2")).to_have_text(title)
        detail.get_by_role("button").filter(has_text="Send email").click()
        expect(detail.locator("h2")).to_have_text("Send email")
    if width == 1280:
        assert rows.bounding_box()["x"] < detail.bounding_box()["x"]
    fits()
    page.keyboard.press("Escape")
    expect(rows).to_be_focused()
    expect(rows).to_have_count(1)

    # A8. Preserve an ID across a move and clear obsolete filters.
    rows.click()
    if width == 375:
        page.keyboard.press("Escape")
    (repo / "send.md").unlink()
    put("new.md","T",title="Send again",status="done")
    refresh()
    expect(status).to_have_value("")
    if width == 1280:
        expect(detail).to_contain_text("new.md")
        expect(detail).to_contain_text("Send again")
    (repo / "new.md").unlink()
    refresh()
    expect(detail).to_be_hidden()
    if width == 1280:
        expect(page.locator("main")).to_contain_text("no longer")
    button("Clear").click()
    before = page.locator("time").text_content()
    (repo / ".git").rename(repo / "saved")
    button("Refresh").click()
    expect(button("Retry")).to_be_visible()
    expect(page.locator("main")).to_contain_text("stale")
    expect(rows).to_have_count(3)
    expect(page.locator("time")).to_have_text(before)
    (repo / "saved").rename(repo / ".git")
    button("Retry").click()
    expect(button("Refresh")).to_be_enabled()
    expect(button("Retry")).to_have_count(0)

    # A6, A10, A11. Inert text, long paths, retained cyclic edges.
    put("dup1.md","BAD")
    put("dup2.md","BAD")
    put("cycle.md","A",depends_on=["B","missing"],relates_to=[42])
    put("branch.md","B",depends_on=["A"], title="Branch")
    long = "x" * 140
    markup = "<img src=x onerror=alert(1)>"
    put(long+".md", long+"[]",title=markup)
    refresh()
    expect(page.locator("#metrics strong")).to_have_text(["6","2","2","4"])
    fits()
    rows.filter(has_text=markup).click()
    expect(detail).to_contain_text(markup)
    expect(page.locator("main img")).to_have_count(0)
    expect(page.locator("body")).not_to_contain_text("PRIVATE_BODY")
    fits()
    page.keyboard.press("Escape")
    button("Needs attention").click()
    issues=page.locator("#issues")
    for text in ["dup1.md","dup2.md","duplicate_id","dependency_cycle","missing","index 0"]:
        expect(issues).to_contain_text(text)
    issues.get_by_role("button").filter(has_text="Send email").first.click()
    expect(detail).to_contain_text("Cycle")
    expect(detail).to_contain_text("missing")
    fits()
    screenshot("issues")
    page.keyboard.press("Escape")
    # A4. Literal filter labels must remain distinguishable from placeholders.
    for i, value in enumerate(["All statuses", "No status", "No status (declared)"]):
        put(f"reserved{i}.md", f"label{i}", type="All types", status=value)
    refresh()
    button("Browse").click()
    for control in [kind, status]:
        labels = control.locator("option").all_text_contents()
        assert len(labels) == len(set(labels)), labels
    kind.select_option(label="All types (declared)")
    expect(rows).to_have_count(3)
    status.select_option(label="All statuses (declared)")
    expect(rows).to_have_count(1)
    button("Clear").click()
    # A9. Hold the network response while attempting a second refresh.
    calls = []
    page.route("**/api/model", lambda route: calls.append(route))
    with page.expect_request("**/api/model"):
        button("Refresh").evaluate("b => { b.click(); b.click() }")
    page.wait_for_function("document.querySelector('#refresh').disabled")
    assert len(calls)==1
    calls[0].continue_()
    expect(button("Refresh")).to_be_enabled()


with sync_playwright() as pw:
    browser=pw.chromium.launch(executable_path=shutil.which("chromium"))
    print("Chromium", browser.version, flush=True)
    for width in (1280,375):
        with tempfile.TemporaryDirectory(prefix="dashboard test ") as folder:
            subprocess.run(["git","init","-q",folder],check=True)
            server=subprocess.Popen([CLI,"serve",folder,"--port","0"],stdout=subprocess.PIPE,text=True)
            try:
                url=server.stdout.readline().strip()
                assert url.startswith("http://127.0.0.1:")
                page=browser.new_page(viewport={"width":width,"height":850})
                page.set_default_timeout(4000)
                errors=[]
                page.on("pageerror",lambda error: errors.append(str(error)))
                exercise(page,url,Path(folder),width)
                assert not errors, errors
                page.close()
                print(width, "passed", flush=True)
            finally:
                server.terminate()
                server.wait(timeout=5)
    browser.close()
