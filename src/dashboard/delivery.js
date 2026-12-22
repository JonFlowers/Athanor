"use strict";

let evidence;
async function loadDelivery(current) {
  evidence = null;
  if (!current.github) return;
  view("delivery","Delivery");
  renderDelivery();
  try {
    const response = await fetch("/api/delivery", {
      headers: {...projectHeaders(),"X-Athanor-Request":"model", "X-Athanor-Snapshot":current.snapshot},
      cache:"no-store", mode:"same-origin", signal:AbortSignal.timeout(12000)
    });
    if (!response.ok) throw new Error();
    const body = await response.json();
    if (current !== project || body.snapshot !== current.snapshot) return;
    evidence = body;
  } catch {
    if (current !== project) return;
    evidence = {coverage:"unavailable", pulls:[], invalid:[]};
  }
  renderDelivery();
}

function deliverySummary() {
  const label = evidence ? {partial:"Partial", unavailable:"Unavailable", complete:"Complete"}[evidence.coverage] : "Checking…";
  const when = evidence?.observed_at ? " · Checked " + new Date(evidence.observed_at).toLocaleTimeString() : "";
  return (staleProject ? "Stale · " : "") + label + when;
}

function deliveryCard(row, links) {
  const card = element("article", undefined, "evidence");
  const title = element("a", "#" + row.number);
  title.href = "https://github.com/" + project.github + "/pull/" + row.number;
  title.target = "_blank";
  title.rel = "noopener noreferrer";
  const line = element("div",undefined,"meta");
  line.append(title, element("span", row.state, "status"));
  if (row.partial) line.append(element("span", "Partial", "warning"));
  if (links) for (const id of row.sources) line.append(taskLink(id));
  card.append(line);
  if (row.head) {
    const totals = counts => Object.entries(counts).map(([name,n]) => n + " " + name).join(" · ") || "None recorded";
    card.append(element("code",row.branch + " → " + row.base + " · " + row.head.slice(0,10)),
      element("p","Reviews at head · " + totals(row.reviews)),
      element("p","Earlier review events · " + row.earlier),
      element("p","Checks at head · " + totals(row.checks)));
  }
  return card;
}

function renderDeliveryDetail() {
  const panel = detail.querySelector(".delivery-detail");
  if (!panel) return;
  panel.replaceChildren(element("small", deliverySummary()));
  if (!evidence) return;
  const row = evidence.pulls.find(r => r.sources.includes(selected));
  if (row) panel.append(deliveryCard(row,false));
  else if (evidence.coverage !== "unavailable") panel.append(element("p",
    evidence.invalid.includes(selected) ? "Invalid pull request reference" : "No linked pull request"));
}

function renderDelivery() {
  const panel = byId("delivery-view");
  panel.replaceChildren(element("h2", project.github), element("p",deliverySummary(),"caption"));
  renderDeliveryDetail();
  if (!evidence) return;
  if (evidence.coverage !== "complete") panel.append(element("p",
    "Evidence is incomplete. Check GitHub access and Refresh. Limits are 12 PRs and 30 review events and check contexts per PR."));
  for (const id of evidence.invalid) {
    const line = element("p","Invalid pull request reference · ","issue");
    line.append(taskLink(id));
    panel.append(line);
  }
  if (!evidence.pulls.length && evidence.coverage === "complete") {
    panel.append(element("p","No linked pull requests","empty"));
  }
  for (const row of evidence.pulls) panel.append(deliveryCard(row,true));
}
