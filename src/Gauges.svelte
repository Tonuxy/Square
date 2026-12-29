<script>
 import {onMount} from 'svelte'
 import {api} from './api'
 let total=$state([]),failed=$state(false)
 const gb=n=>(n/1024).toFixed(1)
 const rows=$derived(total.length?[
 ['CPU',total[5],'Load'],
 ['Memory',100*total[0]/total[1],gb(total[0])+' of '+gb(total[1])+' GB'],
 ['GPU',total[4],total[4]<0?'Unavailable':'Load'],
 ['VRAM',total[2]<0||!total[3]?-1:100*total[2]/total[3],total[2]<0||!total[3]?'Unavailable':gb(total[2])+' of '+gb(total[3])+' GB']]:[])
 onMount(()=>{
 let done=false,first=true,t
 async function sample(){
 try{if(!document.hidden){total=(await api('hub.metrics')).total;failed=false}}catch{failed=true}
 finally{if(!done)t=setTimeout(sample,first?700:3000);first=false}
 }
 sample();return ()=>{done=true;clearTimeout(t)}
 })
</script>
{#if rows.length}<div class="gauges">
{#each rows as [name,v,sub]}
<div><svg viewBox="0 0 64 64" role="img" aria-label={name+' '+(v>=0?Math.round(v)+'%':'unavailable')}>
<circle cx="32" cy="32" r="27"/><circle class={['fill',{hot:v>=90}]} cx="32" cy="32" r="27" pathLength="100" stroke-dasharray={Math.max(0,Math.min(100,v))+' 100'} style:opacity={v>0?1:0}/>
<text x="32" y="37">{v>=0?Math.round(v)+'%':'—'}</text></svg><b>{name}</b><small>{sub}</small></div>
{/each}</div>
{:else}<p>{failed?'Windows counters are unavailable.':'Reading Windows counters…'}</p>{/if}
<style>
.gauges{display:grid;grid-template-columns:1fr 1fr;gap:12px 8px;text-align:center}
svg{width:64px;margin:0 auto 6px}
circle{fill:none;stroke:var(--high);stroke-width:5}
.fill{stroke:var(--tone);stroke-linecap:round;transform:rotate(-90deg);transform-origin:center;transition:stroke-dasharray .5s ease}
.hot{stroke:var(--danger)}
text{fill:var(--ink);font-size:14px;font-weight:650;text-anchor:middle;font-variant-numeric:tabular-nums}
b{display:block;font-size:13px;font-weight:600}
small{justify-content:center;font-size:11.5px;margin-top:1px}
</style>
