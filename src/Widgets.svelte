<script>
 import {onMount} from 'svelte'
 import {listen} from '@tauri-apps/api/event'
 import Calendar from './Calendar.svelte'
 import Gauges from './Gauges.svelte'
 import Playing from './Playing.svelte'
 import Icon from './Icon.svelte'
 import {api,edges} from './api'
 import {getCurrentWindow} from '@tauri-apps/api/window'
 let {dock=false,single=''}=$props()
 const win=getCurrentWindow(),gap=16
 // Board heights fit each widget's content so cards pack without empty space.
 const all={Clock:['clock',292],Weather:['weather',292],Calendar:['calendar',340],System:['system',292],Time:['timer',176],Playing:['games',176]}
 let originX=$state(0),originY=$state(0)
 let positions=$state({}),width=$state(0),board=$state(),picked=$state(''),offsetX=0,offsetY=0
 let order=$state(Object.keys(all)),pinned=$state([]),now=$state(new Date()),city=$state(''),weather=$state(null),events=$state({}),error=$state(''),edit=$state(false),loading=$state(false),drag=$state(null),x=$state(0),y=$state(0)
 const columns=$derived(Math.max(1,Math.floor((width+gap)/(260+gap))))
 const cardWidth=$derived(Math.max(1,(width-gap*(columns-1))/columns))
 const layout=$derived.by(()=>{
 const tops=Array(columns).fill(0),out={}
 for(const n of order){
 const c=tops.indexOf(Math.min(...tops)),saved=positions[n]
 out[n]=saved?{x:Math.round(saved.x*(width-cardWidth)),y:saved.y}:{x:c*(cardWidth+gap),y:tops[c]}
 if(!saved)tops[c]+=all[n][1]+gap
 }
 return out
 })
 let height=$derived(Math.max(300,...order.map(n=>layout[n].y+all[n][1])))
 function float(name,drop=false){api('hub.float',{name,drop}).catch(e=>error=String(e))}
 function reset(){positions={};save()}
 const startSecond=new Date().getSeconds()
 let visible=$derived(single?[single]:dock?pinned:order)
 function save(){return api('hub.save',{key:'widgets',data:{order,pinned,city,weather,positions}})}
 async function load(){
 const [d,e]=await Promise.all([api('hub.load',{key:'widgets'}),api('hub.load',{key:'essentials'})])
 events=e?.events||{}
 if(d){
 positions=d.positions||{};city=d.city;weather=d.weather
 pinned=d.pinned.filter(n=>all[n]);order=[...new Set([...d.order.filter(n=>all[n]),...Object.keys(all)])]
 }
 }
 onMount(()=>{
 load().then(()=>{if(city&&weather&&(!weather.daily||Date.now()-weather.updated>1800000))forecast()})
 let pending
 const moved=single?win.onMoved(()=>{clearTimeout(pending);pending=setTimeout(()=>api('hub.position',{name:single}),250)}):null
 const off=listen('saved',e=>{if(e.payload==='widgets'||e.payload==='essentials')load()})
 const t=setInterval(()=>now=new Date(),1000)
 const w=setInterval(()=>{if(city&&weather&&!edit)forecast()},1800000)
 return ()=>{clearTimeout(pending);moved?.then(f=>f());clearInterval(t);clearInterval(w);off.then(f=>f())}
 })
 async function forecast(){
 if(!city.trim()||loading)return
 loading=true
 try{weather={...await api('hub.weather',{city}),updated:Date.now()};error='';edit=false;await save()}catch{error='Weather unavailable. Check the city or connection.'}finally{loading=false}
 }
 function sky(c,day=1){return c===0?['Clear',day?'sun':'moon']:c<=2?['Partly cloudy',day?'weather':'cloudmoon']:c===3?['Cloudy','cloud']:c<=48?['Fog','fog']:c<=57?['Drizzle','drizzle']:c<=67?['Rain','rain']:c<=77?['Snow','snow']:c<=82?['Showers','rain']:c<=86?['Snow showers','snow']:['Thunderstorms','storm']}
 const outside=$derived(weather?sky(weather.now.weather_code,weather.now.is_day):[])
 const deg=n=>Math.round(n)+'°'
 const dayName=d=>new Date(d+'T12:00').toLocaleDateString(undefined,{weekday:'short'})
 function weekOf(d){const t=new Date(Date.UTC(d.getFullYear(),d.getMonth(),d.getDate()));t.setUTCDate(t.getUTCDate()+4-(t.getUTCDay()||7));return Math.ceil(((t-Date.UTC(t.getUTCFullYear(),0,1))/86400000+1)/7)}
 const longDate=$derived(now.toLocaleDateString(undefined,{weekday:'long',month:'long',day:'numeric'}))
 async function pin(name){
 if(!pinned.includes(name))pinned=[...pinned,name]
 await save();await api('hub.dock')
 }
 async function remove(name){pinned=pinned.filter(n=>n!==name);await save();if(!pinned.length)await api('hub.undock')}
 function begin(e,name){
 if(e.button!==0)return
 if(single){win.startDragging();return}
 e.preventDefault();e.currentTarget.setPointerCapture(e.pointerId)
 const rect=e.currentTarget.closest('.widget').getBoundingClientRect()
 originX=e.clientX;originY=e.clientY;offsetX=e.clientX-rect.x;offsetY=e.clientY-rect.y
 x=e.clientX;y=e.clientY;drag=picked=name
 }
 function move(e){if(drag){x=e.clientX;y=e.clientY}}
 // Line up with a column or a neighbouring card when it is close.
 function snap(v,lines){const near=lines.reduce((a,b)=>Math.abs(b-v)<Math.abs(a-v)?b:a,Infinity);return Math.abs(near-v)<=20?near:v}
 function end(e){
 if(!drag)return
 const name=drag;drag=null
 const el=document.elementFromPoint(e.clientX,e.clientY)
 if(!el||e.clientX<0||e.clientY<0||e.clientX>=innerWidth||e.clientY>=innerHeight){float(name,true);return}
 if(!dock&&el.closest('.dropWidget')){pin(name);return}
 if(dock){
 const target=el.closest('[data-widget]')?.dataset.widget
 if(!target||target===name)return
 const list=[...pinned];list.splice(list.indexOf(name),1);list.splice(pinned.indexOf(target),0,name);pinned=list
 }else{
 if(Math.hypot(e.clientX-originX,e.clientY-originY)<4)return
 const box=board.getBoundingClientRect(),free=Math.max(1,width-cardWidth)
 // The other cards stay where they are once one has been placed by hand.
 const fixed=Object.fromEntries(order.map(n=>[n,{x:layout[n].x/free,y:layout[n].y}]))
 const others=order.filter(n=>n!==name).map(n=>layout[n].y).concat(order.filter(n=>n!==name).map(n=>layout[n].y+all[n][1]+gap),0)
 const left=snap(e.clientX-box.x-offsetX,Array.from({length:columns},(_,i)=>i*(cardWidth+gap)))
 fixed[name]={x:Math.min(1,Math.max(0,left/free)),y:Math.max(0,Math.round(snap(e.clientY-box.y-offsetY,others)))}
 // Cards under the dropped one slide down instead of hiding behind it.
 const placed=[name]
 for(const n of order.filter(n=>n!==name).sort((a,b)=>fixed[a].y-fixed[b].y)){
 const hits=m=>Math.abs(fixed[m].x-fixed[n].x)*free<cardWidth&&fixed[n].y<fixed[m].y+all[m][1]&&fixed[m].y<fixed[n].y+all[n][1]
 for(let m;m=placed.find(hits);)fixed[n].y=fixed[m].y+all[m][1]+gap
 placed.push(n)
 }
 positions=fixed
 }
 save()
 }
</script>
<div class={['widgets',{dock,solo:!!single}]} {@attach n=>edges(n).destroy}>
{#if dock}<div class="top bar"><b>Square Widgets</b><button title="Close desktop panel" class="tool" onclick={()=>api('hub.undock')}><Icon name="close"/></button></div>
{:else if !single}
<div class="arrange"><button class="dropWidget" onclick={()=>pin(pinned[0]||order[0])}><Icon name="dock"/>{drag?'Drop here to dock on your desktop':'Desktop panel'}<small>Drag here to dock or outside to float</small></button><button onclick={reset} title="Reset positions"><Icon name="reset" size={16}/>Reset</button></div>
{/if}
<div class={['board',{free:!dock&&!single}]} bind:this={board} bind:clientWidth={width} style:height={!dock&&!single?height+"px":undefined}>
{#each visible as name (name)}
<div class={['widget',{front:picked===name,lifted:drag===name&&!dock}]} data-widget={name} style:transform={drag===name&&!dock?'translate('+(x-originX)+'px,'+(y-originY)+'px)':undefined} style:height={single?undefined:all[name][1]+'px'} style:width={!dock&&!single?cardWidth+'px':undefined} style:left={layout[name].x+'px'} style:top={layout[name].y+'px'}>
<div class="top"><button class="grip" title="Drag to arrange" onpointerdown={e=>begin(e,name)} onpointermove={move} onpointerup={end} onpointercancel={()=>drag=null}><Icon name={all[name][0]} size={16}/><b>{name}</b></button>
<div class="tools">
{#if name==='Weather'&&weather}<button class="tool" title="Change city" onclick={()=>edit=!edit}><Icon name="edit" size={16}/></button>{/if}
{#if single}
<button class="tool" title="Close widget" onclick={()=>api('hub.dismiss',{name})}><Icon name="close" size={17}/></button>
{:else}
<button class="tool" title="Float on desktop" onclick={()=>float(name)}><Icon name="float" size={17}/></button>
<button class="tool" title={dock?'Remove widget':'Dock to edge'} onclick={()=>dock?remove(name):pin(name)}><Icon name={dock?'close':'dock'} size={17}/></button>
{/if}</div></div>
<div class={["content",{upper:name==="Calendar"}]}>
{#if name==='Clock'}
<div class="dial">{#each Array(60) as _,i}<i class={{major:i%5===0}} style:transform={'rotate('+i*6+'deg)'}></i>{/each}
<span style:transform={'rotate('+((now.getHours()%12)*30+now.getMinutes()/2)+'deg)'}></span>
<span class="minute" style:transform={'rotate('+(now.getMinutes()*6+now.getSeconds()/10)+'deg)'}></span>
<span class="second" style:animation-delay={-startSecond+'s'}></span></div>
<p class="date">{longDate}</p>
{:else if name==='Time'}
<div class="digital">{now.toLocaleTimeString(undefined,{hour:'2-digit',minute:'2-digit'})}<small>{String(now.getSeconds()).padStart(2,'0')}</small></div><p class="date">{longDate} · Week {weekOf(now)}</p>
{:else if name==='Calendar'}<Calendar {events} today={now}/>
{:else if name==='System'}<Gauges/>
{:else if name==='Playing'}<Playing compact/>
{:else}
{#if weather&&!edit}
<div class="current"><Icon name={outside[1]} size={46}/><strong>{deg(weather.now.temperature_2m)}</strong><div><b>{weather.place}</b><small>{outside[0]}</small></div></div>
<div class="facts">
{#if weather.now.apparent_temperature!==undefined}<span>Feels like {deg(weather.now.apparent_temperature)}</span>{/if}
<span><Icon name="wind" size={14}/>{Math.round(weather.now.wind_speed_10m)} km/h</span>
{#if weather.now.relative_humidity_2m!==undefined}<span><Icon name="humidity" size={14}/>{weather.now.relative_humidity_2m}%</span>{/if}
</div>
{#if weather.daily}<div class="week">{#each weather.daily.time as d,i}<div title={sky(weather.daily.weather_code[i])[0]}><small>{i?dayName(d):'Today'}</small><Icon name={sky(weather.daily.weather_code[i])[1]} size={20}/><b>{deg(weather.daily.temperature_2m_max[i])}</b><small>{deg(weather.daily.temperature_2m_min[i])}</small></div>{/each}</div>{/if}
<button class="update" title="Refresh weather" onclick={forecast}>{loading?'Refreshing…':'Open-Meteo · '+new Date(weather.updated).toLocaleTimeString(undefined,{hour:'2-digit',minute:'2-digit'})}</button>
{:else}
<form onsubmit={e=>{e.preventDefault();forecast()}}><input placeholder="City" bind:value={city} maxlength="96" required/><button class="primary" disabled={loading}>{loading?'Loading…':'Get weather'}</button></form>
<small>Only your city is sent to Open-Meteo for weather.</small>
{/if}
{#if error}<small role="status">{error}</small>{/if}
{/if}
</div></div>
{/each}
</div></div>
{#if drag&&dock}<div class="ghost" style:left={x+10+'px'} style:top={y+10+'px'}>{drag}</div>{/if}
<style>
.arrange{display:flex;align-items:stretch;gap:12px;margin-bottom:16px}
.dropWidget{flex:1;padding:12px 16px;justify-content:flex-start;background:var(--bar);color:var(--tone)}
.dropWidget small{margin:0 0 0 auto}
.board{display:grid;gap:12px;align-items:start}
.free{display:block;position:relative}
.free .widget{position:absolute}
.free .front{z-index:2}
.free .lifted{opacity:.86;pointer-events:none;box-shadow:0 12px 30px #0003}
.widget{display:flex;flex-direction:column;min-width:0;padding:12px 16px 16px;border-radius:var(--radius);background:var(--glass);backdrop-filter:blur(20px)}
.top{display:flex;align-items:center;gap:2px;margin-bottom:8px;flex-shrink:0}
.bar{padding:0 4px 4px 8px}.bar b{margin-right:auto}
.grip{flex:1;justify-content:flex-start;background:none!important;padding:0;gap:8px;cursor:grab;touch-action:none;color:var(--mute);min-height:34px}
.grip:active{cursor:grabbing}
.grip b{font-size:13px;font-weight:600}
.tools{display:flex;margin-right:-8px;opacity:0;transition:opacity var(--motion)}
.widget:hover .tools,.widget:focus-within .tools{opacity:1}
@media(hover:none){.tools{opacity:1}}
.content{flex:1;min-height:0;display:flex;flex-direction:column;justify-content:center}
.upper{justify-content:flex-start}
.dial{height:176px;width:176px;margin:auto;border-radius:50%;background:var(--layer);position:relative}
.dial i,.dial span{position:absolute;background:var(--dim)}
.dial i{left:calc(50% - .5px);width:1px;top:5%;height:3%;transform-origin:center 1500%;opacity:.55}
.dial .major{left:calc(50% - 1px);width:2px;height:6%;transform-origin:center 750%;background:var(--ink);opacity:.8}
.dial span{bottom:50%;transform-origin:bottom center;height:25%;background:var(--ink);border-radius:var(--sm);width:5px;left:calc(50% - 2.5px)}
.dial .minute{height:37%;width:3px;left:calc(50% - 1.5px)}
.dial .second{height:41%;background:var(--tone);animation:turn 60s linear infinite;width:2px;left:calc(50% - 1px)}
.dial:after{content:'';position:absolute;inset:47%;border-radius:50%;background:var(--tone)}
@keyframes turn{to{transform:rotate(360deg)}}
.date{text-align:center;font-size:13px;margin-top:8px}
.date::first-letter{text-transform:uppercase}
.digital{font-size:52px;line-height:1.1;letter-spacing:-2px;font-weight:680;font-variant-numeric:tabular-nums;text-align:center}
.digital small{display:inline;font-size:20px;letter-spacing:0;font-weight:600;margin-left:6px;color:var(--tone)}
.current{display:flex;align-items:center;gap:12px;min-width:0}
.current :global(svg){color:var(--tone)}
.current strong{font-size:44px;line-height:1;letter-spacing:-2px;font-weight:680;font-variant-numeric:tabular-nums}
.current div{min-width:0;margin-left:auto;text-align:right}
.current b{display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.current small{justify-content:flex-end;margin-top:2px}
.facts{display:flex;flex-wrap:wrap;gap:4px 12px;margin:12px 0;color:var(--mute);font-size:12.5px}
.facts span{display:flex;align-items:center;gap:4px}
.week{display:grid;grid-template-columns:repeat(5,1fr);gap:4px;background:var(--layer);border-radius:8px;padding:10px 4px;text-align:center}
.week div{display:grid;justify-items:center;gap:4px;min-width:0}
.week small{margin:0;font-size:11.5px}.week b{font-size:13px;font-variant-numeric:tabular-nums}
.week :global(svg){color:var(--tone)}
.update{align-self:flex-start;font-size:11.5px;font-weight:500;min-height:20px;margin-top:8px;background:none!important;color:var(--dim);padding:0}
.update:hover{color:var(--tone)}
form{display:grid;gap:8px;margin-bottom:8px}
form input{width:100%;padding:11px 12px;background:var(--layer);border-radius:var(--radius)}
.ghost{position:fixed;z-index:8;background:var(--accent);color:var(--on);pointer-events:none;padding:12px;border-radius:var(--radius)}
.dock{height:100vh;overflow:auto;background:var(--bg);padding:12px}
.solo{height:100vh}
.solo .board{display:block;height:100%}
.solo .widget{border-radius:0;height:100%;background:var(--bg)}
.solo .tools{opacity:1}
@media(max-width:940px){.dropWidget small{display:none}}
</style>
