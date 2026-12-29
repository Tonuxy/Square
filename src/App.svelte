<script>
 import ColorPicker from './ColorPicker.svelte'
 import Command from './Command.svelte'
 import System from './System.svelte'
 import Widgets from './Widgets.svelte'
 import Essentials from './Essentials.svelte'
 import Playing from './Playing.svelte'
 import GuardSetup from './GuardSetup.svelte'
 import Updates from './Updates.svelte'
 let updates=$state(),version=$state(''),updateOpen=$state(false),checking=$state(false)
 let background=$state(''), idle=$state(false),hot=$state({mods:1,key:32,active:true}),recording=$state(false)
 const shortcut=$derived([hot.mods&2?'Ctrl':'',hot.mods&4?'Shift':'',hot.mods&1?'Alt':'',hot.key===32?'Space':hot.key>=112?'F'+(hot.key-111):String.fromCharCode(hot.key)].filter(Boolean).join(' + '))
 async function bindShortcut(mods,key){
 recording=false
 try{hot=await api('hub.bind',{mods,key});tell('Command shortcut saved')}catch(e){tell(e)}
 }
 function capture(e){
 if(!recording)return
 e.preventDefault();e.stopPropagation()
 if(e.key==='Escape'){recording=false;return}
 if(['Alt','Shift','Control','Meta'].includes(e.key)||e.repeat)return
 if(e.metaKey||!(e.ctrlKey||e.altKey)){tell('Include Ctrl or Alt');return}
 bindShortcut(Number(e.altKey)+2*Number(e.ctrlKey)+4*Number(e.shiftKey),e.keyCode)
 }
 const sections=['Home','Games','Party','Pins','Clipboard','Favorites','Convert','System','Widgets','Essentials']
 let partyActive=$state(false),micOn=$state(false),screenOn=$state(false),partyModule=$state.raw(null)
 function shown(key){return key==='Convert'?s.convert:!s.hidden_tabs?.includes(key)}
 async function flip(key){
  if(key==='Party'&&partyActive){tell('Leave the party before hiding this tab.');return}
  if(key==='Convert')await setting('convert',!s.convert)
  else await setting('hidden_tabs',shown(key)?[...(s.hidden_tabs||[]),key]:s.hidden_tabs.filter(n=>n!==key))
  if(key==='Widgets'&&!shown(key))await api('hub.undock',{all:true})
 }
 async function wallpaper(remove=false){
 try{if(remove){await api('hub.save',{key:'background',data:null});background=''}
 else {const img=await api('hub.background');if(img)background=img}}catch(e){tell(e)}
 }

  import Convert from "./Convert.svelte";
  let converter = $state();
  import { onMount, tick } from "svelte";
  import { fade } from "svelte/transition";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { listen } from "@tauri-apps/api/event";
  import { api, edges, press } from "./api";
  import Icon from "./Icon.svelte";
  import Art from "./Art.svelte";
  import mark from "../square.svg";

  const win = getCurrentWindow(),
    duration = matchMedia("(prefers-reduced-motion: reduce)").matches
      ? 40
      : 140;
  const nav = {
    Home: "home",
    Games: "games",
    Party: "party",
    Pins: "pin",
    Clipboard: "clipboard",
    Convert: "convert",System:"system",Widgets:"widgets",Essentials:"essentials",
    Favorites: "star",
    Settings: "settings",
  };
  const accents = [
    "#9bb9a8",
    "#99acc1",
    "#aa9db4",
    "#c5a1a1",
    "#ca9b82",
    "#c5b17d",
  ];
  let lib = $state({
      items: [],
      groups: [],
      hidden: [],
      settings: { accent: accents[0] },
    }),
    page = $state("Games"),
    session = $state(),
    startup = $state(false),
    ready = $state(false),
    loading = $state(true),
    maxed = $state(false);
  let past = $state([]),
    future = $state([]),
    search = $state(""),
    field = $state(),
    scroll = $state(),
    filter = $state("All games"),
    platform = $state("All platforms"),
    sort = $state("Name A–Z"),
    menu = $state(null),
    modal = $state(null),
    name = $state(""),
    nameInput = $state(),
    toast = $state(""),
    toastTimer,
    drag = $state(false),
    tab = $state("General"),
    clips = $state([]),
    more = $state(false),
    revision = $state({}),
    busy = $state(""),
    clipVersion = 0;
  function darkInk(hex) {
    return (
      [1, 3, 5].reduce(
        (v, n, i) =>
          v + parseInt(hex.slice(n, n + 2), 16) * [0.299, 0.587, 0.114][i],
        0,
      ) > 147
    );
  }
  function compare(order) {
    return (a, b) =>
      order === "Recently added"
        ? b.added - a.added
        : order === "Recently opened"
          ? b.last - a.last
          : order === "Platform"
            ? a.provider.localeCompare(b.provider) ||
              a.name.localeCompare(b.name)
            : a.name.localeCompare(b.name, undefined, { numeric: true }) *
              (order === "Name Z–A" ? -1 : 1);
  }
  function tell(msg) {
    toast = String(msg);
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = ""), 3600);
  }
  async function change(op, args = {}) {
    try {
      const data = await api(op, args);
      if (data) {
        lib = data;
        return true;
      }
    } catch (e) {
      tell(e);
    }
    return false;
  }
  async function setting(key, value) {
    if (await change("settings", { value: { ...s, [key]: value } })) {
      if (key === "record")
        tell(value ? "Clipboard history enabled" : "Clipboard history paused");
    }
  }
  async function scan(silent = false) {
    if (loading && !silent) return;
    loading = true;
    if ((await change("scan")) && !silent) tell("Library refreshed");
    loading = false;
  }
  async function history(append = false) {
    const v = ++clipVersion;
    try {
      const list = await api("clips", { offset: append ? clips.length : 0 });
      if (v !== clipVersion || page !== "Clipboard") return;
      clips = append ? [...clips, ...list] : list;
      more = list.length === 50;
    } catch (e) {
      tell(e);
    }
  }
  function clipType(c) {
    return ["Files", "Images", "Images", "Text"][c.info.kind];
  }
  async function clipAct(op, id) {
    try {
      await api(op, { id });
      if (op === "copy") tell("Copied to clipboard");
      else await history();
    } catch (e) {
      tell(e);
    }
  }
  function go(to, record = true) {
    if(!shown(to))to=sections.find(shown)||"Settings";
    if (!nav[to] && !lib.groups.some((g) => g.id === to)) to = sections.find(shown)||"Settings";
    if (record && to !== page) {
      past = [...past, page];
      future = [];
    }
    menu = null;
    search = "";
    page = to;
    if(to==='Party'&&!partyModule)partyModule=import('./Party.svelte')
    platform = "All platforms";
    filter = to === "Clipboard" ? "All" : "All games";
    tab = "General";
    if (scroll) scroll.scrollTop = 0;
    if (to === "Clipboard") history();
    else {
      clips = [];
      clipVersion++;
    }
  }
  function step(forward) {
    let from = forward ? future : past;
    if (!from.length) return;
    const next = from.at(-1);
    if (forward) {
      past = [...past, page];
      future = future.slice(0, -1);
    } else {
      future = [...future, page];
      past = past.slice(0, -1);
    }
    go(next, false);
  }
  function keys(e) {
    if(updateOpen)return
    if(e.target.closest?.('.party input')&&e.key!=='Escape')return
    if (e.key === "Escape") {
      if (modal) modal = null;
      else if (menu) menu = null;
      else {
        search = "";
        field?.blur();
      }
      return;
    }
    if (modal) return;
    if (e.ctrlKey && e.key.toLowerCase() === "k") {
      e.preventDefault();
      field?.focus();
      field?.select();
    }
    if (e.ctrlKey && e.key.toLowerCase() === "b") {
      e.preventDefault();
      setting("collapsed", !s.collapsed);
    }
    if (e.key === "F5") {
      e.preventDefault();
      scan();
    }
    if (e.altKey && ["ArrowLeft", "ArrowRight"].includes(e.key))
      step(e.key === "ArrowRight");
  }
  async function showDialog(
    label,
    op,
    obj = {},
    description = "",
    action = "Save",
    input = false,
  ) {
    menu = null;
    modal = { label, op, obj, description, action, input };
    name = obj.name || "";
    await tick();
    nameInput?.focus();
    nameInput?.select();
  }
  function newGroup(item) {
    showDialog("New collection", "newGroup", { item }, "", "Create", true);
  }
  async function submit() {
    let { op, obj } = modal;
    if (op === "clear" || op === "deleteClip") {
      modal = null;
      return clipAct(op, obj.id);
    }
    if (op === "record") {
      modal = null;
      return setting("record", true);
    }
    if (await change(op, { id: obj.id, value: name })) {
      modal = null;
      if (op === "newGroup") {
        let id = lib.groups.at(-1).id;
        if (obj.item) await change("group", { id: obj.item.id, group: id });
        else go(id);
      }
      if (op === "deleteGroup" && page === obj.id) go("Games");
      if (op === "unhide") scan();
    }
  }
  function popup(e, actions) {
    e.preventDefault();
    e.stopPropagation();
    const rect = e.currentTarget?.getBoundingClientRect();
    const near = e.type === "click";
    menu = {
      actions,
      x: Math.max(8, Math.min(near ? rect.left : e.clientX, innerWidth - 236)),
      y: Math.max(
        8,
        Math.min(
          near ? rect.bottom + 5 : e.clientY,
          innerHeight -
            Math.min(actions.length * 38 + 22, innerHeight * 0.72) -
            10,
        ),
      ),
    };
  }
  function groupMenu(e, g) {
    popup(e, [
      ["stack", "Open", () => go(g.id)],
      [
        "edit",
        "Rename",
        () =>
          showDialog("Rename collection", "renameGroup", g, "", "Save", true),
      ],
      [
        "trash",
        "Delete collection",
        () =>
          showDialog(
            "Delete collection?",
            "deleteGroup",
            g,
            "Items stay in your library.",
            "Delete",
          ),
        false,
        true,
      ],
    ]);
  }
  function choices(e, list, active, select) {
    popup(
      e,
      list.map((v) => [null, v, () => select(v), active === v]),
    );
  }
  function actionLabel(i) {
    return i.installed
      ? i.kind === "Game"
        ? "Play"
        : "Open"
      : i.verified
        ? "Install"
        : "Unavailable";
  }
  async function launch(i) {
    if (busy) return;
    if (!i.installed && !i.verified) {
      tell(
        "Unavailable. Refresh after reinstalling or reconnecting the drive.",
      );
      return;
    }
    document.activeElement?.blur();
    document.documentElement.classList.add("resting");
    busy = i.id;
    if (await change(i.installed ? "open" : "install", { id: i.id }))
      tell(
        i.installed
          ? "Opening " + i.name
          : "Opening " + (i.provider === "Steam" ? "Steam" : "Microsoft Store"),
      );
    busy = "";
  }
  function itemMenu(e, i) {
    let id = i.id;
    const actions = [
      ...(i.installed || i.verified
        ? [[i.installed ? "open" : "download", actionLabel(i), () => launch(i)]]
        : []),
      [
        "star",
        i.favorite ? "Remove favorite" : "Add to favorites",
        () => change("favorite", { id }),
      ],
      [
        "stack",
        "Collections…",
        () => (modal = { label: "Collections", op: "members", obj: i }),
      ],
      [
        "edit",
        "Rename",
        () => showDialog("Rename item", "rename", i, "", "Save", true),
      ],
      [
        "image",
        "Change cover",
        async () => {
          if (await change("cover", { id }))
            revision[id] = (revision[id] || 0) + 1;
        },
      ],
      [
        "trash",
        "Remove from Square",
        () =>
          showDialog(
            "Remove " + i.name + "?",
            "remove",
            i,
            "This removes the entry from Square. The original stays on your PC.",
            "Remove",
          ),
        false,
        true,
      ],
    ];
    popup(e, actions);
  }
  function gameChoice(e) {
    popup(e, [
      ["pc", "Executable (.exe)", () => add("game")],
      ["open", "Shortcut (.lnk or .url)", () => add("shortcut")],
    ]);
  }
  function add(mode, paths) {
    const id = group?.id || "";
    change("add", { value: mode, paths, group: id }).then((ok) => {
      if (ok) {
        go(id || (["game", "shortcut"].includes(mode) ? "Games" : "Pins"));
        tell("Added to Square");
      }
    });
  }
  function addMenu(e) {
    popup(e, [
      ["games", "Executable", () => add("game")],
      ["open", "Game shortcut", () => add("shortcut")],
      ["file", "File or shortcut", () => add("file")],
      ["folder", "Folder", () => add("folder")],
    ]);
  }
  function clipMenu(e, c) {
    popup(e, [
      ["copy", "Copy", () => clipAct("copy", c.id)],
      [
        "trash",
        "Delete entry",
        () =>
          showDialog(
            "Delete clipboard entry?",
            "deleteClip",
            c,
            "This removes the saved copy from Square.",
            "Delete",
          ),
        false,
        true,
      ],
    ]);
  }
  function record() {
    if (s.record) setting("record", false);
    else
      showDialog(
        "Enable clipboard history?",
        "record",
        {},
        "Square will save new copies while running, including potentially sensitive text. Files are saved as paths. History stays on this PC and can be cleared at any time.",
        "Enable",
      );
  }
  function date(ms, time = false) {
    return new Date(ms).toLocaleString(
      undefined,
      time
        ? { hour: "2-digit", minute: "2-digit" }
        : {
            month: "short",
            day: "numeric",
            hour: "2-digit",
            minute: "2-digit",
          },
    );
  }
  function outside(e) {
    if (!e.target.closest(".menu")) menu = null;
  }
  onMount(() => {
    let lastScan = Date.now()
 api('hub.load',{key:'background'}).then(v=>background=v||'')
 api('hub.hotkey').then(v=>hot=v)
 let revision=0
 async function visibility(){
 const ticket=++revision
 const hidden=document.hidden||await win.isMinimized()||!(await win.isVisible())
 if(ticket!==revision||idle===hidden)return
 idle=hidden
 if(hidden){menu=null;search='';clips=[];api('hub.trim',{page,keep:partyActive||!!modal||!!converter?.hasJob()})}
 else if(page==='Clipboard')history()
 }
 document.addEventListener('visibilitychange',visibility)
 visibility()

    function refreshOnReturn() {
      visibility()
      if (ready && !loading && Date.now() - lastScan > 300000) {
        lastScan = Date.now();
        scan(true);
      }
    }
    window.addEventListener("focus", refreshOnReturn);
    const off = [
      listen("window-state",visibility),
      listen("scanned", (e) => (lib = e.payload)),
      listen("timer-finished",()=>tell("Timer finished")),listen("library-updated",()=>api("init").then(d=>lib=d.lib)),listen("issue", (e) => tell(e.payload)),
      listen("clip-change", () => {
        if (!idle && page === "Clipboard") history();
      }),
      win.onResized(async () => (maxed = await win.isMaximized())),
      win.onDragDropEvent(({ payload: p }) => {
        drag = ["enter", "over"].includes(p.type);
        if (p.type === "drop" && page === "Convert" && !globalSearch) {
          converter?.choose("drop", p.paths);
          return;
        }
        if (p.type === "drop")
          add(
            page === "Games" &&
              p.paths.every((v) => /\.(exe|lnk|url)$/i.test(v))
              ? "game"
              : "file",
            p.paths,
          );
      }),
    ];
    api("init")
      .then((data) => {
        lib = data.lib;
        version = data.version;
        session = data.session;
        startup = data.startup;
        ready = true;
        go(data.resume||lib.settings.start_page, false);
        scan(true);
      })
      .catch((e) => {
        loading = false;
        tell(e);
      });
    return () => {
      document.removeEventListener("visibilitychange",visibility);window.removeEventListener("focus", refreshOnReturn);
      off.forEach((p) => p.then((f) => f()));
    };
  });
  let s = $derived(lib.settings);
  let group = $derived(lib.groups.find((g) => g.id === page));
  let games = $derived(lib.items.filter((i) => i.kind === "Game"));
  let pins = $derived(lib.items.filter((i) => i.kind !== "Game"));
  let favorites = $derived(lib.items.filter((i) => i.favorite));
  let platforms = $derived([
    "All platforms",
    ...new Set(games.map((i) => i.provider).sort()),
  ]);
  $effect(() => {
    if (!platforms.includes(platform)) platform = "All platforms";
  });
  let q = $derived(search.trim().toLowerCase());
  let globalSearch=$derived(!!q);
  let inParty=$derived(page==='Party'&&!globalSearch)
  let title = $derived(globalSearch ? "Search results" : group?.name || page);
  let pool = $derived(
    globalSearch
      ? lib.items
      : page === "Games"
        ? games
        : page === "Pins"
          ? pins
          : page === "Favorites"
            ? favorites
            : group
              ? lib.items.filter((i) => i.groups.includes(group.id))
              : [],
  );
  let visible = $derived(
    pool
      .filter((i) =>
        globalSearch
          ? [
              i.name,
              i.kind,
              i.provider,
              ...lib.groups
                .filter((g) => i.groups.includes(g.id))
                .map((g) => g.name),
            ]
              .join(" ")
              .toLowerCase()
              .includes(q)
          : page !== "Games" ||
            ((platform === "All platforms" || platform === i.provider) &&
              (filter === "All games" ||
                (filter === "Installed" ? i.installed : !i.installed))),
      )
      .sort(compare(sort)),
  );
  let rows = $derived(s.list || (page === "Pins" && !globalSearch));
  let mainGrid = $derived(
    globalSearch ||
      !["Home","Clipboard","Convert","Settings","System","Widgets","Essentials","Party"].includes(page),
  );
  let recent = $derived(
    lib.items
      .filter((i) => i.last)
      .sort(compare("Recently opened"))
      .slice(0, 8),
  );
  let clipList = $derived(
    clips.filter(
      (c) =>
        (!q || c.info.text.toLowerCase().includes(q)) &&
        (filter === "All games" || filter === "All" || clipType(c) === filter),
    ),
  );
  $effect(() => {
    if (ready) {
      const root = document.documentElement;
      root.classList.toggle("light", !!s.light);
      root.style.setProperty("--accent", s.accent);
      root.style.setProperty("--on", darkInk(s.accent) ? "#10171b" : "#ffffff");
    }
  });
</script>

<svelte:window
  onkeydown={keys}
  onpointerdown={outside}
  onpointermove={() => document.documentElement.classList.remove("resting")}
  onblur={() => {
    menu = null;
    document.documentElement.classList.add("resting");
  }}
  oncontextmenu={(e) => {
    if (e.target.tagName !== "INPUT") e.preventDefault();
  }}
/>
{#snippet tool(icon, label, fn, active = false, disabled = false)}
  <button
    class={["tool", { active: active }]}
    {disabled}
    title={label}
    aria-label={label}
    onclick={fn}
  >
    <Icon name={icon} size={18} />
  </button>
{/snippet}
{#snippet side(key, label, icon, count, g = null)}
  <button
    class={["side", { chosen: page === key && !globalSearch }]}
    title={label}
    onclick={() => go(key)}
    oncontextmenu={(e) =>
      g ? groupMenu(e, g) : popup(e, [[icon, "Open " + label, () => go(key)]])}
    {@attach (node) =>
      press(node, (e) =>
        g
          ? groupMenu(e, g)
          : popup(e, [[icon, "Open " + label, () => go(key)]]),
      ).destroy}
  >
    <Icon name={icon} size={20} /><span class="label">
      {label}
    </span>
  </button>
{/snippet}
{#snippet tiles(items, asList = false)}
  <div class={["items", { rows: asList }]}>
    {#each items as item (item.id)}
      <article
        class={["", { unavailable: !item.installed }]}
        oncontextmenu={(e) => itemMenu(e, item)}
        {@attach (node) => press(node, (e) => itemMenu(e, item)).destroy}
      >
        <div class="target" title={item.key ? item.name : item.target}>
          <span
            class={[
              "poster",
              { xbox: item.provider === "Xbox" && !item.cover },
            ]}
          >
            {#key revision[item.id]}<Art {item} />{/key}
            {#if !asList}<span class="scrim"></span>{/if}
          </span>
          <span class="meta">
            <strong>{item.name}</strong><small>
              <Icon
                name={item.kind === "Game"
                  ? item.provider
                  : item.kind === "Folder"
                    ? "folder"
                    : "file"}
                size={15}
              />{item.kind === "Game"
                ? item.provider
                : item.kind}{#if asList && page === "Home" && item.last}
                · {date(item.last)}{/if}
            </small>
          </span>
          <button
            class={["launch", { muted: !item.installed && !item.verified }]}
            onclick={() => launch(item)}
            aria-label={actionLabel(item) + " " + item.name}
            disabled={!item.installed && !item.verified}
          >
            {#if item.installed || item.verified}<Icon
                name={!item.installed
                  ? "download"
                  : item.kind === "Game"
                    ? "play"
                    : "open"}
                size={16}
                solid={item.installed && item.kind === "Game"}
              />{/if}
            {busy === item.id ? "Opening…" : actionLabel(item)}
          </button>
        </div>
        <button
          class={["fav", { on: item.favorite }]}
          title={item.favorite ? "Remove favorite" : "Add to favorites"}
          onclick={() => change("favorite", { id: item.id })}
        >
          <Icon name="star" size={17} solid={item.favorite} />
        </button>
        <button
          class="dots"
          title="More actions"
          onclick={(e) => itemMenu(e, item)}
        >
          <Icon name="more" size={18} />
        </button>
      </article>
    {/each}
  </div>
{/snippet}
{#snippet empty(icon, headline, sub)}
  <div class="empty" in:fade={{ duration }}>
    <Icon name={icon} size={38} />
    <h2>{headline}</h2>
    <p>{sub}</p>
  </div>
{/snippet}
{#snippet toggle(key, label, description)}
  <button
    class="option"
    role="switch"
    aria-checked={key === "startup" ? startup : s[key]}
    onclick={async () => {
      if (key === "startup") {
        try {
          startup = await api("startup", { value: !startup });
        } catch (e) {
          tell(e);
        }
      } else if (key === "record") record();
      else setting(key, !s[key]);
    }}
  >
    <span><b>{label}</b><small>{description}</small></span><i
      class={["toggle", { on: key === "startup" ? startup : s[key] }]}
    ></i>
  </button>
{/snippet}
{#if background&&!idle}<div class="wall" style:background-image={"url("+background+")"}></div>{/if}<div class={["shell", { collapsed: s.collapsed, idle }]} inert={!!modal}>
  <aside>
    <div class="brand" data-tauri-drag-region>
      <img src={mark} alt="" draggable="false" /><b class="label">Square</b>
    </div>
    <div class="nav scroll" {@attach (node) => edges(node).destroy}>
      {#each sections.filter(key=>key==="Convert"?s.convert:!s.hidden_tabs?.includes(key)) as key}
        {@render side(
          key,
          key,
          nav[key],
          key === "Games"
            ? games.length
            : key === "Pins"
              ? pins.length
              : key === "Favorites"
                ? favorites.length
                : null,
        )}
      {/each}
      <div class="collection">
        <span class="label">Collections</span>{@render tool(
          "plus",
          "New collection",
          () => newGroup(),
        )}
      </div>
      {#each lib.groups as g}{@render side(
          g.id,
          g.name,
          "stack",
          lib.items.filter((i) => i.groups.includes(g.id)).length,
          g,
        )}{/each}
    </div>
    <div class="bottom">
      {@render side("Settings", "Settings", "settings", null)}
    </div>
  </aside>
  <div class="body">
    <header data-tauri-drag-region>
      {@render tool("collapse", "Toggle sidebar (Ctrl+B)", () =>
        setting("collapsed", !s.collapsed),
      )}
      <div class="arrows">
        {@render tool(
          "back",
          "Back",
          () => step(false),
          false,
          !past.length,
        )}{@render tool(
          "forward",
          "Forward",
          () => step(true),
          false,
          !future.length,
        )}
      </div>
      <label class="search">
        <Icon name="search" size={18} /><input
          placeholder="Search library"
          bind:value={search}
          bind:this={field}
          oninput={() => {
            if (scroll) scroll.scrollTop = 0;
          }}
        />
        {#if search}{@render tool(
            "close",
            "Clear search",
            () => (search = ""),
          )}{:else}<kbd>Ctrl K</kbd>{/if}
      </label>
      <button class="summon" title={'Square Command · '+(hot.active?shortcut:'Shortcut unavailable')} onclick={()=>api("hub.palette").catch(tell)}><Icon name="command" size={19}/></button>
      {#if partyActive&&!inParty}<button class="party-return" title={screenOn?'Sharing your screen · Return to Party':micOn?'Party · Microphone on':'Return to Party'} onclick={()=>go('Party')}><Icon name={screenOn?'screen':micOn?'mic':'party'} size={17}/><span>{screenOn?'Sharing':'Party'}</span></button>{/if}
      <div class="windows">
        {@render tool("min", "Minimize", () => win.minimize())}{@render tool(
          maxed ? "restore" : "max",
          maxed ? "Restore" : "Maximize",
          () => win.toggleMaximize(),
        )}{@render tool("close", "Close", () => win.close())}
      </div>
    </header>
    <main
      class="scroll"
      {@attach (node) => edges(node).destroy}
      bind:this={scroll}
    >
      {#if !idle}{#key title}
        <section in:fade={{ duration }}>
          <div class="heading">
            <h1>{title}</h1>

            <div class="actions">
              {#if globalSearch}<small>Apps, games, files and clipboard</small>{:else if page === "Games"}
                <button
                  class={["tool", { spinning: loading }]}
                  title="Refresh library (F5)"
                  disabled={loading}
                  onclick={() => scan()}
                >
                  <Icon name="refresh" />
                </button>
                <button class="primary" onclick={gameChoice}>
                  <Icon name="plus" size={18} />Add game
                </button>
              {:else if page === "Clipboard"}
                {@render tool(
                  "trash",
                  "Clear history",
                  () =>
                    showDialog(
                      "Clear clipboard history?",
                      "clear",
                      {},
                      "Saved copies from every session will be removed. Original files stay in place.",
                      "Clear",
                    ),
                  false,
                  !clips.length,
                )}
                <button class={["", { primary: !s.record }]} onclick={record}>
                  <Icon name={s.record ? "pause" : "play"} size={16} />{s.record
                    ? "Pause history"
                    : "Enable history"}
                </button>
              {:else if !["Settings","Convert","System","Widgets","Essentials","Party"].includes(page)}
                {#if group}{@render tool("more", "Collection options", (e) =>
                    groupMenu(e, group),
                  )}{/if}
                <button class="primary" onclick={addMenu}>
                  <Icon name="plus" size={18} />Add item
                </button>
              {/if}
            </div>
          </div>
          {#if globalSearch}<Command query={search} updated={v=>lib=v}/>{:else if page==="System"}<System/>{:else if page==="Widgets"}<Widgets/>{:else if page==="Essentials"}<Essentials/>{:else if mainGrid}
            <div class="toolbar">
              {#if page === "Games" && !globalSearch}
                {#each ["All games", "Installed", "Not installed"] as f}<button
                    class={["tab", { current: filter === f }]}
                    onclick={() => (filter = f)}
                  >
                    {f}
                  </button>{/each}
              {/if}
              <div class="actions">
                {#if page === "Games" && !globalSearch}
                  <button
                    class="plain"
                    onclick={(e) =>
                      choices(e, platforms, platform, (v) => (platform = v))}
                  >
                    <Icon name="filter" size={16} />{platform}<Icon
                      name="down"
                      size={14}
                    />
                  </button>
                {/if}
                {@render tool("sort", "Sort by " + sort, (e) =>
                  choices(
                    e,
                    [
                      "Name A–Z",
                      "Name Z–A",
                      "Recently added",
                      "Recently opened",
                      "Platform",
                    ],
                    sort,
                    (v) => (sort = v),
                  ),
                )}
                {#if page !== "Pins" || globalSearch}<div class="switcher">
                    {@render tool(
                      "grid",
                      "Grid view",
                      () => setting("list", false),
                      !s.list,
                    )}{@render tool(
                      "list",
                      "List view",
                      () => setting("list", true),
                      s.list,
                    )}
                  </div>{/if}
              </div>
            </div>
            {#if visible.length}{@render tiles(visible, rows)}
            {:else if loading && page === "Games" && !games.length}<div
                class="items"
              >
                {#each Array(5) as _}<div class="placeholder"></div>{/each}
              </div>
            {:else if globalSearch}{@render empty(
                "search",
                "No matches",
                "Try another title, platform or collection.",
              )}
            {:else if page === "Favorites"}{@render empty(
                "star",
                "No favorites yet",
                "Select the star on any item to show it here and on Home.",
              )}
            {:else if page === "Pins"}{@render empty(
                "pin",
                "Pin a file, folder or shortcut",
                "Drop it here or use Add item.",
              )}
            {:else if group}{@render empty(
                "stack",
                "Empty collection",
                "Right-click an item in your library and choose Collections.",
              )}
            {:else}{@render empty(
                "games",
                filter === "Not installed"
                  ? "No missing games"
                  : "No games found",
                games.length
                  ? "Try changing the platform or installation filter."
                  : "Add a game manually or refresh the library.",
              )}{/if}
          {:else if page === "Home"}
            <Playing />
            {#if favorites.length}<button
                class="sectionlink"
                onclick={() => go("Favorites")}
              >
                Favorites<Icon name="forward" />
              </button>{@render tiles(favorites.slice(0, 6), s.list)}{/if}
            {#if recent.length}<h2>Recently opened</h2>
              {@render tiles(recent, true)}{/if}
            {#if !favorites.length && !recent.length}
              {@render empty(
                "home",
                "Your shortcuts start here",
                "Star a game or pin a file to keep it on Home. Recently opened items will appear here too.",
              )}
              <div class="center">
                <button onclick={() => go("Games")}>
                  Browse games<Icon name="forward" size={15} />
                </button>
              </div>
            {/if}
          {:else if page === "Clipboard"}
            <div class="toolbar">
              {#each ["All", "Text", "Images", "Files"] as f}<button
                  class={["tab", { current: filter === f }]}
                  onclick={() => (filter = f)}
                >
                  {f}
                </button>{/each}
            </div>
            {#if !clipList.length}{@render empty(
                "clipboard",
                clips.length
                  ? "No matching copies"
                  : s.record
                    ? "Ready for your next copy"
                    : "Clipboard history is off",
                clips.length
                  ? "Try a different filter."
                  : "Save text, images and file paths by Windows session.",
              )}{/if}
            {#each clipList as c, i (c.id)}
              {#if clipList[i - 1]?.session !== c.session}<h2>
                  {c.session === session
                    ? "Current session"
                    : "Session · " + date(c.created)}
                </h2>{/if}
              <div
                class="clip"
                role="group"
                oncontextmenu={(e) => clipMenu(e, c)}
                {@attach (node) => press(node, (e) => clipMenu(e, c)).destroy}
              >
                <button
                  class="clipbody"
                  onclick={() => clipAct("copy", c.id)}
                  title="Copy to clipboard"
                >
                  {#if c.info.preview}<img
                      src={c.info.preview}
                      alt="Clipboard preview"
                    />{:else}<Icon
                      name={c.info.kind === 0 ? "file" : "type"}
                    />{/if}
                  <span>
                    <span class="text">{c.info.text}</span><small>
                      {clipType(c)} · {date(c.created)}
                    </small>
                  </span><Icon name="copy" size={17} />
                </button>
                {@render tool("more", "Clipboard actions", (e) =>
                  clipMenu(e, c),
                )}
              </div>
            {/each}
            {#if more}<button class="load" onclick={() => history(true)}>
                Load older copies
              </button>{/if}
          {:else if page === "Settings"}
            <div class="settings">
              <div>
                {#each [["General", "settings"], ["Appearance", "palette"],["Tabs","tabs"], ["Clipboard", "clipboard"]] as t}<button
                    class={["side", { chosen: tab === t[0] }]}
                    onclick={() => (tab = t[0])}
                  >
                    <Icon name={t[1]} />{t[0]}
                  </button>{/each}
              </div>
              {#key tab}<div in:fade={{ duration }}>
                  {#if tab==="Tabs"}
 {#each sections as name}
 <button class="option" role="switch" aria-checked={name==="Convert"?!!s.convert:!s.hidden_tabs?.includes(name)} onclick={()=>flip(name)}><b><Icon name={nav[name]}/>{name}</b><i class={["toggle",{on:name==="Convert"?s.convert:!s.hidden_tabs?.includes(name)}]}></i></button>
 {/each}
 {:else if tab==="General"}
 <div class="option"><span><b><Icon name="download"/>Square {version}</b><small>Check for new releases from Tonuxy/Square on GitHub.</small></span>
 <button disabled={checking||screenOn} title={screenOn?'Stop sharing before checking for updates':undefined} onclick={()=>updates?.check()}>{checking?'Checking…':'Check for updates'}</button></div>
 <div class="option shortcut"><span><b><Icon name="keyboard"/>Square Command</b><small>{recording?'Press a combination or Esc to cancel':hot.active?'Use Ctrl or Alt with a letter, digit, Space or F1–F11.':'Shortcut unavailable. Choose a different combination.'}</small></span>
 <div class="actions"><button class="record" title="Change shortcut" onkeydown={capture} onblur={()=>recording=false} onclick={e=>{e.currentTarget.focus();recording=!recording}}>{recording?'Press keys…':shortcut}</button>
 <button class="tool" title="Restore Alt + Space" onclick={()=>bindShortcut(1,32)}><Icon name="reset" size={17}/></button></div></div>

                    <div class="option guard">
                      <span
                        ><b>Download Guard<em class={{ on: s.guard }}>{s.guard ? "On" : "Off"}</em></b><small
                          >Ask before you keep a program saved to Downloads, from any browser. {startup
                            ? "Active while you are signed in."
                            : "Works while Square runs. Turn on Start with Windows to always be covered."}</small
                        ></span
                      ><button
                        class={{ primary: !s.guard }}
                        aria-label={(s.guard ? "Disable" : "Enable") + " Download Guard"}
                        onclick={() => setting("guard", !s.guard)}>{s.guard ? "Disable" : "Enable"}</button
                      >
                    </div>
                    <GuardSetup {tell} />
                    {@render toggle(
                      "startup",
                      "Start with Windows",
                      "Launch in the system tray when you sign in.",
                    )}
                    {@render toggle(
                      "tray",
                      "Keep running when closed",
                      "Use Quit Square in the tray to exit completely.",
                    )}
                    <div class="option">
                      <b>Start page</b><button
                        onclick={(e) =>
                          choices(
                            e,
                            sections.filter(shown),
                            s.start_page,
                            (v) => setting("start_page", v),
                          )}
                      >
                        {s.start_page}<Icon name="down" size={14} />
                      </button>
                    </div>
                    {#if lib.hidden.length}<button
                        class="option"
                        onclick={() =>
                          showDialog(
                            "Restore hidden games?",
                            "unhide",
                            {},
                            "Installed games you removed will be detected again.",
                            "Restore",
                          )}
                      >
                        Restore hidden games ({lib.hidden.length})<Icon
                          name="refresh"
                        />
                      </button>{/if}
                  {:else if tab === "Appearance"}
                    <div class="option">
                      <b>Theme</b>
                      <button role="switch" aria-label="Light theme" aria-checked={!!s.light} class="daynight" onclick={()=>setting('light',!s.light)}><span><Icon name={s.light?'sun':'moon'} size={18}/></span>{s.light?'Light':'Dark'}</button>
 </div><div class="option"><b>Background</b><div class="actions">{#if background}<button onclick={()=>wallpaper(true)}>Remove</button>{/if}<button onclick={()=>wallpaper()}><Icon name="image" size={16}/>Choose image</button></div>
                    </div>
                    <div class="option colors">
                      <b>Accent color</b>
                      <div class="swatches">
                        {#each accents as color}<button
                            style:background={color}
                            title={color}
                            onclick={() => setting("accent", color)}
                          >
                            {#if s.accent === color}<Icon name="check" />{/if}
                          </button>{/each}
                        </div><ColorPicker value={s.accent} apply={v=>setting("accent",v)}/>
                    </div>
                  {:else}
                    {@render toggle(
                      "record",
                      "Clipboard history",
                      "Save new text, images and file paths on this PC.",
                    )}
                    <div class="option">
                      <span>
                        <b>Local storage</b><small>
                          Protected with Fern 1.0 and your Windows account. Up
                          to 1,000 entries or 512 MB. Older copies expire first.
                        </small>
                      </span><Icon name="lock" />
                    </div>
                    <button
                      class="option danger"
                      onclick={() =>
                        showDialog(
                          "Clear clipboard history?",
                          "clear",
                          {},
                          "This removes saved copies from every session.",
                          "Clear",
                        )}
                    >
                      Clear history<Icon name="trash" />
                    </button>
                  {/if}
                </div>{/key}
            </div>
          {/if}
        </section>
      {/key}{/if}
      {#if partyModule&&(inParty||partyActive)}
        <div hidden={!inParty||idle}>
          {#await partyModule}
            <section>Opening Party…</section>
          {:then module}
            <module.default bind:active={partyActive} bind:speaking={micOn} bind:sharing={screenOn} visible={inParty&&!idle}/>
          {:catch}
            <section>Party could not load. <button onclick={()=>partyModule=import('./Party.svelte')}>Retry</button></section>
          {/await}
        </div>
      {/if}
      <div hidden={page !== "Convert" || !!globalSearch}>
        <Convert bind:this={converter} />
      </div>
    </main>
  </div>
</div>
{#if menu}
  <div
    class="menu scroll"
    {@attach (node) => edges(node).destroy}
    style:left={menu.x + "px"}
    style:top={menu.y + "px"}
    transition:fade={{ duration: 90 }}
  >
    {#each menu.actions as a}
      <button
        class={["", { danger: a[4] }]}
        onclick={() => {
          menu = null;
          a[2]();
        }}
      >
        {#if a[0]}<Icon name={a[0]} size={17} />{/if}<span>
          {a[1]}
        </span>{#if a[3]}<Icon name="check" size={16} />{/if}
      </button>
    {/each}
  </div>
{/if}
{#if modal}
  <div
    class="shade"
    transition:fade={{ duration }}
    role="presentation"
    onmousedown={(e) => {
      if (e.target === e.currentTarget) modal = null;
    }}
  >
    <form
      class="dialog"
      onsubmit={(e) => {
        e.preventDefault();
        submit();
      }}
    >
      <h2>{modal.label}</h2>
      {#if modal.op === "members"}
        <div class="scroll members" {@attach (node) => edges(node).destroy}>
          {#each lib.groups as g}<button
              type="button"
              onclick={() => change("group", { id: modal.obj.id, group: g.id })}
            >
              <Icon name="stack" />{g.name}{#if lib.items
                .find((i) => i.id === modal.obj.id)
                ?.groups.includes(g.id)}<Icon name="check" />{/if}
            </button>{/each}
          <button type="button" onclick={() => newGroup(modal.obj)}>
            <Icon name="plus" />New collection
          </button>
        </div>
        <div class="end">
          <button type="button" class="primary" onclick={() => (modal = null)}>
            Done
          </button>
        </div>
      {:else}
        {#if modal.description}<p>{modal.description}</p>{/if}
        {#if modal.input}<input
            placeholder="Name"
            bind:this={nameInput}
            bind:value={name}
            maxlength="96"
          />{/if}
        <div class="end">
          <button type="button" onclick={() => (modal = null)}>
            Cancel
          </button><button
            class={[
              "primary",
              {
                destructive:
                  !modal.input &&
                  modal.op !== "record" &&
                  modal.op !== "unhide",
              },
            ]}
            disabled={modal.input && !name.trim()}
          >
            {modal.action}
          </button>
        </div>
      {/if}
    </form>
  </div>
{/if}
{#if drag}<div class="shade drop" transition:fade={{ duration }}>
    Drop to add to Square
  </div>{/if}
{#if toast}<div class="toast" role="status" transition:fade={{ duration }}>
    {toast}
  </div>{/if}
{#if ready}<Updates bind:this={updates} {version} paused={idle||!!modal||!!menu||screenOn} bind:open={updateOpen} bind:busy={checking}/>{/if}


