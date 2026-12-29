const at = (id) => document.getElementById(id);
const port = chrome.runtime.connect({ name: new URLSearchParams(location.search).get("id") });
port.onMessage.addListener((m) => {
  // Direction marks can disguise an extension, so show them.
  at("file").textContent = m.filename.split(/[\\/]/).pop().replace(/[\u0000-\u001f\u200e\u200f\u202a-\u202e\u2066-\u2069]/g, "?");
  let host = "";
  for (const u of [m.url, m.referrer]) {
    try { host ||= new URL(u.replace(/^blob:/, "")).hostname; } catch {}
  }
  const size = m.totalBytes > 0 ? (m.totalBytes < 1e6 ? Math.ceil(m.totalBytes / 1e3) + " KB" : (m.totalBytes / 1e6).toFixed(1) + " MB") : "";
  at("from").textContent = [host && "From " + host, size].filter(Boolean).join(" · ");
});
port.onDisconnect.addListener(() => window.close());
setInterval(() => port.postMessage({}), 20000); // Keeps the worker awake while the question is open.
at("keep").onclick = () => port.postMessage({ keep: true });
at("cancel").onclick = () => port.postMessage({ keep: false });
addEventListener("keydown", (e) => { if (e.key === "Escape") port.postMessage({ keep: false }); });
