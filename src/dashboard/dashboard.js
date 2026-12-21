"use strict";

const byId = id => document.getElementById(id);
const search = byId("query");
const type = byId("type");
const statusFilter = byId("status");
const detail = byId("detail");
const rows = byId("rows");
const refresh = byId("refresh");
const time = document.querySelector("time");
const counts = document.querySelectorAll("#metrics strong");
const groups = [
  ["parent", "Parent", "Children"],
  ["depends_on", "Prerequisites", "Dependants"],
  ["relates_to", "Cites", "Cited by"],
];

let data;
let entries;
let selected = null;
let opener = null;
let attention = false;
let loading = false;

// Repository strings enter the DOM only as text or control values.
function element(tag, text, className) {
  const node = document.createElement(tag);
  if (text !== undefined) node.textContent = text;
  if (className) node.className = className;
  return node;
}

function icon(name, extra = "") {
  const ns = "http://www.w3.org/2000/svg";
  const svg = document.createElementNS(ns, "svg");
  const use = document.createElementNS(ns, "use");
  use.setAttribute("href", "#" + name);
  svg.setAttribute("aria-hidden", "true");
  svg.setAttribute("class", "icon " + extra);
  svg.append(use);
  return svg;
}

function identity(id) {
  const label = element("span", undefined, "identity");
  label.append(icon("file"), element("span", id));
  return label;
}

function displayStatus(value) {
  if (value === null) return "No status";
  return /^(No status|All statuses)( \(declared\))*$/.test(value)
    ? value + " (declared)" : value;
}

function displayType(value) {
  return /^All types( \(declared\))*$/.test(value) ? value + " (declared)" : value;
}

function choices(control, values, label, display) {
  const previous = control.value;
  control.replaceChildren(new Option(label, ""));
  for (const value of new Set(values)) {
    // JSON keeps the null option distinct from every possible literal string.
    control.add(new Option(display(value), JSON.stringify(value)));
  }
  control.value = previous;
  if (control.selectedIndex < 0) control.selectedIndex = 0;
}

function openEntry(id, button) {
  if (button) opener = button;
  selected = id;
  renderDetail();
  byId("close").focus();
}

function closeDetail(restore = true) {
  selected = null;
  detail.hidden = true;
  detail.replaceChildren();
  for (const row of rows.children) row.removeAttribute("aria-current");
  if (restore) {
    const equivalent = Array.from(byId("inventory").querySelectorAll("button"))
      .find(b => b.dataset.key === opener?.dataset.key && b.dataset.key);
    (equivalent || byId(attention ? "attention" : "browse")).focus();
  }
  opener = null;
}

function renderBrowse() {
  const query = search.value.toLowerCase();
  const matches = data.artefacts.filter(a =>
    (!type.value || JSON.stringify(a.type) === type.value) &&
    (!statusFilter.value || JSON.stringify(a.status) === statusFilter.value) &&
    [a.id, a.title, a.path].some(v => v.toLowerCase().includes(query))
  );
  byId("clear").disabled = !query && !type.value && !statusFilter.value;
  rows.replaceChildren();
  for (const a of matches) {
    const row = element("button", undefined, "grid");
    row.dataset.key = JSON.stringify(["row", a.id]);
    if (selected === a.id) row.setAttribute("aria-current", "true");
    row.append(identity(a.id), element("span", a.title, "title"),
      element("span", a.type), element("span", displayStatus(a.status), "status"), icon("right","arrow"));
    row.onclick = () => openEntry(a.id, row);
    rows.append(row);
  }
  const total = data.artefacts.length;
  byId("shown").textContent = `Showing ${matches.length} of ${total} artefact${total === 1 ? "" : "s"}`;
  const empty = byId("empty");
  empty.hidden = matches.length > 0;
  if (!total && data.diagnostics.length) {
    empty.textContent = "No valid artefacts. See Needs attention for details.";
  } else if (!total) {
    empty.replaceChildren(element("h2", "No artefacts yet"),
      element("p","Start a Markdown file with this header, then refresh."),
      element("pre","---\nathanor:\n  version: 1\n  id: IDEA-1\n  type: idea\n  title: First idea\n---"));
  } else if (!matches.length) {
    empty.textContent = "No matches. Clear the filters or try another search.";
  }
}

function issue(problem, withSource) {
  const item = element("div", undefined, "issue");
  if (withSource) {
    const a = entries.get(problem.source);
    const button = element("button", a.id + " · " + a.title);
    button.dataset.key = JSON.stringify(["problem", problem]);
    button.onclick = () => openEntry(a.id, button);
    item.append(button);
  }
  const parts = [problem.kind];
  if (problem.target !== null) parts.push("→ " + problem.target);
  if (problem.index !== null) parts.push("index " + problem.index);
  item.append(element("span", problem.code, "warning"), element("span", parts.join(" · ")));
  return item;
}

function renderIssues() {
  const panel = byId("issues");
  panel.replaceChildren();
  if (data.diagnostics.length) {
    panel.append(element("h3","Document issues"));
    for (const d of data.diagnostics) {
      const item = element("div", undefined, "issue");
      item.append(element("b",d.path), element("span",d.code,"warning"), element("p",d.message));
      panel.append(item);
    }
  }
  if (data.relationship_diagnostics.length) {
    panel.append(element("h3","Link issues"));
    for (const d of data.relationship_diagnostics) panel.append(issue(d,true));
  }
  if (!panel.childElementCount) panel.append(element("div","No issues found","empty"));
}

function renderDetail() {
  if (selected === null) return;
  const a = entries.get(selected);
  detail.hidden = false;
  for (const row of rows.children) {
    if (row.dataset.key === JSON.stringify(["row",selected])) row.setAttribute("aria-current","true");
    else row.removeAttribute("aria-current");
  }
  const bar = element("div",undefined,"detailbar");
  const close = element("button");
  close.id = "close";
  close.setAttribute("aria-label","Close details");
  close.append(icon("cross"));
  close.onclick = () => closeDetail();
  bar.append(identity(a.id),close);
  const meta = element("div",undefined,"meta");
  meta.append(element("span",a.type),element("span",displayStatus(a.status),"status"));
  detail.replaceChildren(bar,element("h2",a.title),meta,element("p",a.path,"path"));
  detail.scrollTop = 0;

  const problems = data.relationship_diagnostics;
  const cyclic = new Set(problems.filter(p => p.code.endsWith("_cycle"))
    .map(p => JSON.stringify([p.source,p.kind,p.target])));
  let related = false;
  for (const [kind, outgoing, incoming] of groups) {
    for (const [title, from, to] of [[outgoing,"source","target"],[incoming,"target","source"]]) {
      const edges = data.relationships.filter(e => e.kind === kind && e[from] === a.id);
      if (!edges.length) continue;
      related = true;
      detail.append(element("h3",title));
      for (const edge of edges) {
        const other = entries.get(edge[to]);
        const button = element("button",undefined,"neighbour");
        button.append(identity(other.id),element("span",other.title));
        if (cyclic.has(JSON.stringify([edge.source,kind,edge.target]))) {
          button.append(element("span","Cycle","warning"));
        }
        button.onclick = () => openEntry(other.id);
        detail.append(button);
      }
    }
  }
  if (!related) detail.append(element("p","No direct relationships","caption"));
  const local = problems.filter(p => p.source === selected);
  if (local.length) {
    detail.append(element("h3","Link issues"));
    for (const d of local) detail.append(issue(d,false));
  }
}

function showView() {
  byId("browse").setAttribute("aria-pressed", String(!attention));
  byId("attention").setAttribute("aria-pressed", String(attention));
  byId("catalogue").hidden = attention;
  byId("issues").hidden = !attention;
}

function switchView(showIssues) {
  closeDetail(false);
  attention = showIssues;
  showView();
}

function renderSnapshot(next) {
  const first = !data;
  data = next;
  entries = new Map(data.artefacts.map(a => [a.id,a]));
  const arrays = [data.artefacts,data.relationships,data.diagnostics,data.relationship_diagnostics];
  counts.forEach((el,i) => el.textContent = arrays[i].length);
  const total = data.diagnostics.length + data.relationship_diagnostics.length;
  byId("badge").textContent = total;
  byId("badge").classList.toggle("flag", total > 0);
  byId("partial").hidden = !total;
  if (!entries.size && total) attention = true;
  if (first && !total) attention = false;
  choices(type, data.artefacts.map(a => a.type), "All types", displayType);
  choices(statusFilter, data.artefacts.map(a => a.status), "All statuses", displayStatus);
  byId("notice").textContent = "";
  if (selected !== null && !entries.has(selected)) {
    byId("notice").textContent = selected + " is no longer in this inventory.";
    closeDetail(false);
  }
  showView();
  renderBrowse();
  renderIssues();
  renderDetail();
  byId("metrics").hidden = false;
  byId("workspace").hidden = false;
  const now = new Date();
  time.dateTime = now.toISOString();
  time.textContent = "Refreshed " + now.toLocaleTimeString();
}

async function load() {
  if (loading) return;
  loading = true;
  refresh.disabled = true;
  refresh.setAttribute("aria-busy","true");
  try {
    const response = await fetch("/api/model", {
      headers: {"X-Athanor-Request":"model"}, cache:"no-store", mode:"same-origin"
    });
    if (!response.ok) throw new Error("Unavailable");
    renderSnapshot(await response.json());
    byId("error").hidden = true;
    refresh.querySelector("span").textContent = "Refresh";
  } catch {
    byId("notice").textContent = "";
    byId("error").textContent = data
      ? "Refresh failed. This snapshot is stale. Retry to check for changes."
      : "Project unavailable. Check the local server and retry.";
    byId("error").hidden = false;
    refresh.querySelector("span").textContent = "Retry";
  } finally {
    loading = false;
    refresh.disabled = false;
    refresh.removeAttribute("aria-busy");
  }
}

search.oninput = renderBrowse;
type.onchange = statusFilter.onchange = renderBrowse;
byId("clear").onclick = () => {
  search.value = type.value = statusFilter.value = "";
  renderBrowse();
  search.focus();
};
byId("browse").onclick = () => switchView(false);
byId("attention").onclick = byId("inspect").onclick = () => switchView(true);
refresh.onclick = load;
document.addEventListener("keydown", event => {
  if (event.key === "Escape" && selected !== null) closeDetail();
});
load();
