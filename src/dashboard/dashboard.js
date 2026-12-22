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

const projectEnabled = document.body.hasAttribute("data-project");
const agentsEnabled = document.body.hasAttribute("data-agents");
let showingAgents = false;
let extra = null;
const views = new Map();

function view(id, title) {
  if (!views.has(id)) {
    const button = element("button", title);
    button.id = id;
    const panel = element("section", undefined, "extra-view");
    panel.id = id + "-view";
    panel.hidden = true;
    document.querySelector("nav").append(button);
    byId("inventory").append(panel);
    button.onclick = () => {
      closeDetail(false);
      showingAgents = attention = false;
      extra = id;
      showView();
    };
    views.set(id, {button, panel});
  }
  return views.get(id).panel;
}

function taskLink(id) {
  const button = element("button", id, "task-link");
  button.dataset.key = JSON.stringify([extra, id]);
  button.onclick = () => openEntry(id, button);
  return button;
}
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
    (equivalent || byId(extra || (showingAgents ? "agents" : attention ? "attention" : "browse"))).focus();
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

  if (agentsEnabled) {
    detail.append(element("h3", "Agents"), element("div", undefined, "agent-links"));
    renderAgentDetail();
  }
  if (project?.github) {
      detail.append(element("h3", "Delivery"), element("div", undefined, "delivery-detail"));
      renderDeliveryDetail();
  }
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
  for (const [id, {button,panel}] of views) {
    button.setAttribute("aria-pressed", String(extra === id));
    panel.hidden = extra !== id;
  }
  byId("browse").setAttribute("aria-pressed", String(!attention && !showingAgents && !extra));
  byId("attention").setAttribute("aria-pressed", String(attention));
  byId("catalogue").hidden = attention || showingAgents || Boolean(extra);
  if (agentsEnabled) {
    byId("agents").setAttribute("aria-pressed", String(showingAgents));
    byId("agent-view").hidden = !showingAgents;
  }
  byId("issues").hidden = !attention;
}

function switchView(showIssues) {
  closeDetail(false);
  extra = null;
  showingAgents = false;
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
  if (!extra && !showingAgents && !entries.size && total) attention = true;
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
    const response = await fetch(projectEnabled ? "/api/project" : "/api/model", {
      headers: {...projectHeaders(),"X-Athanor-Request":"model"}, cache:"no-store", mode:"same-origin"
    });
    if (!response.ok) throw new Error("Unavailable");
    const result = await response.json();
    if (projectEnabled) {
      resetAgents(result);
      loadDelivery(result);
    }
    renderSnapshot(projectEnabled ? result.model : result);
    if (result.history) { recordActivity(result); showView(); }
    if (agentsEnabled) { renderAgents(); pollAgents(); }
    byId("error").hidden = true;
    refresh.querySelector("span").textContent = "Refresh";
  } catch {
    if (projectEnabled && project) markProjectStale();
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

// Assignment data always belongs to the displayed repository snapshot.
// A completed poll never replaces a project or its declarations.
let project, observation, pending, expiry;
let staleProject = false;
let staleAgents = false;
let agentTab, panel, waiting, summary, retry, list;

function initAgents() {
  agentTab = element("button", "Agents");
  agentTab.id = "agents";
  agentTab.onclick = () => openAgents();
  document.querySelector("nav").append(agentTab);
  panel = element("section");
  panel.id = "agent-view";
  panel.hidden = true;
  const controls = element("div", undefined, "agent-controls");
  const label = element("label");
  waiting = element("input");
  waiting.type = "checkbox";
  waiting.onchange = renderAgents;
  label.append(waiting, "Waiting only");
  retry = element("button", "Retry");
  retry.onclick = pollAgents;
  summary = element("p");
  summary.setAttribute("role", "status");
  controls.append(summary, label, retry);
  list = element("div");
  panel.append(controls, list);
  byId("inventory").append(panel);
  setInterval(pollAgents, 15000);
  document.addEventListener("visibilitychange", () => {
    if (!document.hidden) {
      expire();
      pollAgents();
    }
  });
}

function openAgents(id) {
  extra = null;
  closeDetail(false);
  attention = false;
  showingAgents = true;
  waiting.checked = false;
  showView();
  renderAgents();
  const match = id && Array.from(list.children).find(row => row.dataset.id === id);
  (match || agentTab).focus();
}

function resetAgents(next) {
  clearTimeout(expiry);
  project = next;
  pending = observation = null;
  staleProject = staleAgents = false;
}

function markProjectStale() {
  staleProject = true;
  if (project.github) renderDelivery();
  if (agentsEnabled) renderAgents();
}

function expire() {
  if (observation && Date.now() - observation.observed_at > 30000) {
    staleAgents = true;
    renderAgents();
  }
}

async function pollAgents() {
  if (!project) return;
  if (!project.polling_enabled) return;
  if (pending || staleProject || document.hidden) return;
  const current = project;
  pending = current;
  renderAgents();
  try {
    const res = await fetch("/api/agents", {
      mode: "same-origin", cache: "no-store",
      headers: {...projectHeaders(),"X-Athanor-Request":"model", "X-Athanor-Snapshot":current.snapshot},
      signal: AbortSignal.timeout(5500)
    });
    if (current !== project) return;
    if (res.status === 409) {
      markProjectStale();
      byId("notice").textContent = "Snapshot expired. Refresh the project.";
      return;
    }
    if (!res.ok) throw new Error();
    const batch = await res.json();
    if (current !== project || staleProject) return;
    if (batch.snapshot !== current.snapshot || batch.coverage === "unavailable") throw new Error();
    observation = batch;
    const age = Date.now() - batch.observed_at;
    staleAgents = age > 30000;
    clearTimeout(expiry);
    expiry = setTimeout(expire, Math.max(0, 30001 - age));
  } catch {
    if (current === project) staleAgents = true;
  } finally {
    if (current === project) {
      pending = null;
      renderAgents();
    }
  }
}

function activity(thread) {
  if (!thread) return "Unverified";
  if (thread.activity === "waiting") return "Waiting for " + thread.reasons.join(" and ");
  return thread.activity[0].toUpperCase() + thread.activity.slice(1);
}

function agentName(thread) {
  return thread.nickname || "Thread …" + thread.id.slice(-8);
}

function renderAgentDetail() {
  const links = detail.querySelector(".agent-links");
  if (!links || !project) return;
  const focused = Array.from(links.children).indexOf(document.activeElement);
  const buttons = [];
  for (const link of (observation || project).assignments) {
    if (link.source !== selected) continue;
    const thread = observation?.threads.find(t => t.id === link.thread_id);
    const button = element("button", undefined, "neighbour");
    const state = (staleProject || staleAgents) && thread ? "Stale · " : "";
    button.append(element("b", link.role || "Codex"),
      element("span", state + (thread ? agentName(thread) + " · " : "") + activity(thread)));
    button.onclick = () => openAgents(link.thread_id);
    buttons.push(button);
  }
  links.replaceChildren(...(buttons.length ? buttons : [element("p","No assignments")]));
  if (focused >= 0) (buttons[focused] || byId("close")).focus({preventScroll:true});
}

function agentRow(thread, links, stale) {
  const row = element("article", undefined, "agent-row");
  const info = element("div");
  const tasks = element("div");
  if (thread) {
    row.tabIndex = -1;
    row.dataset.id = thread.id;
    info.append(element("b", agentName(thread)));
    const id = element("input");
    id.readOnly = true;
    id.value = thread.id;
    id.setAttribute("aria-label", "Thread ID for " + agentName(thread));
    id.onfocus = id.onclick = () => id.select();
    info.append(id);
    const updated = thread.updated_at == null ? "" :
      "Updated " + new Date(thread.updated_at * 1000).toLocaleString();
    info.append(element("small", [thread.model, updated].filter(Boolean).join(" · ")));
  } else {
    info.append(element("b", "Codex assignment"));
  }
  for (const link of links) {
    const button = element("button", [link.source,link.role].filter(Boolean).join(" · "));
    button.dataset.key = JSON.stringify(["agent",link.source,thread?.id]);
    button.onclick = () => openEntry(link.source,button);
    tasks.append(button);
  }
  if (!links.length) tasks.append(element("small","Unassigned"));
  const state = element("span", (stale && thread ? "Stale · " : "") + activity(thread), "status");
  if (!stale && thread) state.dataset.activity = thread.activity;
  row.append(info, tasks, state);
  return row;
}

function renderAgents() {
  const batch = observation || project;
  const threads = batch.threads || [];
  const stale = staleAgents || staleProject;
  const complete = !stale && batch.coverage === "complete";
  const count = kind => threads.filter(t => t.activity === kind).length;
  agentTab.textContent = complete ? "Agents · " + count("waiting") + " waiting" : "Agents";
  let status = pending ? "Checking…" : "Unavailable";
  if (observation) {
    status = stale ? "Stale" : complete ? ["waiting","working","error","unknown","idle"]
      .map(kind => count(kind) + " " + kind).join(" · ") : "Partial";
    status += " · Checked " + new Date(batch.observed_at).toLocaleTimeString();
  }
  if (staleProject) status = "Stale project · " + status;
  summary.textContent = (project.polling_enabled ? "Selected Codex server" : "Declared assignments") +
    " · This checkout only · " + status;
  retry.hidden = !project.polling_enabled || staleProject || complete;
  retry.disabled = Boolean(pending);
  if (!observation) waiting.checked = false;
  waiting.disabled = !observation;
  const focus = document.activeElement;
  const focusKey = focus?.dataset.key;
  const focusId = focus?.closest(".agent-row")?.dataset.id;
  const grouped = new Map();
  for (const link of batch.assignments) {
    if (!grouped.has(link.thread_id)) grouped.set(link.thread_id, []);
    grouped.get(link.thread_id).push(link);
  }
  list.replaceChildren();
  for (const t of threads) {
    if (!waiting.checked || t.activity === "waiting") list.append(agentRow(t, grouped.get(t.id) || [], stale));
  }
  if (!waiting.checked) {
    for (const link of grouped.get(undefined) || []) list.append(agentRow(null,[link],stale));
  }
  if (!list.childElementCount) {
    list.append(element("p", waiting.checked ? "No waiting threads shown" :
      complete ? "No threads observed on this server for this checkout" : "No declared assignments", "empty"));
  }
  for (const problem of batch.assignment_diagnostics) {
    const index = problem.index == null ? "" : " · index " + problem.index;
    list.append(element("p", problem.source + index + " · " + problem.code, "issue"));
  }
  if (focusKey) Array.from(list.querySelectorAll("button")).find(b => b.dataset.key === focusKey)?.focus();
  else if (focusId) Array.from(list.children).find(row => row.dataset.id === focusId)?.querySelector("input")?.focus();
  renderAgentDetail();
}

if (portfolioEnabled && !projectKey) {
  openPortfolio();
} else {
  if (agentsEnabled) initAgents();
  if (portfolioEnabled) showProjectLabel();
  load();
}
