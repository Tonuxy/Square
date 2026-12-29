<script>
 import {onMount} from 'svelte'
 import {AudioLines,Mic,MicOff,Headphones,HeadphoneOff,ScreenShare,ScreenShareOff,PhoneOff,Maximize2,Pin,PinOff,Phone,Volume2} from '@lucide/svelte'
 import Avatar from './PartyAvatar.svelte'
 let {members,people,uid,talking,videos,live,joined,muted,deafened,started,leave,blocked,resume,linked,levels,setLevel,inside,join}=$props()
 let clock=$state(Date.now()),pin=$state(''),wanted=$state(''),fullError=$state(false)
 const focus=$derived(members.find(m=>m.uid===pin))
 const share=$derived(videos[wanted]?wanted:Object.keys(videos)[0])
 // Your own view of each person. Speaking and connection are only known from inside the call.
 const tiles=$derived(members.map(m=>{
   const self=inside&&m.uid===uid,off=self?muted:m.muted
   return {...m,self,off,voice:inside&&!off&&!!talking[m.uid],waiting:inside&&joined&&!self&&!linked[m.uid],
     name:people[m.uid]?.name||'Party member',chosen:inside&&share?share===m.uid:pin===m.uid}
 }))
 const elapsed=$derived(Math.max(0,Math.floor((clock-started)/1000)))
 const time=$derived([...(elapsed>=3600?[Math.floor(elapsed/3600)]:[]),Math.floor(elapsed/60)%60,elapsed%60].map(n=>String(n).padStart(2,'0')).join(':'))
 onMount(()=>{const t=setInterval(()=>clock=Date.now(),1000);return ()=>clearInterval(t)})
 function pick(m){
   pin=pin===m.uid?'':m.uid
   if(videos[m.uid])wanted=m.uid
 }
 function watch(el,s){
   el.srcObject=s
   return ()=>{el.srcObject=null}
 }
</script>

<div class="stagecall">
 <div class="summary">
   <AudioLines size={16}/><b>{!inside?'Call in progress':joined?'Voice connected':'Connecting…'}</b>
   {#if inside&&joined}<time>{time}</time>{/if}
   <span>{members.length} in call</span>
 </div>
 {#if inside&&share}
   <div class="shareview">
     {#key videos[share]}<video {@attach el=>watch(el,videos[share])} aria-label="Shared screen" autoplay muted playsinline></video>{/key}
     <button title="Full screen" onclick={e=>e.currentTarget.previousElementSibling.requestFullscreen().catch(()=>fullError=true)}><Maximize2 size={16}/>{people[share]?.name} · Screen</button>
     {#if fullError}<small>Full screen unavailable</small>{/if}
   </div>
 {/if}
 <div class={["tiles",{strip:inside&&share,many:members.length>4,solo:members.length===1,pinned:focus&&!(inside&&share)}]}>
   {#each tiles as m (m.uid)}
     <button class={["tile",{voice:m.voice,chosen:m.chosen}]} data-speaking={m.voice} aria-pressed={m.chosen}
       title={inside&&videos[m.uid]?'Show this screen':(pin===m.uid?'Unpin ':'Pin ')+m.name} onclick={()=>pick(m)}>
       <span class="face"><Avatar person={people[m.uid]} size={inside&&share?32:66}/></span>
       <span class="who"><b>{m.name}{m.self?' (you)':''}</b>
         <small>
           {#if m.self&&deafened}<HeadphoneOff size={14}/>Deafened
           {:else if m.waiting}Connecting…
           {:else if m.off}<MicOff size={14}/>Muted
           {:else if m.voice}<AudioLines size={14}/>Speaking
           {:else}<Mic size={14}/>{inside?'Listening':'In call'}{/if}
         </small>
       </span>
       {#if m.sharing}<span class="casting" title="Sharing a screen"><ScreenShare size={15}/></span>{/if}
       {#if !(inside&&share)}<span class="pin">{#if m.chosen}<PinOff size={15}/>{:else}<Pin size={15}/>{/if}</span>{/if}
     </button>
   {:else}
     <div class="waiting">Connecting to voice…</div>
   {/each}
 </div>
 {#if inside&&joined&&focus&&focus.uid!==uid}
   {@render volume(focus.uid,levels[focus.uid]??1)}
 {/if}
 {#if inside}
 <div class="bar">
   <button class={{off:muted}} title={muted?'Unmute':'Mute'} disabled={!joined||deafened} onclick={()=>live?.mute()}>{#if muted}<MicOff size={19}/>{:else}<Mic size={19}/>{/if}</button>
   <button class={{off:deafened}} title={deafened?'Undeafen':'Deafen'} disabled={!joined} onclick={()=>live?.deafen()}>{#if deafened}<HeadphoneOff size={19}/>{:else}<Headphones size={19}/>{/if}</button>
   <button class={{sharing:videos[uid]}} title={videos[uid]?'Stop sharing':'Share screen'} disabled={!joined} onclick={()=>live?.share()}>{#if videos[uid]}<ScreenShareOff size={19}/>{:else}<ScreenShare size={19}/>{/if}</button>
   {#if blocked}<button class="enable" onclick={resume}>Enable audio</button>{/if}
   <button title="Leave call" class="hang" onclick={()=>leave()}><PhoneOff size={19}/></button>
 </div>
 {:else}
 <div class="bar look"><span>Join to talk and see who is speaking.</span><button class="primary" title="Join with microphone" onclick={join}><Phone size={17}/>Join now</button></div>
 {/if}
</div>
{#snippet volume(id,value)}
 <label class="volume"><Volume2 size={16}/><span>{people[id]?.name}</span>
  <input type="range" min="0" max="100" aria-label={'Volume for '+people[id]?.name} value={Math.round(value*100)} style:--fill={value*100+'%'} oninput={e=>setLevel(id,e.currentTarget.value/100)}/><output>{Math.round(value*100)}%</output></label>
{/snippet}

<style>
 .stagecall{flex:1;min-height:0;display:flex;flex-direction:column;gap:12px;padding:14px 0 18px;container-type:inline-size}
 .summary,.bar,.who small,.face,.tile{display:flex;align-items:center;justify-content:center}
 .summary{font-size:12px;gap:8px;color:var(--tone);justify-content:flex-start}
 .summary span,time,.waiting{color:var(--mute)}
 time{font-variant-numeric:tabular-nums}.summary span{margin-left:auto}
 .tiles{flex:1;min-height:0;display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:10px;grid-auto-rows:minmax(0,1fr)}
 .tiles.many{grid-template-columns:repeat(3,minmax(0,1fr))}
 .tiles.solo{grid-template-columns:1fr}
 .tiles.pinned:not(.solo){grid-template-columns:minmax(0,2fr) minmax(108px,1fr);grid-template-rows:repeat(5,minmax(0,1fr))}
 .pinned .chosen{grid-row:1/6;grid-column:1}
 .tile{position:relative;min-height:0;padding:8px;border-radius:14px;min-width:0;overflow:hidden;flex-direction:column;gap:16px;container-type:size;background:color-mix(in srgb,var(--layer) 85%,var(--high));transition:box-shadow .16s,background .16s}
 .tile.voice{box-shadow:inset 0 0 0 2px var(--live);background:color-mix(in srgb,var(--tone) 8%,var(--layer))}
 .who{min-width:0;max-width:96%}.who b,.who small{display:block;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
 .who b{font-size:15px}.who small{display:flex;gap:5px;font-size:12px;color:var(--mute);margin-top:5px}
 .voice .who small{color:color-mix(in srgb,var(--live),var(--ink) 30%)}
 .face{border-radius:50%;transition:box-shadow .16s}
 .voice .face{box-shadow:0 0 0 4px var(--layer),0 0 0 6px var(--live)}
 .pin,.casting{position:absolute;top:14px;right:14px;color:var(--mute)}
 .pin{opacity:0}.chosen .pin,.tile:hover .pin,.tile:focus-visible .pin{opacity:1}.casting{left:14px;right:auto;color:var(--tone)}
 .bar{gap:10px;flex-shrink:0;padding-top:4px}
 .bar button{width:44px;height:44px;border-radius:50%;padding:0}
 .bar .hang{background:#a34544;color:white;width:66px;border-radius:24px}
 .bar .hang:hover{background:#b24f4a}
 .bar .off{color:var(--danger);background:color-mix(in srgb,var(--danger) 14%,var(--layer))}
 .bar .sharing{color:var(--on);background:var(--accent)}
 .bar .enable{width:auto;border-radius:12px;padding:0 10px}
 .bar.look{flex-wrap:wrap;gap:14px;color:var(--mute);font-size:13px}
 .bar .primary{width:auto;border-radius:22px;padding:0 20px}
 .volume{display:flex;align-items:center;gap:12px;flex:none;align-self:center;width:min(380px,100%);color:var(--mute);font-size:13px}
 .volume span{max-width:120px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.volume input{flex:1;min-width:0}.volume output{width:38px;text-align:right;font-variant-numeric:tabular-nums}
 .shareview{flex:1;min-height:0;position:relative;background:#0b0c0f;border-radius:12px;overflow:hidden}
 .shareview video{width:100%;height:100%;display:block;object-fit:contain}
 .shareview button{position:absolute;bottom:10px;right:10px;background:#1a1b22bc;color:white;backdrop-filter:blur(16px);font-size:12px}
 .tiles.strip{display:flex;overflow-x:auto;flex:none;height:74px;scrollbar-width:thin}
 .strip .tile,.pinned .tile:not(.chosen){flex-direction:row;gap:10px;padding:8px}
 .strip .tile{flex:1 0 138px;container-type:normal}
 .strip .who b{font-size:13px}.strip .casting{top:9px;left:10px}
 .strip .chosen{background:var(--high)}
 .pinned .tile:not(.chosen) .face{display:none}
 .pinned .tile:not(.chosen) .who small{margin-top:0}
 @container (max-height:145px){.face :global(.portrait){width:38px!important;height:38px!important}.face :global(svg){width:22px;height:22px}.who b{font-size:13px}.who small{margin-top:2px}}
 @container (max-height:98px){.face{display:none}.pin{display:none}.who b{font-size:12px}}
 @media(max-height:670px){.stagecall{gap:6px;padding:8px 0}.tiles.strip{height:56px}.bar button{height:36px;width:36px}.tile{gap:8px}}
</style>
