"""Milestone 7, process and browser acceptance."""
import json
from pathlib import Path
import shutil
import subprocess
import tempfile
from urllib.error import HTTPError
from urllib.request import Request, urlopen
from playwright.sync_api import sync_playwright, expect
from agents import dashboard, CLI


def api(url, endpoint, code=200, headers=None, method="GET"):
    request = Request(url + "api/" + endpoint, method=method,
                      headers={"X-Athanor-Request":"model", **(headers or {})})
    try:
        with urlopen(request,timeout=5) as response:
            assert response.status == code
            raw = response.read()
            assert b"PRIVATE" not in raw
            return json.loads(raw)
    except HTTPError as error:
        assert error.code == code


def init(root, label):
    subprocess.run(["git","init","-q",root],check=True)
    for key in ("T",label):
        fields = dict(version=1,id=key,type="task",title=label,status=label,
                      agents=[dict(provider="codex",thread_id="PRIVATE",role=label)])
        if label=="Beta":
            fields["github"]={"pull_request":123}
        if key=="T":
            fields["parent"]=label
        (root/(key+".md")).write_text("---\nathanor: "+json.dumps(fields)+"\n---\n")


with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    a,b = root/"PRIVATE-first",root/"PRIVATE-second"
    init(a,"Alpha")
    init(b,"Beta")
    parent=root/"parent"
    init(parent,"Parent")
    nested=parent/"nested"
    nested.mkdir()
    (nested/"T.md").write_text("before")
    subprocess.run(["git","-C",parent,"add","nested/T.md"],check=True)
    init(nested,"Beta")
    for first,child in ((parent,nested),(nested,parent)):
        rejected=subprocess.run([CLI,"serve",first,"--port","0","--project","Child="+str(child)],
                                capture_output=True,timeout=4)
        assert rejected.returncode != 0 and not rejected.stdout
    for args in (["--project", "Main="+str(b)], ["--project","bad"], ["--project","B="+str(a)],
                 ["--project","B="+str(b),"--project","B="+str(a)],
                 ["--project","B="+str(root/"missing")]):
        result = subprocess.run([CLI,"serve",a,"--port","0",*args],capture_output=True,timeout=4)
        assert result.returncode != 0 and not result.stdout
    with dashboard(a,"--history","--agents","--github","owner/repo","--project","Other="+str(b)) as url:
        api(url,"portfolio",403,{"Origin":"https://example.org"})
        api(url,"portfolio",405,method="POST")
        api(url,"project",404,{"X-Athanor-Project":"../"})
        names=api(url,"portfolio")["projects"]
        assert [n["name"] for n in names]==["Main","Other"]
        main, other = [{"X-Athanor-Project":n["key"]} for n in names]
        first, second = [api(url,"project",headers=h) for h in [main,other]]
        assert first["history"] != second["history"]
        assert second["github"] is None and not second["polling_enabled"]
        api(url,"agents",409,{**other,"X-Athanor-Snapshot":first["snapshot"]})
        api(url,"delivery",404,{**other,"X-Athanor-Snapshot":second["snapshot"]})
        (b/"invalid.md").write_text("---\nathanor: [\n---\n")
        with sync_playwright() as pw:
            browser=pw.chromium.launch(executable_path=shutil.which("chromium"))
            for width in [375,1280]:
                p=browser.new_page(viewport={"width":width,"height":850})
                p.set_default_timeout(5000)
                p.goto(url)
                portfolio=p.locator("#portfolio")
                expect(portfolio).to_contain_text("Alpha")
                expect(portfolio).to_contain_text("Beta")
                expect(portfolio).to_contain_text("1 issue")
                assert p.evaluate("document.documentElement.scrollWidth <= innerWidth")
                (b/"invalid.md").unlink()
                portfolio.get_by_role("link",name="Other").click()
                expect(p.locator("#rows")).to_contain_text("Beta")
                expect(p.locator("#delivery")).to_have_count(0)
                p.fill("#query","T")
                p.locator("#rows button").last.click()
                expect(p.locator("#detail")).to_contain_text("Beta")
                expect(p.locator("#detail")).not_to_contain_text("Alpha")
                p.keyboard.press("Escape")
                p.click("#portfolio-back")
                portfolio.get_by_role("link",name="Main").click()
                expect(p.locator("#rows")).to_contain_text("Alpha")
                expect(p.locator("#query")).to_have_value("")
                assert p.evaluate("localStorage.length") == 2
                p.click("#portfolio-back")
                original=root/"original"
                b.rename(original)
                p.click("#refresh")
                expect(portfolio).to_contain_text("Unavailable")
                expect(portfolio).to_contain_text("Alpha")
                original.rename(b)
                p.click("#refresh")
                expect(portfolio).not_to_contain_text("Unavailable")
                expect(portfolio).to_contain_text("Beta")
                (b/"invalid.md").write_text("---\nathanor: [\n---\n")
                blocked=[]
                p.route("**/api/delivery",lambda route: blocked.append(route))
                with p.expect_request("**/api/delivery"):
                    portfolio.get_by_role("link",name="Main").click()
                expect(p.locator("#rows")).to_contain_text("Alpha")
                assert blocked
                p.click("#portfolio-back")
                portfolio.get_by_role("link",name="Other").click()
                expect(p.locator("#rows")).to_contain_text("Beta")
                blocked[0].fulfill(json={"coverage":"complete","pulls":[],"invalid":[]})
                expect(p.locator("#delivery")).to_have_count(0)
                p.close()
            browser.close()
        b.rename(root/"moved")
        init(b,"Replacement")
        api(url,"project",503,other)
        api(url,"agents",503,{**other,"X-Athanor-Snapshot":second["snapshot"]})
        assert api(url,"project",headers=main)["history"] == first["history"]
    with dashboard(b,"--history") as url:
        assert api(url,"project")["history"] != second["history"]
print("Portfolio checks passed")
