// Holds a risky download until the person answers. Talks to Square on this PC only.
const RISKY = /\.(exe|msi|msix|msixbundle|appx|appxbundle|com|bat|cmd|scr|pif|vbs|vbe|wsf|js|jse|hta|lnk|url|ps1|cpl|reg|jar|msp|iso|img)[.\s]*$/i;
// Release files published by Square's author. The address is where the download started, before redirects.
const OWN = /^https:\/\/github\.com\/tonuxy\/[\w.-]+\/releases\/(latest\/)?download\//i;
const asking = new Map(); // download id -> {item, answer, window}
const kept = new Set();
let square = null;
let queue = Promise.resolve();

function connect() {
  if (square) return;
  const port = chrome.runtime.connectNative("app.square.guard");
  square = port;
  port.onMessage.addListener((m) =>
    chrome.storage.local.set({ connected: true, ...(typeof m.on === "boolean" && { on: m.on }) }));
  port.onDisconnect.addListener(() => {
    void chrome.runtime.lastError;
    if (square === port) square = null;
    chrome.storage.local.set({ connected: false });
  });
}
// Square may be updating or missing, so retry calmly.
chrome.alarms.get("square").then((a) => a || chrome.alarms.create("square", { periodInMinutes: 2 }));
chrome.alarms.onAlarm.addListener(connect);
chrome.runtime.onStartup.addListener(connect);
chrome.runtime.onInstalled.addListener(connect);
connect();

function ask(item) {
  return new Promise(async (answer) => {
    asking.set(item.id, { item, answer });
    try {
      const at = await chrome.windows.getLastFocused().catch(() => null);
      const width = 460, height = 390;
      const place = at?.width
        ? { left: Math.round(at.left + (at.width - width) / 2), top: Math.round(at.top + Math.max(0, (at.height - height) / 3)) }
        : {};
      const w = await chrome.windows.create({ url: "ask.html?id=" + item.id, type: "popup", width, height, focused: true, ...place });
      const open = asking.get(item.id);
      if (open) open.window = w.id;
      else chrome.windows.remove(w.id).catch(() => {});
    } catch {
      settle(item.id, null); // Square's own check still asks after the download.
    }
  });
}
function settle(id, answer) {
  const open = asking.get(id);
  if (!open) return;
  asking.delete(id);
  if (open.window) chrome.windows.remove(open.window).catch(() => {});
  open.answer(answer);
}
chrome.downloads.onDeterminingFilename.addListener((item, suggest) => {
  if (!RISKY.test(item.filename)) return;
  queue = queue.then(async () => {
    const { on = true } = await chrome.storage.local.get("on");
    const [now] = await chrome.downloads.search({ id: item.id });
    if (on && now && now.state !== "interrupted") {
      const answer = OWN.test(item.url) || (await ask(item));
      if (answer) kept.add(item.id);
      if (answer === false) chrome.downloads.cancel(item.id).catch(() => {});
    }
  }).catch(() => {}).finally(() => { try { suggest(); } catch {} });
  return true;
});
chrome.downloads.onChanged.addListener(async (d) => {
  if (d.state?.current === "interrupted") settle(d.id, false);
  if (!kept.has(d.id) || !(d.filename || d.state)) return;
  if (d.state) kept.delete(d.id);
  // Tell Square this file was already approved, so it does not ask twice.
  const [item] = await chrome.downloads.search({ id: d.id });
  if (item?.filename) square?.postMessage({ kept: item.filename });
});
// The question window keeps this port open. Closing the window means Cancel.
chrome.runtime.onConnect.addListener((port) => {
  const id = Number(port.name);
  const open = asking.get(id);
  if (!open) return port.disconnect();
  const { filename, finalUrl, url, totalBytes, referrer } = open.item;
  port.postMessage({ filename, url: finalUrl || url, referrer, totalBytes });
  port.onMessage.addListener((m) => { if (typeof m.keep === "boolean") settle(id, m.keep); });
  port.onDisconnect.addListener(() => settle(id, false));
});
