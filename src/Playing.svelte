<script>
 import {onMount} from 'svelte'
 import {api} from './api'
 import Icon from './Icon.svelte'
 let {compact=false}=$props()
 let game=$state(null),hero=$state(''),cover=$state(''),now=$state(Date.now()),ready=$state(false)
 const minutes=$derived(game?Math.max(0,Math.floor((now-game.started)/60000)):0)
 const length=$derived(minutes<1?'Just started':'Playing for '+(minutes>=60?Math.floor(minutes/60)+' h ':'')+minutes%60+' min')
 onMount(()=>{
 let done=false,t
 async function check(){
 clearTimeout(t)
 try{if(!document.hidden){
 const found=await api('hub.playing')
 if(done)return
 now=Date.now()
 if(found?.id!==game?.id){
 hero=cover=''
 if(found){
 const id=found.id
 api('hub.hero',{id}).then(v=>{if(game?.id===id)hero=v||''}).catch(()=>{})
 api('art',{id}).then(v=>{if(game?.id===id)cover=v||''}).catch(()=>{})
 }
 }
 game=found
 }}catch{}finally{ready=true;if(!done)t=setTimeout(check,5000)}
 }
 check()
 const wake=()=>{if(!document.hidden)check()}
 document.addEventListener('visibilitychange',wake);window.addEventListener('focus',wake)
 return ()=>{done=true;clearTimeout(t);document.removeEventListener('visibilitychange',wake);window.removeEventListener('focus',wake)}
 })
</script>
{#if game}
<div class={['playing',{compact}]} role="group" aria-label="Currently playing">
{#if hero}<img src={hero} alt="" draggable="false"/>{:else if cover}<img class="soft" src={cover} alt="" draggable="false"/>{/if}
<div class="info"><strong>{game.name}</strong><span>{length}</span></div>
</div>
{:else if compact&&ready}
<div class="none"><Icon name="games" size={26}/><span>No game running</span></div>
{/if}
<style>
.playing{position:relative;overflow:hidden;border-radius:var(--radius);height:clamp(220px,36vh,340px);margin-bottom:24px;background:#17181e;display:flex;align-items:flex-end}
img{position:absolute;inset:0;width:100%;height:100%;object-fit:cover;object-position:center 30%;animation:appear 240ms ease-out}
.soft{inset:-24px;width:calc(100% + 48px);height:calc(100% + 48px);filter:blur(18px)}
.playing:after{content:'';position:absolute;inset:0;background:linear-gradient(rgba(5,6,9,.12) 20%,rgba(5,6,9,.86))}
.info{position:relative;z-index:1;padding:24px;min-width:0;width:100%}
strong{display:block;color:#fff;font-size:32px;line-height:1.2;letter-spacing:-1px;font-weight:710;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.info span{display:block;margin-top:4px;color:var(--live);font-size:16px;font-weight:650;font-variant-numeric:tabular-nums}
.compact{height:100%;min-height:104px;margin:0}
.compact .info{padding:16px}.compact strong{font-size:18px;letter-spacing:-.4px}.compact .info span{font-size:13px}
.none{display:grid;place-items:center;align-content:center;gap:8px;height:100%;min-height:104px;color:var(--mute);font-size:13px}
</style>
