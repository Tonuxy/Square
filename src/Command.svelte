<script>
 import {onMount,tick} from 'svelte'
 import {listen} from '@tauri-apps/api/event'
 import {getCurrentWindow} from '@tauri-apps/api/window'
 import {api,edges} from './api'
 import {suggest,clean} from './match'
 import Icon from './Icon.svelte'
 let {floating=false,query='',updated=()=>{}}=$props()
 const win=getCurrentWindow()
 let text=$state(''),lib=$state({items:[],groups:[]}),extra=$state([]),index=$state(0),confirm=$state(null),newName=$state(''),msg=$state(''),input=$state(),list=$state(),version=$state(0),cache=$state({}),waiting=$state(false)
 let raw=$derived((floating?text:query).trim().toLowerCase()),term=$derived(clean(raw))
 let fresh=$state(''),queued=''
 const icon=i=>i.kind==='Game'?'games':i.kind==='Folder'?'folder':i.kind==='App'?'app':'file'
 const card=(i,score=0)=>({name:i.name,meta:i.provider+' · '+i.kind,score,item:i,icon:icon(i)})
 // The folder says more about a file than its whole path does.
 const place=p=>p.startsWith('shell:')?'':p.split(/[\\/]/).slice(1,-1).filter(v=>!/^users$/i.test(v)).slice(-2).join(' › ')
 let results=$derived.by(()=>{
  if(term){
   const all=[...suggest(raw),...extra].sort((a,b)=>b.score-a.score),best=Math.max(0,...extra.map(r=>r.score))
   return all.filter(r=>r.clip||r.kind||best<120||r.score>=best-62).slice(0,16)
  }
  const recent=lib.items.filter(i=>i.installed&&(i.last||i.favorite)).sort((a,b)=>b.last-a.last).slice(0,8).map(i=>card(i))
  return recent.length?recent:['settings','downloads','wifi','bluetooth'].flatMap(suggest)
 })
 let selected=$derived(results[index])
 async function reload(){
 const d=await api('init');lib=d.lib
 if(floating){document.documentElement.classList.toggle('light',lib.settings.light);document.documentElement.style.setProperty('--accent',lib.settings.accent)}
 }
 onMount(()=>{
 reload()
 const off=[listen('index-ready',()=>version++),listen('scanned',e=>lib=e.payload),listen('activate',()=>{text='';msg='';confirm=null;reload();input?.focus()})]
 if(floating)input?.focus()
 return ()=>off.forEach(p=>p.then(f=>f()))
 })
 $effect(()=>{
 const q=term;version; index=0;queued='';confirm=null;msg=''
 let alive=true
 if(!q){extra=[];fresh='';return}
 let t=setTimeout(async()=>{
 try{
 const {items,results:files,clips}=await api('hub.find',{q,clips:true})
 if(!alive)return
 extra=[...items.flatMap(({id,score})=>{const i=lib.items.find(v=>v.id===id);return i?[card(i,score)]:[]}),...files.map(({entry:f,score})=>({entry:f,name:f.name,score,meta:[f.kind,place(f.path)].filter(Boolean).join(' · '),icon:icon(f)})),...clips.map(c=>({clip:c,name:c.name,meta:'Clipboard · '+new Date(c.created).toLocaleString(),icon:'clipboard',score:50}))]
 fresh=q
 if(queued===q){queued='';await tick();run(results[0])}
 }catch(e){if(alive){extra=[];fresh=q;msg=String(e)}}
 },45)
 return ()=>{alive=false;clearTimeout(t)}
 })
 $effect(()=>{
 const r=results.slice(Math.max(index-4,0),index+9)
 for(const hit of r){
 let key=hit.item?.id||hit.entry?.key
 if(!key||key in cache)continue
 cache[key]=''
 api(hit.item?'art':'hub.icon',{id:key,key}).then(v=>cache[key]=v||'').catch(()=>{})
 }
 })
 let notification
 function notice(value){clearTimeout(notification);msg=value;notification=setTimeout(()=>msg='',2700)}
 function close(){if(floating){text='';confirm=null;extra=[];cache={};win.close()}}
 async function run(r,act='open',approved=false){
 if(!r||waiting)return
 let f=r.entry,key=f?.key
 if(!approved&&(act==='delete'||act==='rename'||r.kind==='empty')){
 newName=f?.path.split(/[\\/]/).pop()||''
 confirm={r,act}
 await tick();document.querySelector('.ask input,.ask .approve')?.focus();return
 }
 waiting=true
 try{
 let message='Done'
 if(act==='pin'){
 lib=await api(r.item?'favorite':'hub.pin',{key,id:r.item?.id});updated(lib);message='Favorites updated'
 }else if(act!=='open'){
 await api('hub.'+act,{key,name:newName,confirmed:approved});message=act==='copyPath'?'Path copied':'File updated'
 if(act!=='copyPath'){extra=[];await reload();updated(lib)}
 }else if(r.kind){message=await api('hub.command',{kind:r.kind,value:r.value,confirmed:approved})||r.name}
 else if(r.clip){await api('copy',{id:r.clip.id});message='Copied to clipboard'}
 else if(r.item){
 if(!r.item.installed)throw Error('Unavailable. Use Games to check installation options.')
 lib=await api('open',{id:r.item.id});updated(lib);message='Opening '+r.name
 }else {await api('hub.open',{key});message='Opening '+r.name}
 confirm=null;notice(message)
 if(floating&&act==='open')setTimeout(close,550)
 }catch(e){notice(String(e))}finally{waiting=false}
 }
 function keys(e){
 if(confirm){if(e.key==='Escape'){e.preventDefault();e.stopImmediatePropagation();confirm=null;input?.focus()}return}
 if(e.key==='Escape'&&floating){close();return}
 if(!floating&&!e.target.closest('.search,.command'))return
 // Results belong to the previous text until the new search returns.
 if(e.key==='Enter'&&term&&fresh!==term&&e.target.tagName==='INPUT'){e.preventDefault();queued=term;return}
 if(e.key==='ArrowDown'||e.key==='ArrowUp'){
 e.preventDefault();index=(index+(e.key==='ArrowDown'?1:-1)+results.length)%Math.max(1,results.length)
 tick().then(()=>list?.children[index]?.scrollIntoView({block:'nearest'}));return
 }
 if(!selected)return
 if(e.key==='Enter'&&e.target.tagName==='INPUT'){e.preventDefault();run(selected)}
 if(e.ctrlKey&&e.key.toLowerCase()==='p'&&(selected.entry||selected.item)){e.preventDefault();run(selected,'pin')}
 if(selected.entry&&selected.entry.kind!=='App'){
 if(e.key==='F2'){e.preventDefault();run(selected,'rename')}
 if(e.key==='Delete'&&e.shiftKey){e.preventDefault();run(selected,'delete')}
 if(e.ctrlKey&&e.shiftKey&&e.key.toLowerCase()==='c'){e.preventDefault();run(selected,'copyPath')}
 }
 }
</script>
<svelte:window onkeydown={keys}/>
<div class={['command',{floating}]}>
{#if floating}<header data-tauri-drag-region><Icon name="command" size={23}/><input aria-label="Square Command" placeholder="Search or type a command" bind:this={input} bind:value={text}/><button onclick={close}>Esc</button></header>{/if}
<div class="found scroll" bind:this={list} {@attach n=>edges(n).destroy}>
{#each results as r,i}
<button class={['hit',{picked:i===index}]} title={r.entry&&place(r.entry.path)?r.entry.path:undefined} onclick={()=>run(r)} onfocus={()=>index=i} oncontextmenu={e=>{e.preventDefault();index=i}}>
{#if cache[r.item?.id||r.entry?.key]}<img src={cache[r.item?.id||r.entry?.key]} alt=""/>{:else}<span class="glyph"><Icon name={r.icon} size={22}/></span>{/if}
<span class="description"><b>{r.name}</b><small>{r.meta}</small></span>{#if i===index}<kbd>Enter</kbd>{/if}</button>
{:else}{#if fresh===term}<p>No matches. Try fewer letters or another word.</p>{/if}{/each}
</div>
<footer>
{#if msg}<span role="status">{msg}</span>{:else if selected}
<small>{selected.clip?'Copy':selected.kind?'Run command':'Open'} · Enter</small>
{#if selected.item||selected.entry}<button title="Ctrl+P" onclick={()=>run(selected,'pin')}><Icon name="star" size={15}/>{selected.item?.favorite?'Unfavorite':'Favorite'}</button>{/if}
{#if selected.entry&&selected.entry.kind!=='App'}
<button title="Ctrl+Shift+C" onclick={()=>run(selected,'copyPath')}>Copy path</button><button title="F2" onclick={()=>run(selected,'rename')}>Rename</button><button class="danger" title="Shift+Delete" onclick={()=>run(selected,'delete')}>Delete</button>
{/if}{/if}
</footer>
{#if confirm}
<div class="shade"><form class="dialog ask" onsubmit={e=>{e.preventDefault();run(confirm.r,confirm.act,true)}}>
<h2>{confirm.act==='rename'?'Rename on disk':confirm.act==='delete'?'Move to Recycle Bin?':'Empty Recycle Bin?'}</h2><p>{confirm.r.entry?.path||'This permanently removes the items in your Windows Recycle Bin.'}</p>
{#if confirm.act==='rename'}<input bind:value={newName} required/>{/if}
{#if msg}<p>{msg}</p>{/if}
<div class="end"><button type="button" onclick={()=>confirm=null}>Cancel</button><button class="primary approve" disabled={waiting}>Confirm</button></div>
</form></div>
{/if}
</div>
<style>
.command{display:flex;flex-direction:column;max-height:calc(100vh - 185px);background:var(--bar);border-radius:var(--radius);overflow:hidden}
.floating{max-height:100vh;height:100vh;border-radius:0}
header{height:64px;padding:12px 16px 12px 20px;gap:12px;color:var(--tone)}
header input{font-size:19px;color:var(--ink);flex:1;outline:none!important}
.found{padding:8px;flex:1;min-height:110px}
.hit{width:100%;background:transparent;justify-content:flex-start;gap:12px;padding:8px 12px;text-align:left}
.picked{background:color-mix(in srgb,var(--accent) 14%,transparent)!important}
.description{min-width:0;flex:1}.description b,.description small{display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
img,.glyph{width:34px;height:34px;object-fit:contain;display:grid;place-items:center;color:var(--tone)}
footer{display:flex;align-items:center;padding:8px 12px 8px 20px;min-height:52px;gap:8px;background:var(--layer);flex-wrap:wrap}
footer small{margin:0 auto 0 0}footer button,header button{padding:0 10px;background:var(--high);font-size:12px;min-height:32px}
.ask input{margin-top:12px}
.found p{padding:16px}
</style>
