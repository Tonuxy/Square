<script>
 import Icon from './Icon.svelte'
 let {selected=$bindable(''),events={},today=new Date()}=$props()
 const start=new Date()
 let date=$state(new Date(start.getFullYear(),start.getMonth(),1))
 let year=$derived(date.getFullYear()),month=$derived(date.getMonth())
 const away=$derived(year!==today.getFullYear()||month!==today.getMonth())
 const week=Array.from({length:7},(_,i)=>new Date(2024,0,i+1).toLocaleDateString(undefined,{weekday:'narrow'}))
 const key=d=>[year,String(month+1).padStart(2,'0'),String(d).padStart(2,'0')].join('-')
</script>
<div class="month"><b>{date.toLocaleDateString(undefined,{month:'long',year:'numeric'})}</b>{#if away}<button class="back" onclick={()=>date=new Date(today.getFullYear(),today.getMonth(),1)}>Today</button>{/if}<button title="Previous month" onclick={()=>date=new Date(year,month-1,1)}><Icon name="back" size={17}/></button><button title="Next month" onclick={()=>date=new Date(year,month+1,1)}><Icon name="forward" size={17}/></button></div>
<div class="days">
{#each week as d}<span>{d}</span>{/each}
{#each Array((date.getDay()+6)%7) as _}<span></span>{/each}
{#each Array(new Date(year,month+1,0).getDate()) as _,i}
<button class={{chosen:selected===key(i+1),today:today.toDateString()===new Date(year,month,i+1).toDateString(),event:!!events[key(i+1)]?.trim()}} title={events[key(i+1)]?.trim()||undefined} onclick={()=>selected=key(i+1)}>{i+1}</button>
{/each}
</div>
<style>
.month{display:flex;align-items:center;gap:4px;margin-bottom:8px;min-height:30px}
.month b{margin-right:auto;padding-left:8px;font-weight:650}
.month b::first-letter{text-transform:uppercase}
.month button{width:30px;min-height:30px;color:var(--mute)}
.month .back{width:auto;padding:0 10px;font-size:12px;color:var(--tone)}
.days{display:grid;grid-template-columns:repeat(7,1fr);align-items:center;justify-items:center;text-align:center;gap:2px}
button{background:transparent;padding:0;min-height:30px;font-size:13px}
.days button{width:100%;max-width:38px;position:relative;font-weight:500;font-variant-numeric:tabular-nums;border-radius:8px}
.days span{color:var(--dim);font-size:11px;line-height:22px}
.days .chosen{background:var(--high)}
.days .today{background:var(--accent);color:var(--on);font-weight:700}
.event:after{content:'';position:absolute;bottom:3px;left:calc(50% - 2px);width:4px;height:4px;border-radius:50%;background:var(--tone)}
.today.event:after{background:var(--on)}
</style>
