<script>
  import { UserRound } from "@lucide/svelte";
  let { person, size = 34, online = undefined } = $props();
</script>

<span class="portrait" style:width={size + "px"} style:height={size + "px"}>
  {#if person?.photo}
    <img alt="" src={person.photo} />
  {:else}
    <UserRound size={Math.round(size * 0.55)} strokeWidth={1.85} />
  {/if}
  {#if online !== undefined}<i
      class={{ online }}
      title={online ? "Online" : "Offline"}
    ></i>{/if}
</span>

<style>
  .portrait {
    position: relative;
    display: grid;
    place-items: center;
    flex: none;
    border-radius: 50%;
    background: color-mix(in srgb, var(--accent) 15%, var(--bar));
    color: var(--tone);
  }
  img {
    width: 100%;
    height: 100%;
    border-radius: inherit;
    object-fit: cover;
  }
  i {
    position: absolute;
    width: 11px;
    height: 11px;
    right: -1px;
    bottom: -1px;
    border-radius: 50%;
    background: var(--dim);
    border: 2px solid var(--bar);
  }
  i.online {
    background: var(--accent);
  }
</style>
