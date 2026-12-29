async function show() {
  const { on = true, connected } = await chrome.storage.local.get(["on", "connected"]);
  document.getElementById("state").textContent = on ? "On" : "Off";
  document.getElementById("state").className = on ? "on" : "";
  document.getElementById("hint").textContent = connected
    ? "Change this in Square → Settings → General."
    : "Not connected to Square. It still asks before risky downloads" + (on ? "." : " once you turn it on in Square.");
}
chrome.storage.onChanged.addListener(show);
show();
