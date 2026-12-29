<script>
 import {onMount} from 'svelte'
 import {ArrowUpRight,Download,RefreshCw,Check,TriangleAlert,X} from '@lucide/svelte'
 import MarkdownIt from 'markdown-it'
 import {api} from './api'
 // Release notes come from GitHub. HTML, links and images stay plain text.
 const markdown=new MarkdownIt({html:false,breaks:true}).disable(['link','image','autolink'])
 let {version,paused,open=$bindable(false),busy=$bindable(false)}=$props()
 let release=$state.raw(null),error=$state(''),dialog=$state(),pending=$state(false)
 let disposed=false
 const available=$derived(release?.available)
 function close(){
   pending=false;open=false
   dialog?.close()
 }
 $effect(()=>{
   if(pending&&!paused&&!open){dialog?.showModal();open=true}
 })
 onMount(()=>{
   const first=setTimeout(()=>check(false),2500)
   const periodic=setInterval(()=>check(false),6*60*60*1000)
   return ()=>{disposed=true;clearTimeout(first);clearInterval(periodic)}
 })
 export async function check(manual=true){
   if(busy||open||(!manual&&pending))return
   busy=true;release=null;error=''
   pending=manual
   try{
     const info=await api('updates.check',{manual})
     if(disposed)return
     release=info
     if(!manual&&info?.available)pending=true
   }catch(e){if(manual)error=String(e)}
   finally{busy=false}
 }
 async function action(kind){
   const asset=kind==='download'?release.installer:null
   try{
     await api(kind==='skip'?'updates.skip':'updates.open',{tag:release.tag,asset})
     close()
   }catch(e){error=String(e)}
 }
</script>

<dialog bind:this={dialog} aria-labelledby="release-title" oncancel={close} onclose={close}>
 <div class="top">
   <div class="symbol">
    {#if busy}<RefreshCw class="rotation" size={22}/>
    {:else if error}<TriangleAlert size={22}/>
    {:else if available}<Download size={22}/>
    {:else}<Check size={22}/>{/if}
   </div>
   <button class="tool" title="Close update window" onclick={close}><X size={18}/></button>
 </div>
 <h2 id="release-title">{busy?'Checking for updates…':error?'Update unavailable':available?'Square '+release.latest+' is available':'You’re up to date'}</h2>
 {#if error}
   <p role="alert">{error}</p>
 {:else if available}
   <p>Installed version {version} · Tonuxy/Square on GitHub</p>
   {#if release.notes}<div class="notes">{@html markdown.render(release.notes)}</div>{/if}
   <p>Downloads open in your browser. You choose when to install.</p>
 {:else if release}
   <p>Square {version} is installed. There’s no newer stable release on GitHub.</p>
 {:else}<p>Checking GitHub for a newer version of Square {version}.</p>{/if}
 <div class="actions">
   {#if available&&!error}
    <button class="skip" onclick={()=>action('skip')}>Skip this version</button>
    <button onclick={close}>Later</button>
    {#if release.installer}<button class="primary" onclick={()=>action('download')}><Download size={16}/>Download</button>
    {:else}<button class="primary" onclick={()=>action('view')}>View release <ArrowUpRight size={16}/></button>{/if}
   {:else}
    <button class="primary" onclick={close}>{busy?'Dismiss':'Done'}</button>
   {/if}
 </div>
 {#if available&&release.installer&&!error}
  <button class="link" onclick={()=>action('view')}>View release on GitHub <ArrowUpRight size={14}/></button>
 {/if}
</dialog>

<style>
 dialog{margin:auto;padding:24px;width:min(470px,90vw);border:0;border-radius:20px;box-shadow:0 20px 70px #0005,inset 0 1px var(--edge);background:color-mix(in srgb,var(--bar) 94%,transparent);backdrop-filter:blur(32px);color:var(--ink)}
 dialog::backdrop{background:#07080d66;backdrop-filter:blur(6px)}
 .top,.actions{display:flex;align-items:center;justify-content:space-between}
 .top{align-items:flex-start}
 .symbol{display:grid;place-items:center;width:44px;height:44px;border-radius:13px;background:color-mix(in srgb,var(--tone) 15%,transparent);color:var(--tone)}
 h2{margin:18px 0 6px;font-size:22px;letter-spacing:-.6px}
 p{margin:8px 0 0;color:var(--mute);line-height:1.55;font-size:13px}
 .notes{margin:16px 0;padding:14px;max-height:24vh;overflow-y:auto;overflow-wrap:anywhere;user-select:text;background:var(--layer);border-radius:10px;font-size:13px;line-height:1.5}
 .notes :global(:is(h1,h2,h3,h4)){margin:14px 0 6px;font-size:14px;letter-spacing:0}
 .notes :global(:is(p,ul,ol)){margin:6px 0;color:var(--mute);font-size:13px}.notes :global(:is(ul,ol)){padding-left:18px}
 .notes :global(:first-child){margin-top:0}.notes :global(:last-child){margin-bottom:0}
 .notes :global(code){font:12px Consolas,monospace;background:var(--high);border-radius:5px;padding:1px 5px}
 .actions{gap:8px;margin-top:22px;justify-content:flex-end;flex-wrap:wrap}
 .skip,.link{background:transparent;color:var(--mute);font-size:13px}
 .skip{margin-right:auto;padding:0 6px}
 .link{min-height:26px;margin:12px auto 0;color:var(--tone)}
 @media(prefers-reduced-motion:no-preference){.symbol :global(.rotation){animation:spin 1.1s linear infinite}}
 @keyframes spin{to{transform:rotate(360deg)}}
</style>
