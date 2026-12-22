"use strict";

const portfolioEnabled = document.body.hasAttribute("data-portfolio");
const projectKey = portfolioEnabled && location.pathname.startsWith("/project/")
  ? location.pathname.slice("/project/".length) : null;

function projectHeaders() {
  return projectKey ? {"X-Athanor-Project":projectKey} : {};
}

async function registry() {
  const response = await fetch("/api/portfolio", {
    mode:"same-origin", cache:"no-store", headers:{"X-Athanor-Request":"model"}
  });
  if (!response.ok) throw new Error();
  return (await response.json()).projects;
}

async function showProjectLabel() {
  const back = element("a","← Portfolio","task-link");
  back.href = "/";
  back.id = "portfolio-back";
  document.querySelector("main").prepend(back);
  try {
    const project = (await registry()).find(item => item.key === projectKey);
    document.querySelector("h1").textContent = project.name;
    document.title = project.name + " · Athanor";
  } catch {
    document.querySelector("h1").textContent = "Project unavailable";
  }
}

async function loadCard(card, item) {
  const link = element("a",item.name);
  link.href = "/project/" + item.key;
  card.replaceChildren(link,element("p","Checking…"));
  try {
    const response = await fetch("/api/model", {
      mode:"same-origin", cache:"no-store", signal:AbortSignal.timeout(10000),
      headers:{"X-Athanor-Request":"model","X-Athanor-Project":item.key}
    });
    if (!response.ok) throw new Error();
    const model = await response.json();
    const totals = new Map();
    for (const entry of model.artefacts) {
      totals.set(entry.status,(totals.get(entry.status) || 0) + 1);
    }
    const issues = model.diagnostics.length + model.relationship_diagnostics.length;
    const numbers = element("div",undefined,"portfolio-count");
    numbers.append(element("strong",model.artefacts.length), model.artefacts.length === 1 ? " artefact · " : " artefacts · ",
      element("span",issues + (issues === 1 ? " issue" : " issues"),issues ? "warning" : ""));
    const chips = element("div",undefined,"meta");
    for (const [status, count] of totals) {
      chips.append(element("span",displayStatus(status) + " · " + count,"status"));
    }
    card.replaceChildren(link,numbers,chips,element("small","Checked " + new Date().toLocaleTimeString()));
  } catch {
    const retry = element("button","Retry","task-link");
    retry.onclick = () => loadCard(card,item);
    card.replaceChildren(link,element("p","Unavailable","warning"),retry);
  }
}

function openPortfolio() {
  document.title = "Portfolio · Athanor";
  document.querySelector("h1").textContent = "Portfolio";
  document.querySelector(".checkout").textContent = "Local checkouts";
  const panel = element("section");
  panel.id = "portfolio";
  panel.setAttribute("aria-label","Projects");
  byId("workspace").before(panel);
  const reload = async () => {
    refresh.disabled = true;
    byId("notice").textContent = "Checking projects…";
    try {
      const items = await registry();
      panel.replaceChildren();
      byId("notice").textContent = "Open a project to browse work. GitHub and live Codex sources apply only to Main.";
      await Promise.all(items.map(item => {
        const card = element("article",undefined,"panel project-card");
        panel.append(card);
        return loadCard(card,item);
      }));
    } catch {
      panel.replaceChildren();
      byId("notice").textContent = "Portfolio unavailable. Refresh to retry.";
    } finally {
      refresh.disabled = false;
    }
  };
  refresh.onclick = reload;
  reload();
}
