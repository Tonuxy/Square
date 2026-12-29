<script>
  import { onMount, tick, untrack } from "svelte";
  import {
    PartyPopper,
    Plus,
    UsersRound,
    UserRoundPlus,
    MessageCircle,
    Settings2,
    LogOut,
    Mic,
    MicOff,
    Phone,
    PhoneOff,
    ScreenShare,
    ScreenShareOff,
    SendHorizontal,
    Check,
    X,
    Camera,
    Maximize2,
    ArrowLeft,
    AudioLines,
  } from "@lucide/svelte";
  import Avatar from "./PartyAvatar.svelte";
  import CallStage from "./CallStage.svelte";
  import { app, checkSession } from "./lime";
  import { partyData, groups, friends } from "./partyData";
  import { thumbnail } from "./partyPhoto";
  let {
    user,
    signout,
    active = $bindable(false),
    speaking = $bindable(false),
    sharing = $bindable(false),
    visible,
  } = $props();
  const uid = untrack(() => user.uid);
  const data = partyData(app, uid);
  let me = $state.raw(undefined),
    people = $state({}),
    parties = $state.raw([]),
    relations = $state.raw([]),
    presence = $state({}),
    now = $state(Date.now());
  let selected = $state("friends"),
    screen = $state(""),
    target = $state(""),
    name = $state(""),
    handle = $state(""),
    photo = $state(""),
    picker = $state(),
    busy = $state(false),
    error = $state(""),
    note = $state("");
  let searchName = $state(""),
    draft = $state(""),
    feed = $state(),
    messages = $state.raw([]),
    cursor = $state.raw(null),
    ready = $state(false),
    more = $state(false);
  let live = $state.raw(null),
    callKey = $state(""),
    muted = $state(false),
    joined = $state(false),
    videos = $state.raw({}),
    blocked = $state(false);
  let epoch = 0,
    dead = false;
  let talking=$state({}),deafened=$state(false),started=$state(0);
  let linked=$state({}),levels=$state({})
  function openCall(key){
    if(selected!==key)select(key)
    screen='call'
  }
  const showCall=()=>openCall(callKey)
  function setLevel(id,value){levels[id]=value;live?.level(id,value)}
  async function resumeAudio(){
    try { await live.resume();blocked=false } catch {error='Windows blocked audio playback.'}
  }
  const other = (r) => r.members.find((id) => id !== uid);
  const friendList = $derived(relations.filter((r) => r.accepted));
  const rooms = $derived([...parties, ...friendList]);
  const current = $derived(rooms.find((r) => r.key === selected));
  const calling = $derived(rooms.find((r) => r.key === callKey));
  // The call view opens for a call you are in, or as a look inside before joining.
  const expanded = $derived(
    screen === "call" &&
      !!current &&
      (selected === callKey || roster(current).length > 0),
  );
  const inside = $derived(expanded && selected === callKey);
  $effect(() => {
    if (screen === "call" && !expanded) screen = "";
  });
  const incoming = $derived(
    relations.filter((r) => !r.accepted && r.members[1] === uid),
  );
  const outgoing = $derived(
    relations.filter((r) => !r.accepted && r.members[0] === uid),
  );
  const addable = $derived(
    friendList.filter((r) => !current?.members.includes(other(r))),
  );
  function title(r) {
    return r?.group ? r.name : people[other(r)]?.name || "Direct message";
  }
  function roster(r) {
    return (presence[r.key] || []).filter(
      (c) => r.members.includes(c.uid) && now - c.time < 135000,
    );
  }
  function fail(e) {
    if (dead) return;
    error =
      e.code === "permission-denied"
        ? "Access changed. Check your membership or friend requests."
        : e.code
          ? "Could not sync Party. Check your connection and try again."
          : e.message || "Something went wrong.";
  }
  function clear() {
    error = note = "";
    target = "";
  }
  function select(key) {
    clear();
    selected = key;
    screen = "";
    draft = "";
  }
  function edit() {
    clear();
    screen = "profile";
    name =
      me?.name ||
      (user.displayName && !user.displayName.includes("@")
        ? user.displayName.slice(0, 28)
        : "");
    handle = me?.handle || "";
    photo = me?.photo || "";
  }
  async function run(action) {
    if (busy) return;
    busy = true;
    error = note = "";
    try {
      await action();
    } catch (e) {
      fail(e);
    } finally {
      busy = false;
    }
  }
  async function choose(e) {
    const f = e.currentTarget.files?.[0];
    e.currentTarget.value = "";
    if (!f) return;
    try {
      photo = await thumbnail(f);
      error = "";
    } catch {
      error = "Choose a JPG, PNG or WebP under 10 MB.";
    }
  }
  onMount(() => {
    const stop = data.watchPerson(
      uid,
      (p) => {
        me = p;
        people[uid] = p;
        if (!p) edit();
      },
      fail,
    );
    const clock = setInterval(() => (now = Date.now()), 12000);
    return () => {
      dead = true;
      clearInterval(clock);
      stop();
      leave();
    };
  });
  $effect(() => {
    if (!me) return;
    const a = data.watchList(friends, (value) => (relations = value), fail);
    const b = data.watchList(groups, (value) => (parties = value), fail);
    return () => {
      a();
      b();
    };
  });
  function lost(key, e) {
    if (dead) return;
    if (e?.code !== "permission-denied") {
      fail(e);
      return;
    }
    if (callKey === key) leave();
    if (selected === key) {
      select("friends");
      messages = [];
      note = "You no longer have access to that conversation.";
    }
    parties = parties.filter((r) => r.key !== key);
    relations = relations.filter((r) => r.key !== key);
  }
  const profiles = new Map(),
    listeners = new Map();
  $effect(() => {
    const ids = new Set([...relations, ...parties].flatMap((r) => r.members));
    for (const m of messages) ids.add(m.sender);
    for (const id of ids)
      if (id !== uid && !profiles.has(id))
        profiles.set(
          id,
          data.watchPerson(id, (p) => (people[id] = p), fail),
        );
    for (const [id, off] of profiles)
      if (!ids.has(id)) {
        off();
        profiles.delete(id);
        delete people[id];
      }
    const keys = new Set(rooms.map((r) => r.key));
    for (const key of keys)
      if (!listeners.has(key)) {
        listeners.set(
          key,
          data.watchCalls(
            key,
            (list) => (presence[key] = list),
            (e) => {
              delete presence[key];
              if (callKey === key) leave();
              listeners.delete(key);
              lost(key, e);
            },
          ),
        );
      }
    for (const [key, off] of listeners)
      if (!keys.has(key)) {
        off();
        listeners.delete(key);
        delete presence[key];
      }
    if (callKey && !keys.has(callKey)) untrack(leave);
    if (selected !== "friends" && !keys.has(selected)) {
      select("friends");
      note = "You are no longer in that conversation.";
    }
  });
  onMount(() => () => {
    for (const off of [...profiles.values(), ...listeners.values()]) off();
  });
  $effect(() => {
    if (live && calling) {
      const list = roster(calling);
      untrack(() => live.update(list));
    }
  });
  $effect(() => {
    const key = current?.key;
    messages = [];
    cursor = null;
    ready = false;
    more = false;
    if (!key) return;
    let first = true;
    return data.watchMessages(
      key,
      (page) => {
        if (key !== selected) return;
        const bottom =
          first ||
          !feed ||
          feed.scrollHeight - feed.scrollTop - feed.clientHeight < 80;
        if (first) {
          cursor = page.cursor;
          first = false;
        }
        const map = new Map(messages.map((m) => [m.id, m]));
        for (const m of page.rows) map.set(m.id, m);
        for (const [id, m] of map)
          if (m.pending && !page.rows.some((r) => r.id === id)) map.delete(id);
        messages = [...map.values()].sort(
          (a, b) => a.time - b.time || a.id.localeCompare(b.id),
        );
        ready = true;
        if (bottom) scrollDown();
      },
      (e) => {
        if (key === selected) lost(key, e);
      },
    );
  });
  async function scrollDown() {
    await tick();
    if (feed) feed.scrollTop = feed.scrollHeight;
  }
  $effect(() => {
    if (visible && !screen && current) scrollDown();
  });
  async function older() {
    const key = selected;
    more = true;
    try {
      const page = await data.older(key, cursor);
      if (key !== selected) return;
      const height = feed?.scrollHeight || 0;
      cursor = page.cursor;
      messages = [...page.rows, ...messages];
      await tick();
      if (feed) feed.scrollTop += feed.scrollHeight - height;
    } catch (e) {
      fail(e);
    } finally {
      more = false;
    }
  }
  async function send(e) {
    e.preventDefault();
    const text = draft.trim(),
      key = selected;
    if (!text || !current) return;
    draft = "";
    clear();
    try {
      await data.send(key, text);
      if (selected === key) scrollDown();
    } catch (e) {
      if (selected === key && !draft) draft = text;
      fail(e);
    }
  }
  export function leave(reason = "") {
    ++epoch;
    if(screen==='call') screen=''
    talking={};linked={};deafened=false;started=0
    const old = live;
    live = null;
    callKey = "";
    muted = active = speaking = sharing = blocked = joined = false;
    videos = {};
    old?.leave();
    if (reason) error = reason;
  }
  async function call() {
    if (!current || callKey === selected) return;
    if (active) leave();
    const ticket = ++epoch;
    clear();
    callKey = selected;
    active = true;
    showCall()
    try {
      await checkSession();
      const { startCall } = await import("./partyRoom");
      if (ticket !== epoch || dead) return;
      live = startCall(data, callKey, uid, {
        ready: () => {
          started=Date.now()
          joined = speaking = true;
        },
        activity:(id,on)=>{if(ticket===epoch)talking[id]=on},
        linked:(id,on)=>{if(ticket===epoch)linked[id]=on},
        level:id=>levels[id]??1,
        deafen:v=>deafened=v,
        end: (msg) => {
          if (ticket === epoch) leave(msg);
        },
        warn: (msg) => (error = msg),
        blocked: () => (blocked = true),
        mute: (m) => {
          muted = m;
          speaking = !m;
        },
        video: (id, stream) => {
          const copy = { ...videos };
          if (stream) copy[id] = stream;
          else delete copy[id];
          videos = copy;
          sharing = !!copy[uid];
        },
      });
    } catch {
      if (ticket === epoch)
        leave("Could not start the call. Check your connection and sign-in.");
    }
  }
  function videoStream(node, stream) {
    node.srcObject = stream;
    return () => {
      node.srcObject = null;
    };
  }
</script>

{#snippet identity(id, size = 34)}
  <Avatar person={people[id]} {size} />
  <div class="label">
    <strong>{people[id]?.name || "Party member"}</strong>
    {#if people[id]}<small>@{people[id].handle}</small>{/if}
  </div>
{/snippet}
{#snippet roomButton(r)}
  <button
    class={["channel", { chosen: selected === r.key && !screen }]}
    onclick={() => select(r.key)}
    title={title(r)}
  >
    {#if r.group}<PartyPopper size={18} />{:else}<Avatar
        person={people[other(r)]}
        size={26}
      />{/if}
    <span>{title(r)}</span>
  </button>
  {#if roster(r).length}<button class="voices" title={"See who is in the call · "+title(r)} onclick={()=>openCall(r.key)}>
    {#each roster(r) as c (c.uid)}
      <span class={{speaking:r.key===callKey&&!c.muted&&talking[c.uid]}}><i><Avatar person={people[c.uid]} size={22}/></i><em>{people[c.uid]?.name||'Party member'}</em>{#if c.sharing}<ScreenShare size={13}/>{/if}{#if c.muted}<MicOff size={13}/>{/if}</span>
    {/each}
  </button>{/if}
{/snippet}

<div class="hub">
  {#if me === undefined}
    <div class="center">
      Connecting to Party… <button onclick={signout}>Log out</button>
    </div>
  {:else}
    {#if me}
      <div class="rail panel">
        <div class="scroll channels">
          <button
            class={["channel", { chosen: selected === "friends" && !screen }]}
            onclick={() => select("friends")}
          >
            <UsersRound size={18} /><span>Friends</span>{#if incoming.length}<i
              ></i>{/if}
          </button>
          <div class="cap">
            Parties <button
              class="tool"
              title="New party"
              onclick={() => {
                clear();
                screen = "new";
                name = "";
              }}
            >
              <Plus size={17} />
            </button>
          </div>
          {#each parties as r (r.key)}{@render roomButton(r)}{:else}<button
              class="channel"
              onclick={() => {
                clear();
                screen = "new";
                name = "";
              }}
            >
              <Plus size={17} />Create party
            </button>{/each}
          <div class="cap">Direct messages</div>
          {#each friendList as r (r.key)}{@render roomButton(r)}{:else}<small>
              Add a friend to chat.
            </small>{/each}
        </div>
        {#if calling && !inside}
          <div class="controls">
            <button class="channel live" title="Return to call" onclick={showCall}>
              <AudioLines size={17} /><span>
                {joined ? title(calling) : "Connecting…"}
              </span>
            </button>
            <div class="row">
              <button
                class="tool"
                disabled={!joined||deafened}
                title={muted ? "Unmute" : "Mute"}
                onclick={() => live?.mute()}
              >
                {#if muted}<MicOff size={17} />{:else}<Mic size={17} />{/if}
              </button>
              <button
                class={["tool", { live: videos[uid] }]}
                disabled={!joined}
                title={videos[uid] ? "Stop sharing" : "Share screen"}
                onclick={() => live?.share()}
              >
                {#if videos[uid]}<ScreenShareOff size={17} />{:else}<ScreenShare
                    size={17}
                  />{/if}
              </button>
              <button
                class="tool danger"
                title="Leave call"
                onclick={() => leave()}
              >
                <PhoneOff size={17} />
              </button>
            </div>
            {#if blocked}<button
                onclick={async () => {
                  try {
                    await live.resume();
                    blocked = false;
                  } catch {
                    error = "Windows blocked audio playback.";
                  }
                }}
              >
                Enable audio
              </button>{/if}
            {#if videos[uid]}<small>Sharing with the call</small>{/if}
          </div>
        {/if}
        <button class="profile" onclick={edit} title="Edit profile">
          {@render identity(uid)}<Settings2 size={16} />
        </button>
      </div>
    {/if}
    <div class={["panel stage", { setup: !me }]}>
      {#if !me || screen === "profile"}
        <form
          class="editor scroll"
          onsubmit={(e) => {
            e.preventDefault();
            run(async () => {
              await data.saveProfile(name, handle, photo, !me);
              screen = "";
            });
          }}
        >
          <h2>{me ? "Your profile" : "Set up your Party profile"}</h2>
          <p>Lime Studio users can find your name and picture by username.</p>
          <div class="row picture">
            <Avatar person={{ photo }} size={64} />
            <input
              hidden
              type="file"
              accept="image/png,image/jpeg,image/webp"
              bind:this={picker}
              onchange={choose}
            />
            <button type="button" onclick={() => picker.click()}>
              <Camera size={16} />Change picture
            </button>
            {#if photo}<button type="button" onclick={() => (photo = "")}>
                Remove
              </button>{/if}
          </div>
          <label>
            Display name<input
              maxlength="28"
              bind:value={name}
              placeholder="Your name"
              required
            />
          </label>
          <label>
            Username<input
              maxlength="24"
              bind:value={handle}
              disabled={!!me}
              placeholder="Choose a username"
              required
            />
          </label>
          <small>
            3–24 letters, numbers or underscores. Your username is permanent.
          </small>
          <div class="row footer">
            <button class="primary" disabled={busy}>
              {me ? "Save changes" : "Continue"}
            </button>
            {#if me}<button
                type="button"
                onclick={() => {
                  screen = "";
                  clear();
                }}
              >
                Cancel
              </button>{/if}
            <button type="button" class="logout" onclick={signout}>
              <LogOut size={15} />Log out
            </button>
          </div>
        </form>
      {:else if screen === "new"}
        <form
          class="editor"
          onsubmit={(e) => {
            e.preventDefault();
            run(async () => {
              const group = await data.create(name);
              if (!parties.some((r) => r.key === group.key))
                parties = [...parties, group];
              select(group.key);
              screen = "members";
            });
          }}
        >
          <PartyPopper size={28} />
          <h2>New party</h2>
          <p>Create a group, then choose friends to add.</p>
          <label>
            Party name<input
              placeholder="Friday games"
              maxlength="44"
              bind:value={name}
              required
            />
          </label>
          <div class="row footer">
            <button class="primary" disabled={busy || !name.trim()}>
              Create party
            </button><button
              type="button"
              onclick={() => {
                screen = "";
                clear();
              }}
            >
              Cancel
            </button>
          </div>
        </form>
      {:else if !current}
        <div class="directory scroll">
          <h2>Friends</h2>
          <p>
            Share your username <strong>@{me.handle}</strong> or add a friend by theirs.
          </p>
          <form
            class="row find"
            onsubmit={(e) => {
              e.preventDefault();
              run(async () => {
                const h = searchName.trim().replace(/^@/, "").toLowerCase();
                if (relations.some((r) => people[other(r)]?.handle === h))
                  throw Error("Already friends or a request is pending.");
                await data.request(h);
                searchName = "";
                note = "Friend request sent.";
              });
            }}
          >
            <input
              aria-label="Friend username"
              placeholder="Enter a username"
              bind:value={searchName}
              maxlength="25"
            />
            <button class="primary" disabled={busy || !searchName.trim()}>
              <UserRoundPlus size={17} />Add friend
            </button>
          </form>
          {#if incoming.length}<h3>Friend requests</h3>
            {#each incoming as r}<div class="row item">
                {@render identity(other(r))}
                <button
                  class="primary"
                  disabled={busy}
                  onclick={() => run(() => data.accept(r.key))}
                >
                  <Check size={15} />Accept
                </button>
                <button
                  class="tool"
                  title="Decline"
                  disabled={busy}
                  onclick={() => run(() => data.dismiss(r.key))}
                >
                  <X size={16} />
                </button>
              </div>{/each}
          {/if}
          {#if outgoing.length}<h3>Sent requests</h3>
            {#each outgoing as r}<div class="row item">
                {@render identity(other(r))}<button
                  disabled={busy}
                  onclick={() => run(() => data.dismiss(r.key))}
                >
                  Cancel
                </button>
              </div>{/each}{/if}
          <h3>All friends</h3>
          {#each friendList as r}<div class="row item">
              {@render identity(other(r))}
              <button onclick={() => select(r.key)}>
                <MessageCircle size={16} />Message
              </button>
              <button
                title="Call friend"
                class="tool"
                onclick={() => {
                  select(r.key);
                  if (callKey === r.key) showCall();
                  else call();
                }}
              >
                <Phone size={16} />
              </button>
            </div>{:else}<div class="center">
              <UsersRound size={30} />Accepted friends will appear here.
            </div>{/each}
        </div>
      {:else}
        <div class="row heading">
          {#if current.group}<PartyPopper size={22} />{:else}<Avatar
              person={people[other(current)]}
            />{/if}
          <div class="label">
            <strong>{title(current)}</strong><small>
              {current.group
                ? current.members.length +
                  (current.members.length === 1 ? " member" : " members")
                : "@" + (people[other(current)]?.handle || "…")}{roster(current)
                .length
                ? " · Call active"
                : ""}
            </small>
          </div>
          {#if expanded}
            <button onclick={()=>screen=''}><MessageCircle size={16}/>Chat</button>
          {:else if current.group}<button
              class="tool"
              title={screen ? "Back to chat" : "Members"}
              onclick={() => {
                clear();
                screen = screen ? "" : "members";
              }}
            >
              {#if screen}<ArrowLeft size={18} />{:else}<UsersRound
                  size={19}
                />{/if}
            </button>{/if}
          {#if selected === callKey && !inside}
            <button class="primary" onclick={showCall}>
              <AudioLines size={16} />Open call
            </button>
          {:else if selected!==callKey && !expanded}
            <button
              class="primary"
              title={active
                ? "Leave your current call and join this one"
                : "Join with microphone"}
              onclick={call}
            >
              <Phone size={16} />{roster(current).length ? "Join call" : "Call"}
            </button>
          {/if}
        </div>
        {#if expanded}
          <CallStage members={roster(current)} {people} {uid} {talking} {videos} {live} {joined} {muted} {deafened} {started} {leave} {blocked} {linked} {levels} {setLevel} {inside} join={call} resume={resumeAudio}/>
        {:else if screen === "members"}
          <div class="directory scroll">
            <h3>Members</h3>
            {#each current.members as id}
              <div class="row item">
                {@render identity(id)}
                {#if current.owner === id}<small>Owner</small>
                {:else if uid === current.owner || id === uid}
                  {#if target === id}
                    <button
                      class="primary destructive"
                      disabled={busy}
                      onclick={() =>
                        run(async () => {
                          const key = selected;
                          await data.remove(key, id);
                          target = "";
                          if (id === uid) select("friends");
                        })}
                    >
                      {id === uid ? "Confirm leave" : "Confirm kick"}
                    </button>
                    <button
                      class="tool"
                      title="Cancel"
                      onclick={() => (target = "")}
                    >
                      <X size={15} />
                    </button>
                  {:else}
                    <button class="danger" onclick={() => (target = id)}>
                      {id === uid ? "Leave party" : "Kick"}
                    </button>
                  {/if}
                {/if}
              </div>
            {/each}
            {#if current.owner === uid}
              <h3>Add friends</h3>
              {#if current.members.length >= 6}<p>
                  This party is full. Up to six members can join.
                </p>
              {:else}
                <p>New members can read earlier messages and join calls.</p>
                {#each addable as r}<div class="row item">
                    {@render identity(other(r))}
                    <button
                      disabled={busy}
                      onclick={() => run(() => data.add(selected, other(r)))}
                    >
                      <Plus size={16} />Add
                    </button>
                  </div>
                {:else}<button class="footer" onclick={() => select("friends")}>
                    Find friends
                  </button>{/each}
              {/if}
            {/if}
          </div>
        {:else}
          {#if roster(current).length}
            <button class="row participants" title="See who is in the call" onclick={()=>openCall(selected)}>
              {#each roster(current) as c}
                <span class={["row","caller",{speaking:!c.muted&&selected===callKey&&talking[c.uid]}]}>
                  <Avatar person={people[c.uid]} size={23} />{people[c.uid]
                    ?.name}
                  {#if c.muted}<MicOff size={13} />{:else if selected===callKey&&talking[c.uid]}<AudioLines size={13}/>{:else}<Mic size={13} />{/if}
                  {#if c.sharing}<ScreenShare size={15} />{/if}
                </span>
              {/each}
            </button>
          {/if}
          {#if callKey === selected && Object.keys(videos).length}
            <div class="screens">
              {#each Object.entries(videos) as [id, stream] (id)}
                <div class="video">
                  <video
                    {@attach (node) => videoStream(node, stream)}
                    autoplay
                    muted
                    playsinline
                    aria-label={"Screen shared by " + people[id]?.name}
                  ></video>
                  <button
                    class="expand"
                    onclick={(e) =>
                      e.currentTarget.previousElementSibling
                        .requestFullscreen()
                        .catch(() => (error = "Full screen is unavailable."))}
                  >
                    <Maximize2 size={15} />{people[id]?.name}
                  </button>
                </div>
              {/each}
            </div>
          {/if}
          <div class="feed scroll" role="log" bind:this={feed}>
            {#if cursor}<button class="older" disabled={more} onclick={older}>
                Earlier messages
              </button>{/if}
            {#each messages as m (m.id)}
              <article class="row">
                <Avatar person={people[m.sender]} />
                <div>
                  <strong>{people[m.sender]?.name || "Party member"}</strong>
                  <time>
                    {m.pending
                      ? "Sending…"
                      : new Date(m.time).toLocaleString([], {
                          month: "short",
                          day: "numeric",
                          hour: "2-digit",
                          minute: "2-digit",
                        })}
                  </time>
                  <p>{m.text}</p>
                </div>
              </article>
            {:else}
              <div class="center">
                <MessageCircle size={28} />{ready
                  ? "Send the first message"
                  : "Loading messages…"}
              </div>
            {/each}
          </div>
          <form class="row composer" onsubmit={send}>
            <input
              aria-label="Message"
              maxlength="2000"
              placeholder={"Message " + title(current)}
              bind:value={draft}
            />
            <button
              class="primary"
              title="Send message"
              disabled={!draft.trim()}
            >
              <SendHorizontal size={17} />
            </button>
          </form>
        {/if}
      {/if}
    </div>
  {/if}
  {#if error || note}<div
      class={["status row", { danger: error }]}
      role={error ? "alert" : "status"}
    >
      {error || note}<button class="tool" title="Dismiss" onclick={clear}>
        <X size={15} />
      </button>
    </div>{/if}
</div>

<style>
  .hub {
    height: calc(100vh - 178px);
    min-height: 360px;
    display: grid;
    grid-template-columns: clamp(182px, 18vw, 238px) minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr) auto;
    column-gap: 16px;
  }
  .panel {
    min-width: 0;
    min-height: 0;
    border-radius: 16px;
    display: flex;
    flex-direction: column;
    background: var(--bar);
    box-shadow: inset 0 1px var(--edge);
    overflow: hidden;
  }
  .rail {
    padding: 10px;
    gap: 8px;
  }
  .channels {
    flex: 1;
  }
  .row,
  .channel,
  .profile,
  .cap {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  .cap {
    color: var(--mute);
    font-size: 12px;
    min-height: 34px;
    padding-left: 12px;
    font-weight: 600;
    justify-content: space-between;
    margin-top: 16px;
  }
  .channel,
  .profile {
    width: 100%;
    padding: 0 12px;
    min-height: 42px;
    justify-content: flex-start;
    background: transparent;
    color: var(--mute);
  }
  .channel span,
  .label strong,
  .label small {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    display: block;
    text-align: left;
  }
  .channel span,
  .label {
    flex: 1;
    min-width: 0;
  }
  .channel i {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--tone);
  }
  .channel.chosen,
  .controls {
    background: color-mix(in srgb, var(--accent) 12%, transparent);
    color: var(--tone);
  }
  .profile {
    background: var(--layer);
    padding: 10px;
    min-height: 54px;
  }
  .label strong {
    font-size: 14px;
    color: var(--ink);
  }
  .label small {
    margin-top: 2px;
  }
  .controls {
    padding: 4px 4px 8px;
    border-radius: 12px;
  }
  .controls .row {
    justify-content: space-evenly;
  }
  .controls .tool,
  .live {
    color: var(--tone);
  }
  .controls small,
  .channels > small {
    display: block;
    padding: 4px 12px;
  }
  .setup,
  .center,
  .status {
    grid-column: 1/-1;
  }
  .setup {
    width: min(490px, 100%);
    justify-self: center;
    align-self: center;
    max-height: 100%;
  }
  .stage {
    padding: 0 20px;
  }
  .scroll {
    overflow: auto;
    scrollbar-width: thin;
    min-height: 0;
    overflow-wrap: anywhere;
  }
  .directory {
    padding: 24px 6px;
    flex: 1;
  }
  .editor {
    margin: auto;
    width: min(420px, 100%);
    padding: 24px 8px;
    overflow: auto;
    scrollbar-width: thin;
  }
  h2,
  h3,
  p {
    margin: 0;
  }
  h2 {
    font-size: 22px;
    letter-spacing: -0.6px;
  }
  h3 {
    margin: 24px 0 10px;
    font-size: 15px;
  }
  .editor > h2 {
    margin-top: 10px;
  }
  .directory > h3:first-child {
    margin-top: 0;
  }
  p,
  small,
  time,
  .center {
    color: var(--mute);
    font-size: 12.5px;
    line-height: 1.55;
  }
  p {
    margin-top: 6px;
    font-size: 14px;
  }
  p strong {
    color: var(--tone);
    user-select: text;
  }
  .footer,
  .picture,
  .find {
    margin-top: 20px;
  }
  .footer,
  .picture {
    flex-wrap: wrap;
  }
  .logout {
    background: transparent;
    margin-left: auto;
    color: var(--mute);
  }
  label {
    display: block;
    margin: 18px 0 6px;
    font-weight: 600;
    font-size: 13px;
  }
  input {
    width: 100%;
    padding: 0 14px;
    min-height: 42px;
    background: var(--layer);
    font-weight: 450;
    border-radius: 10px;
    outline: none !important;
    user-select: text;
  }
  label input {
    margin-top: 8px;
  }
  input:focus {
    background: var(--high);
  }
  input:disabled {
    color: var(--mute);
  }
  .find button {
    min-height: 42px;
  }
  .item {
    padding: 12px 0;
    border-bottom: 1px solid var(--edge);
  }
  .heading {
    padding: 16px 0;
    border-bottom: 1px solid var(--edge);
  }
  .heading strong {
    font-size: 16px;
  }
  .center {
    display: flex;
    align-items: center;
    justify-content: center;
    flex-direction: column;
    gap: 12px;
    min-height: 128px;
    height: 100%;
  }
  .directory .center {
    height: auto;
  }
  .voices {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: 2px;
    width: 100%;
    height: auto;
    min-height: 0;
    padding: 4px 10px 6px 38px;
    margin-bottom: 4px;
    background: transparent;
    font-size: 12.5px;
    color: var(--mute);
  }
  .voices:hover {
    background: var(--layer);
  }
  .voices > span {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 28px;
    min-width: 0;
  }
  .voices i {
    display: grid;
    border-radius: 50%;
    transition: box-shadow 0.16s;
  }
  .voices em {
    flex: 1;
    min-width: 0;
    font-style: normal;
    text-align: left;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .voices .speaking {
    color: var(--ink);
  }
  .voices .speaking i {
    box-shadow: 0 0 0 2px var(--live);
  }
  .participants {
    width: 100%;
    height: auto;
    justify-content: flex-start;
    background: transparent;
    padding: 10px 0;
    overflow-x: auto;
    flex: none;
    scrollbar-width: thin;
  }
  .participants .caller.speaking{box-shadow:inset 0 0 0 1px var(--tone);color:var(--tone)}
  .participants .caller {
    border-radius: 24px;
    padding: 4px 10px 4px 4px;
    gap: 6px;
    background: var(--layer);
    white-space: nowrap;
    color: var(--mute);
    font-size: 12px;
  }
  .screens {
    display: flex;
    gap: 10px;
    overflow: auto;
    min-height: 90px;
    max-height: 34vh;
    scrollbar-width: thin;
  }
  .video {
    flex: 1;
    min-width: 45%;
    position: relative;
    background: #08090b;
    border-radius: 10px;
    overflow: hidden;
  }
  video {
    width: 100%;
    height: 100%;
    max-height: 34vh;
    display: block;
    object-fit: contain;
  }
  video:fullscreen {
    max-height: none;
  }
  .expand {
    position: absolute;
    bottom: 8px;
    right: 8px;
    min-height: 30px;
    font-size: 12px;
    backdrop-filter: blur(14px);
    background: #15171bd9;
    color: white;
  }
  .feed {
    flex: 1;
    min-height: 72px;
    margin: 12px 0;
    overflow-anchor: none;
  }
  article {
    align-items: flex-start;
    padding: 10px 0;
    user-select: text;
    gap: 12px;
  }
  article div {
    min-width: 0;
  }
  article p {
    margin: 3px 0 0;
    color: var(--ink);
    white-space: pre-wrap;
  }
  time {
    margin-left: 8px;
    font-size: 11px;
  }
  .older {
    margin: 0 auto 10px;
    font-size: 12px;
  }
  .composer {
    margin-bottom: 18px;
    gap: 6px;
    background: var(--layer);
    border-radius: 12px;
    padding: 6px;
    flex: none;
  }
  .composer input {
    min-height: 36px;
    background: transparent;
    padding: 0 10px;
  }
  .composer button {
    width: 36px;
    padding: 0;
    flex: none;
  }
  .danger,
  .controls .danger {
    color: var(--danger);
  }
  .status {
    justify-content: center;
    color: var(--tone);
    font-size: 13px;
  }
  .status.danger {
    color: var(--danger);
  }
  @media (max-width: 980px) {
    .hub {
      column-gap: 10px;
      grid-template-columns: 175px minmax(0, 1fr);
    }
    .rail {
      padding: 6px;
    }
    .stage {
      padding: 0 12px;
    }
    .directory {
      padding: 16px 0;
    }
    .item,
    .find,
    .heading {
      gap: 6px;
    }
    .item button,
    .find button,
    .heading button {
      padding: 0 9px;
    }
    .profile {
      gap: 6px;
    }
    .heading {
      padding: 10px 0;
    }
    .composer {
      margin-bottom: 10px;
    }
  }
</style>
