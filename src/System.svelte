<script>
 import {onMount} from 'svelte'
 import {api} from './api'
 import Icon from './Icon.svelte'
  let total=$state([]),rows=$state([]),sort=$state('ram'),volume=$state(null),message=$state(''),changing=false
 const pct=n=>n>=0?n.toFixed(1)+'%':'—'
 const size=n=>n>=1024?(n/1024).toFixed(1)+' GB':Math.round(n)+' MB'
 const meters=$derived([['CPU','system',total[5],pct(total[5])],['RAM','ram',100*total[0]/total[1],size(total[0])+' / '+size(total[1])],['GPU','gpu',total[4],pct(total[4])],['VRAM','disk',total[2]<0||!total[3]?-1:100*total[2]/total[3],total[2]<0||!total[3]?'Unavailable':size(total[2])+' / '+size(total[3])]])
 const settings=[['wallpaper','Wallpaper','image'],['display','Display','pc'],['sound','Sound','volume'],['night','Night light','moon'],['hdr','HDR','sun']]
 let hdr=$state(-1),drives=$state([]),modes=$state([]),selected=$state(''),icons=$state({}),pending=$state(null),working=$state(false)
 const bytes=n=>n>=1099511627776?(n/1099511627776).toFixed(2)+' TB':(n/1073741824).toFixed(1)+' GB'
 const modeName=m=>m.x+' × '+m.y+' · '+m.hz+' Hz'
 async function displays(){
 modes=await api('hub.displayModes');selected=modes.findIndex(m=>m.current).toString()
 }
 async function apply(){
 working=true
 try{await api('hub.applyDisplay',{...modes[Number(selected)],confirmed:true});message='Display mode saved'}catch(e){message=String(e)}finally{await displays();working=false}
 }
 async function closeApp(){
 const r=pending;pending=null
 try{await api('hub.closeApp',{pid:r.pid,born:r.born,confirmed:true});message='Close requested for '+r.name}catch(e){message=String(e)}
 }
 let sorted=$derived([...rows].sort((a,b)=>b[sort]-a[sort]).slice(0,32))
 $effect(()=>{
 for(let r of sorted){
 const k=r.pid+'-'+r.born
 if(k in icons)continue
 icons[k]=''
 api('hub.processIcon',{pid:r.pid,born:r.born}).then(icon=>icons[k]=icon||'').catch(()=>{})
 }
 })
 onMount(()=>{
 api('hub.hdr').then(v=>hdr=v);displays().catch(e=>message=String(e))
 let counter=0
 let done=false,t
 async function sample(){try{if(!document.hidden){let d=await api('hub.metrics');total=d.total;rows=d.rows;if(counter++%8===0)drives=await api('hub.drives');if(!changing)volume=d.volume}}catch(e){message=String(e)}finally{if(!done)t=setTimeout(sample,2000)}}
 sample();return ()=>{done=true;clearTimeout(t)}
 })
 async function action(kind,value){try{if(kind==='hdr'&&hdr>=0)hdr=await api('hub.hdr',{enable:!hdr});else if(kind==='wallpaper')await api('hub.wallpaper');else await api('hub.command',{kind,value});message=''}catch(e){message=String(e)}finally{changing=false}}
</script>
<div class="monitor">
{#if total.length}<div class="meters">{#each meters as [label,icon,v,sub]}
<div class="meter"><div><Icon name={icon} size={17}/>{label}<b>{v>=0?Math.round(v)+'%':'—'}</b></div><div class="track"><i style:width={Math.max(0,Math.min(v,100))+'%'}></i></div><small>{sub}</small></div>
{/each}</div>{:else}<p>Reading Windows counters…</p>{/if}
<div class="drives">
{#each drives as d}<div class="drive"><Icon name="disk" size={18}/><b>{d.drive}</b><div class="track"><i style:width={100*(1-d.free/d.size)+'%'}></i></div><span>{bytes(d.free)} free of {bytes(d.size)}</span></div>{/each}
</div><h2>Windows controls</h2>
<div class="controls">{#each settings as [key,title,icon]}<button onclick={()=>action(key)}><Icon name={icon} size={17}/>{title}{#if key==='hdr'&&hdr>=0} · {hdr?'On':'Off'}{:else if key!=='wallpaper'}<Icon name="open" size={14}/>{/if}</button>{/each}</div>
{#if modes.length}
<div class="display"><Icon name="pc" size={17}/>Primary display
<select aria-label="Resolution and refresh rate" bind:value={selected}>{#each modes as m,i}<option value={String(i)}>{modeName(m)}{m.current?' · current':''}</option>{/each}</select>
<button disabled={working||!modes[Number(selected)]||modes[Number(selected)].current} onclick={apply}>Try for 15s</button></div>
{/if}
{#if volume!==null&&volume>=0}<label class="volume"><Icon name="volume" size={17}/>Volume<input aria-label="Volume" type="range" style:--fill={volume+"%"} min="0" max="100" bind:value={volume} oninput={()=>changing=true} onchange={()=>action('volume',volume)}/>{volume}%</label>{/if}
<h2>Active apps</h2>
{#if pending}<div class="confirm"><span>Ask {pending.name} to close? Save your work first.</span><button onclick={()=>pending=null}>Cancel</button><button onclick={closeApp}>Close window</button></div>{/if}
{#if message}<p role="status">{message}</p>{/if}
<div class="table">
<div class="line"><small>Application</small>{#each [['ram','RAM'],['cpu','CPU'],['gpu','GPU'],['disk','Disk I/O']] as [key,title]}<button class={{sorted:sort===key}} onclick={()=>sort=key}>{title}{sort===key?' ↓':''}</button>{/each}</div>
{#each sorted as r (r.pid)}
<div class="line"><div class="appname">{#if icons[r.pid+'-'+r.born]}<img src={icons[r.pid+'-'+r.born]} alt=""/>{:else}<Icon name="app" size={20}/>{/if}<b title={'PID '+r.pid}>{r.name}</b>{#if r.count>1}<small>({r.count})</small>{/if}</div><span>{size(r.ram)}</span><span>{pct(r.cpu)}</span><span>{pct(r.gpu)}</span><span>{r.disk.toFixed(2)} MB/s</span>{#if r.allow}<button class="tool exit" title={'Close window · '+r.name} onclick={()=>pending=r}><Icon name="close" size={15}/></button>{/if}</div>
{/each}
</div><small>App groups include helpers. RAM uses private working set where available, with total working set as a fallback. I/O includes reads and writes to other devices. GPU values depend on driver support.</small>

</div>
<style>
.meters,.controls{display:grid;grid-template-columns:repeat(4,1fr);gap:12px}
.controls{grid-template-columns:repeat(auto-fit,minmax(134px,1fr))}
.controls button{justify-content:flex-start;padding:12px 16px;gap:12px}
.controls :global(svg:last-child:not(:first-child)){margin-left:auto;color:var(--dim)}
label,.meter>div:first-child{display:flex;align-items:center;gap:8px}
.volume{font-variant-numeric:tabular-nums}.volume input{flex:1;margin:0 8px}
.meter,.table{background:var(--bar);padding:16px;border-radius:var(--radius)}
.meter b{margin-left:auto}.meter :global(svg){color:var(--tone)}
.track{margin:16px 0 12px;background:var(--high);height:6px;border-radius:var(--sm);overflow:hidden}
.track i{display:block;background:var(--tone);height:100%;transition:width .5s ease}
.line{display:grid;align-items:center;grid-template-columns:minmax(140px,2.4fr) 1fr .8fr .8fr 1.25fr 32px;min-height:40px;text-align:right;font-size:13px;font-variant-numeric:tabular-nums}
.line b{text-align:left;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-weight:550}
.line button{background:transparent;justify-content:flex-end;color:var(--mute);padding:0}
.line:nth-child(even){background:color-mix(in srgb,var(--ink) 3%,transparent)}.table{margin-bottom:10px}
@media(max-width:1020px){.meters,.controls{grid-template-columns:1fr 1fr}}

.line button{justify-self:end;width:auto;min-height:26px;padding:0 6px;border-radius:6px;font-size:12px}
.line button.sorted{color:var(--ink)}.line span{padding-right:6px}
.line small:first-child{text-align:left}
.line .exit{justify-self:center;justify-content:center;width:26px;height:26px}
.exit:hover{color:var(--danger)}
.appname,.drive,.display,.confirm{display:flex;align-items:center;gap:10px;min-width:0}
.appname img{width:21px;height:21px;object-fit:contain}
.drive,.display,.confirm,.volume{padding:12px 16px;min-height:60px;background:var(--bar);border-radius:var(--radius);margin-top:12px}
.drive .track{margin:0 8px;flex:1}
.drive span{font-size:13px;font-variant-numeric:tabular-nums}
.confirm{position:fixed;inset:auto 10% 24px;z-index:10;background:var(--bg);box-shadow:0 6px 36px #0005}.confirm span{flex:1}
.display{flex-wrap:wrap}
select{font:inherit;margin-left:auto;border-radius:8px;color:var(--ink);background:var(--layer);padding:9px}
option{background:var(--bg)}
.table{overflow:auto;padding:8px}.line{min-width:500px;gap:4px;padding:4px 8px;border-radius:var(--sm)}
@media(max-width:980px){.line{font-size:12px}}
</style>


