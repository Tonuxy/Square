<script>
  import { api } from "./api";
  import Icon from "./Icon.svelte";
  let { item } = $props();
  let src = $state(),
    visible = $state(false);
  function watch(node) {
    let observer = new IntersectionObserver(
      ([entry]) => {
        if (entry.isIntersecting) {
          visible = true;
        } else {
          visible=false;src=undefined;loaded=""
        }
      },
      { rootMargin: "160px" },
    );
    observer.observe(node);
    return {
      destroy() {
        observer.disconnect();
      },
    };
  }
  let loaded = $state("");
  $effect(() => {
    if (visible && item.has_art && loaded !== item.id) {
      loaded = item.id;
      api("art", { id: item.id })
        .then((a) => {if(visible)src=a})
        .catch(() => {});
    }
  });
</script>

<span
  class={["art", { cover: item.cover, missing: !item.installed }]}
  {@attach (node) => watch(node).destroy}
>
  {#if src}<img alt="" {src} draggable="false" />{:else}<Icon
      name={item.kind === "Game"
        ? "games"
        : item.kind === "Folder"
          ? "folder"
          : "file"}
      size={36}
    />{/if}
</span>

