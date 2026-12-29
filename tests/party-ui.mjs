import { chromium } from "playwright-core";
import { spawn } from "node:child_process";
import { setTimeout as wait } from "node:timers/promises";
import assert from "node:assert/strict";
const run = Date.now().toString(36);
const sockets = new Map(),
  apps = [];
const online = process.argv.includes("--online");
const snap = async (p, name) => {
  await wait(450);
  await p.screenshot({ path: "qa/" + name + ".png", scale: "css" });
};
const btn = (p, name) =>
  p.getByRole("button", { name, exact: true }).first().click();
const nav = (p, name) => p.locator('aside [title="' + name + '"]').click();
async function launch(guest = false, asCasey = false) {
  const name = guest && !asCasey ? "Robin" : "Casey",
    port = guest ? 49757 : 49756;
  const app = spawn(guest ? "./SquareGuestQA.exe" : "./SquarePartyQA.exe", [], {
    windowsHide: true,
    env: {
      ...process.env,
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:
        "--remote-debugging-port=" +
        port +
        ' --remote-debugging-address=127.0.0.1 --disable-features=CalculateNativeWinOcclusion,msWebOOUI --disable-backgrounding-occluded-windows --use-fake-device-for-media-stream --use-fake-ui-for-media-stream --mute-audio --autoplay-policy=no-user-gesture-required --host-resolver-rules="MAP *.googleapis.com ~NOTFOUND' +
        (online
          ? ""
          : ", MAP *.peerjs.com ~NOTFOUND, MAP stun.l.google.com ~NOTFOUND") +
        '"',
    },
  });
  const record = { app };
  apps.push(record);
  let b;
  for (let i = 0; i < 60 && !b; i++) {
    await wait(200);
    try {
      b = await chromium.connectOverCDP("http://127.0.0.1:" + port, {
        timeout: 1300,
      });
    } catch {}
  }
  record.b = b;
  await wait(2400);
  const c = b.contexts()[0],
    p = c.pages().find((p) => p.url().includes("tauri.localhost"));
  p.setDefaultTimeout(online ? 28500 : 7500);
  p.on("pageerror", (e) =>
    console.log("script error", e.message.slice(0, 125)),
  );
  p.on("console", (m) => {
    if (m.type() === "error")
      console.log("webview error", m.text().slice(0, 110));
  });
  await p.evaluate((online) => {
    window.testPeers = [];
    if (typeof navigator.mediaDevices.getDisplayMedia !== "function")
      throw Error("Missing native WebView2 screen picker API");
    navigator.mediaDevices.getDisplayMedia = async () => {
      const canvas = document.createElement("canvas");
      canvas.width = 960;
      canvas.height = 540;
      const ctx = canvas.getContext("2d");
      setInterval(() => {
        ctx.fillStyle = "#252a33";
        ctx.fillRect(0, 0, 960, 540);
        ctx.fillStyle = "#adcbba";
        ctx.font = "40px sans-serif";
        ctx.fillText("Test screen", 340, 265);
        ctx.fillRect(350, 310, (Date.now() / 10) % 260, 4);
      }, 100);
      return canvas.captureStream(10);
    };
    window.testAudio = [];
    const NativeAudio = window.Audio;
    window.Audio = class extends NativeAudio {
      constructor() {
        super();
        window.testAudio.push(this);
      }
    };
    const Native = window.RTCPeerConnection;
    window.RTCPeerConnection = class extends Native {
      constructor(config) {
        super(online ? config : { ...config, iceServers: [] });
        window.testPeers.push(this);
      }
    };
  }, online);
  let requests = 0;
  const localId = "test" + name + run,
    email = name.toLowerCase() + "@example.invalid";
  const stamp = Math.floor(Date.now() / 1000);
  const encoded = (s) => Buffer.from(JSON.stringify(s)).toString("base64url");
  const idToken =
    encoded({ alg: "none" }) +
    "." +
    encoded({
      aud: "demo-square-party",
      iss: "https://securetoken.google.com/demo-square-party",
      sub: localId,
      iat: stamp,
      auth_time: stamp,
      exp: stamp + 3600,
      user_id: localId,
      email,
      firebase: { sign_in_provider: "password" },
    }) +
    ".";
  const mockUser = {
    email,
    localId,
    displayName: name,
    emailVerified: true,
    createdAt: String(stamp * 1000),
    lastLoginAt: String(stamp * 1000),
    providerUserInfo: [{ providerId: "password", email, rawId: email }],
  };
  await p.route("https://*.googleapis.com/**", (r) => {
    requests++;
    let url = new URL(r.request().url()),
      body = r.request().postDataJSON() || {};
    const bad = body.password === "bad-test-password";
    const json = bad
      ? { error: { message: "INVALID_LOGIN_CREDENTIALS", code: 400 } }
      : url.pathname.includes("lookup")
        ? { users: [mockUser] }
        : {
            ...mockUser,
            expiresIn: "3600",
            idToken,
            refreshToken: "qa-session-" + name,
          };
    return r.fulfill({
      status: bad ? 400 : 200,
      headers: { "access-control-allow-origin": "*" },
      json,
    });
  });
  if (!online)
    await p.routeWebSocket("wss://0.peerjs.com/**", (ws) => {
      const id = new URL(ws.url()).searchParams.get("id");
      sockets.set(id, ws);
      ws.onMessage((s) => {
        let m = JSON.parse(s);
        if (m.dst && sockets.has(m.dst))
          sockets.get(m.dst).send(JSON.stringify({ ...m, src: id }));
      });
      ws.onClose(() => sockets.delete(id));
      setTimeout(() => ws.send(JSON.stringify({ type: "OPEN" })), 120);
    });
  assert.equal(requests, 0);
  await nav(p, "Party");
  await wait(1300);
  record.p = p;
  return p;
}
async function close(p) {
  let entry = apps.find((a) => a.p === p);
  await entry.b.close();
  entry.app.kill();
  await wait(1200);
}
async function sign(p, name) {
  if (!(await p.locator("#party-email").count())) return;
  await p.locator("#party-email").fill(name.toLowerCase() + "@example.invalid");
  await p.locator("#party-password").fill("qa-fake-only");
  await btn(p, "Sign in");
  await wait(650);
  if (await p.locator("[role=alert]").count())
    console.log("alert", await p.locator("[role=alert]").first().textContent());
}
async function account(p, name) {
  if (!(await p.locator("#party-email").count())) {
    if (await p.locator(".profile").count())
      await p.locator(".profile").click();
    await btn(p, "Log out");
    await p.locator("#party-email").waitFor();
  }
  await sign(p, name);
  await p.getByPlaceholder("Choose a username").fill(name + run);
  if (name === "Casey") {
    await snap(p, "setup");
    await p
      .locator(".party input[type=file]")
      .setInputFiles("src-tauri/icons/icon.png");
    await p.locator(".picture img").waitFor();
  }
  await btn(p, "Continue");
  await p.locator(".profile").waitFor();
}
async function send(p, text) {
  await p.getByLabel("Message", { exact: true }).fill(text);
  await btn(p, "Send message");
}
async function packets(c, kind) {
  for (let i = 0; i < 20; i++) {
    let total = await c.evaluate(async (k) => {
      let n = 0;
      for (const pc of window.testPeers)
        for (const stat of (await pc.getStats()).values())
          if (stat.type === "inbound-rtp" && stat.kind === k)
            n += stat.packetsReceived;
      return n;
    }, kind);
    if (total > 0) {
      console.log(kind, total);
      return;
    }
    await wait(300);
  }
  throw Error("Missing " + kind);
}
try {
  let p = await launch();
  if (await p.locator("#party-email").count()) await snap(p, "newLogin");
  await account(p, "Casey");
  console.log("profile with photo saved");
  const g = await launch(true);
  await account(g, "Robin");
  await p.getByLabel("Friend username").fill("robin" + run);
  await btn(p, "Add friend");
  await btn(g, "Accept");
  await btn(p, "Message");
  await send(p, "Ready for a game?");
  await btn(g, "Message");
  await g.getByText("Ready for a game?").waitFor();
  await send(g, "Yes, let’s play!");
  await p.getByText("Yes, let’s play!").waitFor();
  console.log("friend add and direct messages passed");
  for (const name of ["Weekend games", "After school"]) {
    await btn(p, "New party");
    await p.getByPlaceholder("Friday games").fill(name);
    await p.locator("form.editor").getByText("Create party").click();
    await btn(p, "Add");
    await btn(p, "Back to chat");
    await g.locator(".channel").getByText(name).click();
  }
  console.log("two groups created");
  await send(p, "Want to start a call?");
  await g.getByText("Want to start a call?").waitFor();
  await send(g, "Sure, I’ll join now.");
  await p.getByText("Sure, I’ll join now.").waitFor();
  await btn(p, "Call");
  // Look inside the call before joining it.
  await g.locator(".voices").filter({ hasText: "Casey" }).click();
  await g.locator(".tile").filter({ hasText: "Casey" }).waitFor();
  assert.equal(await g.locator(".tile").count(), 1);
  assert.equal(await g.locator("[title=Mute]").count(), 0);
  await snap(g, "callPreview");
  await g.locator(".tile").first().click();
  await btn(g, "Join now");
  for (const c of [p, g]) {
    await c.locator(".tile").nth(1).waitFor();
    await packets(c, "audio");
    // The simulated microphones beep, so both people should light up on both PCs.
    for (const name of ["Casey", "Robin"])
      await c.locator(".tile.voice").filter({ hasText: name }).waitFor();
    assert.equal(await c.getByText("Connecting…").count(), 0);
  }
  console.log("call preview, tiles and speaking passed");
  const heights = await p
    .locator(".bar button")
    .evaluateAll((all) => all.map((b) => b.getBoundingClientRect().top));
  assert.equal(new Set(heights).size, 1, "call controls share one row");
  await snap(p, "groupCall");
  await btn(p, "Mute");
  const casey = g.locator(".tile").filter({ hasText: "Casey" });
  await casey.getByText("Muted").waitFor();
  assert.equal(await casey.getAttribute("data-speaking"), "false");
  await btn(p, "Unmute");
  await casey.getByText("Muted").waitFor({ state: "detached" });
  await btn(p, "Deafen");
  await p.getByText("Deafened").waitFor();
  assert(await p.evaluate(() => window.testAudio.every((a) => a.muted)));
  await btn(p, "Undeafen");
  await p.locator(".tile").filter({ hasText: "Robin" }).click();
  await p.getByLabel("Volume for Robin").fill("35");
  assert.equal(await p.evaluate(() => window.testAudio.at(-1).volume), 0.35);
  await snap(p, "callPinned");
  await p.locator(".tile").filter({ hasText: "Robin" }).click();
  console.log("mute, deafen, pin and volume passed");
  await btn(p, "Share screen");
  await packets(g, "video");
  await g.locator("video").waitFor();
  await snap(g, "screenSharing");
  await nav(p, "Games");
  await p.locator(".party-return").getByText("Sharing").click();
  await p.locator("video").waitFor();
  console.log("sharing indicator and tab return passed");
  await btn(p, "Stop sharing");
  await g.locator("video").waitFor({ state: "detached" });
  await p.setViewportSize({ width: 820, height: 550 });
  await snap(p, "groupSmall");
  await p.setViewportSize({ width: 1270, height: 820 });
  await p.locator(".channel").getByText("Weekend games").click();
  await p.getByTitle("Leave call", { exact: true }).waitFor();
  await p.locator(".voices .speaking").first().waitFor();
  await snap(p, "callSidebar");
  await p
    .locator(".channel")
    .filter({ hasText: "After school" })
    .first()
    .click();
  await btn(p, "Members");
  await snap(p, "groupMembers");
  await btn(p, "Kick");
  await btn(p, "Confirm kick");
  await g.locator(".stagecall").waitFor({ state: "detached" });
  await g.locator(".controls").waitFor({ state: "detached" });
  await g.getByText("Want to start a call?").waitFor({ state: "detached" });
  console.log("kick and call termination passed");
  await btn(p, "Leave call");
  await close(p);
  await g.locator(".channel").getByText("Casey").first().click();
  await send(g, "Message while you were away");
  await g.getByText("Message while you were away").waitFor();
  await g.getByText("Sending…").waitFor({ state: "detached" });
  p = await launch();
  await p.locator(".channel").getByText("Robin").first().click();
  await p.getByText("Message while you were away").waitFor();
  console.log("offline recipient received the message");

  await p.locator(".channel").getByText("After school").click();
  await p.getByText("Sure, I’ll join now.").waitFor();
  await p.locator(".profile img").waitFor();
  console.log("history, profile and groups restored after restart");
  await p.getByTitle("Edit profile").click();
  await btn(p, "Log out");
  await p.locator("#party-email").waitFor();
  await snap(p, "newLogin");
  await g.getByTitle("Edit profile").click();
  await btn(g, "Log out");
  await g.locator("#party-email").waitFor();
  await close(g);
  const second = await launch(true, true);
  await sign(second, "Casey");
  await second.locator(".channel").getByText("After school").click();
  await second.getByText("Sure, I’ll join now.").waitFor();
  await second.locator(".profile img").waitFor();
  console.log("same account history and avatar restored in other client");
  await second.getByTitle("Edit profile").click();
  await btn(second, "Remove");
  await btn(second, "Save changes");
  await second.locator(".profile img").waitFor({ state: "detached" });
  console.log("picture removed");
} catch (e) {
  for (const [i, entry] of apps.entries())
    if (entry.p && !entry.p.isClosed())
      await snap(entry.p, "debugGroup" + i).catch(() => {});
  throw e;
} finally {
  for (const r of apps) {
    await r.b?.close().catch(() => {});
    if (!r.app.killed) r.app.kill();
  }
}
