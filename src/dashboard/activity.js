"use strict";

// The history belongs to this browser and checkout. Persist only declared
// workflow fields. Never store the complete project or integration responses.
let samples = [];
let historyNotice = "";
let historyKey;
const retained = 100;

function readHistory() {
  const raw = localStorage.getItem(historyKey);
  if (raw === null) return [];
  const saved = JSON.parse(raw);
  if (!Array.isArray(saved) || saved.length > retained) throw Error();
  return saved.map(({at, items}, i) => {
    if (!Number.isSafeInteger(at) || at < 0 || at > Date.now() ||
        (i && at < saved[i-1].at) || !Array.isArray(items)) throw Error();
    const ids = new Set();
    return {at, items:items.map(({id,type,status}) => {
      if (typeof id !== "string" || ids.has(id) || typeof type !== "string" ||
          !(status === null || typeof status === "string")) throw Error();
      ids.add(id);
      return {id,type,status};
    })};
  });
}

function recordActivity(current) {
  const key = "athanor.history.v1." + current.history;
  if (key !== historyKey) {
    historyKey = key;
    samples = [];
    createActivity();
  }
  historyNotice = "";
  try {
    samples = readHistory();
    if (current.model.diagnostics.length) {
      historyNotice = "Skipped incomplete inventory. Showing the last complete sample.";
    } else {
      const items = current.model.artefacts.map(({id,type,status}) => ({id,type,status}));
      const next = [...samples, {at:Date.now(), items}].slice(-retained);
      localStorage.setItem(key, JSON.stringify(next));
      samples = next;
    }
  } catch {
    historyNotice = "Storage unavailable or invalid. No sample saved. Check permissions or clear this history.";
  }
  renderActivity();
}

function createActivity() {
  const panel = view("activity","Activity");
  const controls = element("div",undefined,"history-controls");
  for (const [id,title] of [["activity-type","Artefact type"],["completion","Completion status"],["intervention","Intervention status"]]) {
    const label = element("label",title);
    const control = element("select");
    control.id = id;
    control.onchange = renderActivity;
    label.append(control);
    controls.append(label);
  }
  const results = element("div");
  results.id = "activity-results";
  const clear = element("button","Clear history","task-link");
  clear.id = "clear-history";
  clear.onclick = () => {
    if (!confirm("Delete saved observations for this checkout in this browser?")) return;
    try {
      localStorage.removeItem(historyKey);
      samples = [];
      historyNotice = "";
    } catch {
      historyNotice = "Storage unavailable. Unable to clear history.";
    }
    renderActivity();
  };
  panel.replaceChildren(element("h2","Activity"),
    element("p","This browser keeps the last 100 complete refreshes for this checkout. Times are observed lower bounds. Changes between samples can be missed."),
    controls, results, clear);
}

function elapsed(ms) {
  const minutes = Math.floor(ms / 60000);
  return minutes < 1 ? "<1m" : Math.floor(minutes / 60) + "h " + minutes % 60 + "m";
}

function renderActivity() {
  const result = byId("activity-results");
  result.replaceChildren();
  if (historyNotice) result.append(element("p",historyNotice,"warning"));
  const types = new Set(), statuses = new Set();
  for (const sample of samples) for (const item of sample.items) {
    types.add(item.type);
    statuses.add(item.status);
  }
  choices(byId("activity-type"), types, "All types", displayType);
  for (const id of ["completion","intervention"]) {
    choices(byId(id), statuses, "Choose status", s => /^Choose status( \(declared\))*$/.test(s) ? s + " (declared)" : displayStatus(s));
  }
  if (!samples.length) {
    result.append(element("p","No samples. Refresh to record a complete inventory.","empty"));
    return;
  }
  const selectedType = byId("activity-type").value;
  const done = byId("completion").value;
  const waitingFor = byId("intervention").value;
  const matches = item => !selectedType || JSON.stringify(item.type) === selectedType;
  const stamp = ms => new Date(ms).toLocaleString();
  const events = [];
  let previous = new Map();
  let throughput = 0;
  for (const [index, {at,items}] of samples.entries()) {
    const current = new Map();
    for (const item of items) {
      const old = previous.get(item.id);
      const changed = !old || old.status !== item.status;
      current.set(item.id, {...item, since:changed ? at : old.since});
      if (!index || !matches(item)) continue;
      if (old && changed && JSON.stringify(item.status) === done) throughput++;
      if (changed) events.push({at, id:item.id, text:(old ? displayStatus(old.status) + " → " : "Added · ") + displayStatus(item.status)});
      if (old && old.type !== item.type) events.push({at,id:item.id,text:old.type + " → " + item.type + " (type)"});
    }
    for (const old of previous.values()) {
      if (!current.has(old.id) && matches(old)) events.push({at,id:old.id,text:"Removed"});
    }
    previous = current;
  }
  const end = samples.at(-1).at;
  result.append(element("p", "Baseline · " + stamp(samples[0].at) + " — " + stamp(end) + " · " + samples.length + " samples","caption"));
  const metrics = element("div",undefined,"insight-pair");
  const current = [...previous.values()].filter(matches).sort((a,b) => a.since-b.since);
  const waitingList = current.filter(i => JSON.stringify(i.status) === waitingFor);
  for (const [id,title,value] of [
    ["throughput","Entries into completion",!done ? "Choose status" : samples.length < 2 ? "Need two samples" : throughput],
    ["interventions","Awaiting intervention",waitingFor ? waitingList.length : "Choose status"]
  ]) {
    const card = element("div",title);
    const count = element("strong",value);
    count.id = id;
    card.append(count);
    metrics.append(card);
  }
  result.append(metrics, element("p","Repeat entries count. Additions and removals do not. Intervention is inferred from your chosen status."));
  result.append(element("h3",waitingFor ? "Awaiting intervention · longest first" : "Observed time in current state"));
  const records = waitingFor ? waitingList : current;
  for (const item of records) {
    const line = element("div",undefined,"change");
    line.append(entries.has(item.id) ? taskLink(item.id) : element("b",item.id),
      element("span",displayStatus(item.status)),element("small",elapsed(end-item.since)));
    result.append(line);
  }
  result.append(element("h3","Changes · latest first"));
  if (!events.length) result.append(element("p","No changes observed"));
  for (const e of events.reverse()) {
    const line = element("div",undefined,"change");
    line.append(element("b",e.id),element("span",e.text),element("small",stamp(e.at)));
    result.append(line);
  }
}
