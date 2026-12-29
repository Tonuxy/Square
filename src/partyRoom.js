import Peer from "peerjs";
import {voiceActivity} from "./voiceActivity";

// Firestore membership and call presence authorize the WebRTC endpoints.
// Voice and screen use separate connections so stopping a share keeps audio alive.
export function startCall(data, key, uid, events) {
  const id = "sq-" + crypto.randomUUID();
  const peer = new Peer(id, { secure: true, debug: 0 });
  const meters = voiceActivity(events.activity);
  let deafened = false, previousMute = false;
  const links = new Map(),
    audios = new Map();
  let roster = [],
    mic,
    display,
    ended = false,
    muted = false,
    connected = false,
    sharing = false,
    heartbeat,
    deadline;
  const stop = (stream) => stream?.getTracks().forEach((t) => t.stop());
  const timeout = setTimeout(
    () => end("Could not connect to voice. Please try again."),
    30000,
  );
  function end(reason = "") {
    if (ended) return;
    ended = true;
    clearTimeout(timeout);
    clearInterval(heartbeat);
    clearTimeout(deadline);
    meters.stop();
    stop(display);
    stop(mic);
    for (const k of [...links.keys()]) drop(k);
    peer.destroy();
    if (connected) data.hangup(key, id).catch(() => {});
    events.end(reason);
  }
  function announce() {
    if (!connected || ended) return;
    data
      .announce(key, { peer: id, muted, sharing: !!display })
      .then(() => {
        if (ended) return;
        clearTimeout(deadline);
        deadline = setTimeout(
          () => end("Call stopped because the server is unreachable."),
          115000,
        );
      })
      .catch(() => end("You no longer have access to this call."));
  }
  function drop(k) {
    const link = links.get(k);
    if (!link) return;
    links.delete(k);
    if (link.mode === "voice") {
      meters.remove(link.who);
      events.linked(link.who, false);
    }
    const audio = audios.get(k);
    if (audio) {
      audio.pause();
      audio.srcObject = null;
      audios.delete(k);
    }
    if (link.mode === "watch") events.video(link.who, null);
    link.call.close();
  }
  function attach(call, person, mode) {
    const k = mode + ":" + person.peer;
    if (links.has(k)) {
      call.close();
      return;
    }
    links.set(k, { call, who: person.uid, mode });
    call.on("stream", (stream) => {
      if (ended || links.get(k)?.call !== call) return;
      if (mode === "watch") {
        if (stream.getVideoTracks().length) events.video(person.uid, stream);
      } else if (mode === "voice") {
        const audio = audios.get(k) || new Audio();
        audio.srcObject = new MediaStream(stream.getAudioTracks());
        audio.muted = deafened;
        audio.volume = events.level(person.uid);
        meters.add(person.uid, audio.srcObject);
        audios.set(k, audio);
        audio.play().catch(() => events.blocked());
      }
    });
    const done = () => {
      if (links.get(k)?.call === call) drop(k);
    };
    if (mode === "voice")
      call.on("iceStateChanged", (state) => {
        if (links.get(k)?.call === call)
          events.linked(
            person.uid,
            state === "connected" || state === "completed",
          );
      });
    call.on("close", done);
    call.on("error", () => {
      done();
      events.warn("A media connection failed. Try rejoining the call.");
    });
  }
  function dial(person, mode, stream) {
    if (links.has(mode + ":" + person.peer)) return;
    const call = peer.call(person.peer, stream, {
      metadata: { key, uid, mode },
    });
    if (call) attach(call, person, mode);
  }
  function sync() {
    if (!connected || ended) return;
    for (const [k, l] of links) {
      const person = roster.find(
        (r) => r.peer === l.call.peer && r.uid === l.who,
      );
      if (
        !person ||
        (l.mode === "watch" && !person.sharing) ||
        (l.mode === "screen" && !display)
      )
        drop(k);
    }
    for (const person of roster) {
      if (person.uid === uid || person.peer === id) continue;
      if (uid < person.uid) dial(person, "voice", mic);
      if (display) dial(person, "screen", display);
    }
  }
  peer.on("connection", (conn) => conn.close());
  peer.on("call", (call) => {
    const incoming = (retry = 0) => {
      const meta = call.metadata;
      if (
        ended ||
        meta?.key !== key ||
        !["voice", "screen"].includes(meta.mode)
      ) {
        call.close();
        return;
      }
      const watching = meta.mode === "screen";
      const person = roster.find(
        (r) => r.peer === call.peer && r.uid === meta.uid && r.uid !== uid,
      );
      if (!connected || !person || (watching && !person.sharing)) {
        if (retry < 12) setTimeout(() => incoming(retry + 1), 250);
        else call.close();
        return;
      }
      const mode = watching ? "watch" : "voice";
      if (
        links.has(mode + ":" + call.peer) ||
        (!watching && person.uid > uid)
      ) {
        call.close();
        return;
      }
      attach(call, person, mode);
      call.answer(watching ? undefined : mic);
    };
    incoming();
  });
  peer.on("open", async () => {
    if (ended || connected) return;
    try {
      const stream = await navigator.mediaDevices.getUserMedia({
        video: false,
        audio: {
          echoCancellation: true,
          noiseSuppression: true,
          autoGainControl: true,
        },
      });
      if (ended) {
        stop(stream);
        return;
      }
      mic = stream;
      meters.add(uid, mic);
      mic.getAudioTracks()[0].onended = () =>
        end("Your microphone disconnected.");
      connected = true;
      deadline = setTimeout(() => end("Call timed out."), 30000);
      await data.announce(key, { peer: id, muted: false, sharing: false });
      if (ended) {
        data.hangup(key, id).catch(() => {});
        return;
      }
      clearTimeout(timeout);
      clearTimeout(deadline);
      deadline = setTimeout(() => end("Call lost its connection."), 115000);
      heartbeat = setInterval(() => {
        announce();
        sync();
      }, 60000);
      events.ready();
      sync();
    } catch {
      end(
        mic
          ? "Could not connect to this conversation."
          : "Check your microphone and Windows microphone permissions.",
      );
    }
  });
  peer.on("error", (e) => {
    if (connected && e.type === "peer-unavailable")
      events.warn("A participant is unreachable.");
    else end("Voice service unavailable. Please reconnect.");
  });
  peer.on("disconnected", () =>
    end("Voice disconnected. Rejoin to reconnect."),
  );
  function stopShare() {
    if (!display) return;
    const old = display;
    display = null;
    stop(old);
    events.video(uid, null);
    announce();
    sync();
  }
  function setMuted(value) {
    muted = value;
    mic.getAudioTracks().forEach((t) => (t.enabled = !muted));
    meters.mute(uid, muted);
    announce();
    events.mute(muted);
  }
  return {
    leave: () => end(),
    update(list) {
      roster = list;
      for (const person of list) {
        if (person.uid !== uid) meters.mute(person.uid,person.muted);
      }
      if (
        roster.some((m) => m.uid === uid && m.peer !== id) &&
        connected &&
        heartbeat
      ) {
        end("Your call moved to another device.");
        return;
      }
      sync();
    },
    mute() {
      if (!ended && mic && !deafened) setMuted(!muted);
    },
    deafen() {
      if (ended || !mic) return;
      deafened = !deafened;
      if (deafened) previousMute = muted;
      for (const audio of audios.values()) audio.muted = deafened;
      setMuted(deafened || previousMute);
      events.deafen(deafened);
    },
    level(person, value) {
      for (const [k, audio] of audios)
        if (links.get(k)?.who === person) audio.volume = value;
    },
    async share() {
      if (!connected || ended || sharing) return;
      if (display) {
        stopShare();
        return;
      }
      sharing = true;
      try {
        const stream = await navigator.mediaDevices.getDisplayMedia({
          video: { frameRate: { ideal: 20, max: 30 }, width: { ideal: 1600 } },
          audio: false,
        });
        if (ended) {
          stop(stream);
          return;
        }
        display = stream;
        display.getVideoTracks()[0].onended = () => {
          if (display === stream) stopShare();
        };
        events.video(uid, stream);
        announce();
        sync();
      } catch (e) {
        if (e.name !== "NotAllowedError")
          events.warn(
            "Screen sharing is unavailable. Check your Windows settings.",
          );
      } finally {
        sharing = false;
      }
    },
    resume: () => Promise.all([meters.resume(),...[...audios.values()].map((a) => a.play())]),
  };
}
