<script>
  import Icon from "./Icon.svelte";
  import { onMount } from "svelte";
  import { listen } from "@tauri-apps/api/event";
  import { api, edges } from "./api";
  import versions from "./versions.json";
  const video = "mp4 mov qt m4v avi gif mkv webm".split(" ");
  const audio = "mp3 wav ogg m4a flac aac opus".split(" ");
  const pictures = ["png", "jpg", "webp"];
  const other = {
    litematic: ["schem", "schematic", "nbt"],
    schem: ["litematic", "schematic", "nbt"],
    csv: ["json"],
    json: ["csv"],
    md: ["pdf", "docx"],
    ts: ["js"],
    safetensors: ["gguf"],
  };
  const families = [
    ["image", "Images", "PNG, JPG, WebP"],
    ["play", "Video", "MP4, MOV, QT, M4V, AVI, GIF, MKV, WebM"],
    ["audio", "Audio", "MP3, WAV, OGG, M4A, FLAC, AAC, Opus"],
    ["cube", "Minecraft", "Worlds, Litematica, Sponge schematics"],
    ["file", "Code & data", "CSV, JSON, Markdown, TypeScript"],
    ["stack", "AI weights", "Safetensors to GGUF"],
  ];
  let item = $state(null),
    format = $state(""),
    running = $state(false),
    progress = $state(0),
    error = $state(""),
    output = $state(""),
    menu = $state(false);
  const ext = $derived(item?.ext);
  const world = $derived(ext === "java" || ext === "bedrock");
  export function hasJob(){return !!(item||running||output)}
  function formats(x) {
    const list =
      x === "java"
        ? versions.filter((v) => v.startsWith("BEDROCK"))
        : x === "bedrock"
          ? versions.filter((v) => v.startsWith("JAVA"))
          : pictures.includes(x)
            ? pictures
            : video.includes(x)
              ? [...video, ...(x === "gif" ? [] : audio)]
              : audio.includes(x)
                ? audio
                : other[x] || [];
    return list.filter((v) => v !== x);
  }
  function label(f) {
    if (f.startsWith("BEDROCK_R")) {
      let n = f.slice(9).replaceAll("_", ".");
      return "Bedrock " + (n.startsWith("26") ? "" : "1.") + n;
    }
    return f.startsWith("JAVA_")
      ? "Java " + f.slice(5).replaceAll("_", ".")
      : f.toUpperCase();
  }
  onMount(() => {
    const off = listen(
      "convert-progress",
      (e) => (progress = Math.max(progress, e.payload)),
    );
    return () => off.then((f) => f());
  });
  function reset() {
    item = null;
    menu = false;
    error = "";
    output = "";
    progress = 0;
  }
  export async function choose(mode, paths) {
    if (running) return;
    try {
      const next = await api("pickConvert", { mode, paths });
      if (!next) return;
      reset();
      next.ext = { jpeg: "jpg", markdown: "md" }[next.ext] || next.ext;
      const options = formats(next.ext);
      if (!options.length) {
        error =
          "This file type is not supported. Choose one of the formats below.";
        return;
      }
      item = next;
      format = options[0];
    } catch (e) {
      error = String(e);
    }
  }
  async function start() {
    running = true;
    progress = 2;
    error = "";
    output = "";
    menu = false;
    try {
      output = await api("convert", { format });
      progress = 100;
    } catch (e) {
      error = String(e);
    } finally {
      running = false;
    }
  }
</script>

<svelte:window
  onkeydown={(e) => {
    if (e.key === "Escape") menu = false;
  }}
  onpointerdown={(e) => {
    if (!e.target.closest(".format")) menu = false;
  }}
/>
<div class="convert">
  {#if !item}
    <div class="dropbox">
      <Icon name="convert" size={40} />
      <h2>Drop a file or Minecraft world here</h2>
      <p>Conversions run on this PC. Your original stays in place.</p>
      <div class="buttons">
        <button class="primary" onclick={() => choose("file")}>
          <Icon name="file" />Choose file
        </button><button onclick={() => choose("world")}>
          <Icon name="folder" />Choose world
        </button>
      </div>
    </div>
  {:else}
    <div class="job">
      <div class="source">
        <Icon name={world ? "cube" : "file"} size={28} /><strong>
          {item.name}
        </strong><button
          class="tool"
          title="Remove selection"
          disabled={running}
          onclick={reset}
        >
          <Icon name="close" />
        </button>
      </div>
      <div class="formats">
        <b>{ext.toUpperCase()}{world ? " WORLD" : ""}</b><Icon name="forward" />
        <div class="format">
          <button disabled={running} onclick={() => (menu = !menu)}>
            {label(format)}<Icon name="down" size={16} />
          </button>
          {#if menu}<div
              class="options scroll"
              {@attach (node) => edges(node).destroy}
            >
              {#each formats(ext) as option}
                <button
                  onclick={() => {
                    format = option;
                    menu = false;
                    output = "";
                    progress = 0;
                    error = "";
                  }}
                >
                  {label(option)}{#if format === option}<Icon
                      name="check"
                      size={16}
                    />{/if}
                </button>
              {/each}
            </div>{/if}
        </div>
      </div>
      <p>
        {world
          ? "Close Minecraft first. Square converts a separate copy. Some entities and structures may be lost."
          : ext === "safetensors"
            ? "Tensor archive only. This preserves weight names and data, without model architecture or tokenizer conversion."
            : format === "schematic"
              ? "Legacy blocks only. Entities and block entity data are omitted."
              : ext === "litematic"
                ? "Choose a single-region Litematica build."
                : ext === "md"
                  ? "Exports readable text, headings and lists. Embedded media is excluded."
                  : "The original file stays in place."}
      </p>
      {#if running || output}<div
          class="track"
          role="progressbar"
          aria-label="Conversion progress"
          aria-valuenow={progress}
        >
          <div style:width={progress + "%"}></div>
        </div>{/if}
      <div class="buttons">
        {#if output}<button onclick={reset}>Convert another</button><button
            class="primary"
            onclick={() =>
              api("revealConversion").catch((e) => (error = String(e)))}
          >
            <Icon name="folder" />Open output folder
          </button>{:else}<button
            class="primary"
            disabled={running}
            onclick={start}
          >
            {running ? "Converting… " + progress + "%" : "Convert"}<Icon
              name="convert"
            />
          </button>{/if}
      </div>
    </div>
  {/if}
  {#if error}<p class="danger" role="alert">{error}</p>{/if}
  {#if !item}
    <h2>Supported formats</h2>
    <div class="families">
      {#each families as f}<div>
          <Icon name={f[0]} size={21} /><span>
            <b>{f[1]}</b><small>{f[2]}</small>
          </span>
        </div>{/each}
    </div>
  {/if}
  <p class="location">
    <Icon name={output ? "check" : "folder"} size={17} />{output ||
      "Saved in Downloads / Square conversions"}
  </p>
</div>

<style>
  .convert {
    padding: 0 calc(var(--pad) - var(--gutter)) var(--pad) var(--pad);
  }
  .dropbox,
  .job {
    background: var(--bar);
    border-radius: var(--radius);
    padding: 32px 24px;
    text-align: center;
  }
  .dropbox {
    outline: 1px dashed var(--thumb);
    outline-offset: -1px;
    color: var(--tone);
  }
  .dropbox :global(> svg) {
    margin: auto;
  }
  h2 {
    color: var(--ink);
    margin: 16px 0 8px;
  }
  .buttons,
  .formats,
  .source,
  .families > div,
  .location {
    display: flex;
    align-items: center;
    gap: 12px;
  }
  .buttons,
  .formats {
    justify-content: center;
    margin-top: 24px;
  }
  .families {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 12px;
    margin: 12px 0 0;
  }
  .families > div {
    background: var(--bar);
    padding: 16px;
    border-radius: var(--radius);
    color: var(--mute);
  }
  .families b {
    color: var(--ink);
  }
  @media (max-width: 1020px) {
    .families {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
  .location {
    font-size: 13px;
    margin-top: 16px;
    overflow-wrap: anywhere;
  }
  .source strong {
    margin-right: auto;
    overflow-wrap: anywhere;
  }
  .formats {
    margin: 28px 0;
  }
  .format {
    position: relative;
  }
  .format button {
    width: 205px;
    justify-content: space-between;
  }
  .options {
    position: absolute;
    background: var(--layer);
    border-radius: var(--radius);
    z-index: 3;
    max-height: 210px;
    top: 42px;
    padding: 4px;
    box-shadow: 0 6px 25px #0003;
  }
  .track {
    margin-top: 24px;
    background: var(--high);
    height: 6px;
    border-radius: var(--sm);
    overflow: hidden;
  }
  .track div {
    height: 100%;
    background: var(--accent);
    transition: width 0.2s;
  }
  .danger {
    margin-top: 14px;
  }
</style>

