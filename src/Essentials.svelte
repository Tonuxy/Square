<script>
 import ColorPicker from './ColorPicker.svelte'
 import Paint from './Paint.svelte'
 import {onMount} from 'svelte'
 import Notebook from './Notebook.svelte'
 import QRCode from 'qrcode'
 import Icon from './Icon.svelte'
 import Calendar from './Calendar.svelte'
 import {api} from './api'
 const tools={Tasks:'todo',Notes:'notes',Paint:'paint',Calendar:'calendar','QR code':'qr',Color:'palette',Timer:'timer',Stopwatch:'clock',Calculator:'calculator'}
 let tool=$state('Tasks'),state=$state({tasks:[],notes:'',events:{},finish:0,remaining:0,started:0,elapsed:0}),text=$state(''),date=$state(new Date().toLocaleDateString('sv-SE')),error=$state(''),now=$state(Date.now()),ready=$state(false)
 let pen=$state('#516e61'),qr=$state(''),image=$state(''),duration=$state(300),direction=$state(1),calc=$state(''),saveTimer
 let elapsed=$derived(state.elapsed+(state.started?Math.max(0,now-state.started):0))
 let left=$derived(state.finish?Math.max(0,state.finish-now):state.remaining)
 function save(){if(ready)api('hub.save',{key:'essentials',data:$state.snapshot(state)}).catch(e=>error=String(e))}
 function later(){clearTimeout(saveTimer);saveTimer=setTimeout(save,300)}
 onMount(()=>{
 api('hub.load',{key:'essentials'}).then(d=>{if(d){state=d;duration=d.duration??300}ready=true})
 const t=setInterval(()=>{now=Date.now();if(state.finish&&now>=state.finish){state.finish=state.remaining=0;error='Timer finished';save()}},100)
 return ()=>{clearInterval(t);clearTimeout(saveTimer);save()}
 })
 function task(){if(text.trim()){state.tasks.push({text:text.trim(),done:false});text='';save()}}
 function select(t){tool=t;error=''}
 async function generate(){try{image=await QRCode.toDataURL(qr,{width:420,margin:4});error=''}catch{error='Enter shorter text.'}}
 const rgb=$derived([1,3,5].map(i=>parseInt(pen.slice(i,i+2),16)))
 function hsl(c){const [r,g,b]=c.map(n=>n/255),max=Math.max(r,g,b),min=Math.min(r,g,b),l=(min+max)/2,d=max-min
 const h=!d?0:max===r?(g-b)/d:max===g?(b-r)/d+2:(r-g)/d+4
 return 'hsl('+Math.round((h*60+360)%360)+', '+Math.round(d?100*d/(1-Math.abs(2*l-1)):0)+'%, '+Math.round(l*100)+'%)'}
 function time(ms){let n=Math.floor(ms/1000);return [Math.floor(n/3600),Math.floor(n/60)%60,n%60].map(i=>String(i).padStart(2,'0')).join(':')}
 const units=['hours','minutes','seconds']
 let display=$derived(time(state.finish||left?Math.ceil(left/1000)*1000:duration*1000).split(':'))
 function adjust(i,delta){
 direction=delta
 duration=Math.max(0,Math.min(86400,duration+delta*[3600,60,1][i]))
 state.duration=duration;later();error=''
 }
 function timer(reset=false){now=Date.now();error=''
 if(reset)state.finish=state.remaining=0
 else if(state.finish){state.remaining=Math.max(0,state.finish-now);state.finish=0}
 else if(state.remaining||duration>0){state.finish=now+(state.remaining||duration*1000)}
 api('hub.timer',{at:state.finish});save()}
 function watch(){now=Date.now();if(state.started){state.elapsed+=now-state.started;state.started=0}else state.started=now;save()}
 function evaluate(){
 try{
 let s=calc.replaceAll(' ',''),i=0
 function atom(){if(s[i]==='-'){i++;return -atom()}if(s[i]==='('){i++;const v=expr();if(s[i++]!==')')throw Error();return v}
 const m=s.slice(i).match(/^(?:\d+\.?\d*|\.\d+)(?:e[+-]?\d+)?/i);if(!m)throw Error();i+=m[0].length;return Number(m[0])}
 function term(){let a=atom();while(s[i]==='*'||s[i]==='/'){const op=s[i++],b=atom();a=op==='*'?a*b:a/b}return a}
 function expr(){let a=term();while(s[i]==='+'||s[i]==='-'){const op=s[i++],b=term();a=op==='+'?a+b:a-b}return a}
 let v=expr();if(i!==s.length||!Number.isFinite(v))throw Error();calc=String(+v.toPrecision(14));error=''
 }catch{error='Check the expression.'}
 }
</script>
<div class="ess">
<nav>{#each Object.entries(tools) as [name,icon]}<button class={['side',{chosen:tool===name}]} onclick={()=>select(name)}><Icon name={icon}/>{name}</button>{/each}</nav>
<div class="work">
<h2>{tool}</h2>
{#if ready}
{#if tool==='Tasks'}
<form onsubmit={e=>{e.preventDefault();task()}}><input placeholder="Add a task" bind:value={text} maxlength="500"/><button class="primary">Add</button></form>
{#each state.tasks as t,i}
<div class="task"><input type="checkbox" aria-label="Completed" bind:checked={t.done} onchange={later}/><span class={{done:t.done}}>{t.text}</span><button class="tool" title="Remove task" onclick={()=>{state.tasks.splice(i,1);save()}}><Icon name="trash" size={16}/></button></div>
{/each}
{:else if tool==='Notes'}<Notebook bind:value={state.notes} change={later}/>
{:else if tool==='Calendar'}<Calendar bind:selected={date} events={state.events}/><h3>{date}</h3><textarea placeholder="Plans for this day" value={state.events[date]||''} oninput={e=>{state.events[date]=e.target.value;later()}}></textarea>
{:else if tool==='Paint'}
<Paint bind:pen/>
{:else if tool==='QR code'}
<form onsubmit={e=>{e.preventDefault();generate()}}><input placeholder="Enter text or a link" bind:value={qr} required/><button class="primary">Generate</button></form>
{#if image}<img alt="Generated QR code" src={image}/><button onclick={()=>api('hub.export',{data:image})}>Save PNG</button>{/if}
{:else if tool==='Color'}
<ColorPicker inline bind:value={pen}/>
{#each [pen.toUpperCase(),'rgb('+rgb.join(', ')+')',hsl(rgb)] as c}<input class="value" value={c} readonly onclick={e=>e.target.select()}/>{/each}
{:else if tool==='Timer'}
<div class="countdown">
<div class={['reels',{reverse:direction<0||!!state.finish}]}>
{#each units as unit,i}
<div class="reel">
<button title={'Add '+unit} disabled={!!left||duration===86400} onclick={()=>adjust(i,1)}><Icon name="plus"/></button>
<div class="number">{#key display[i]}<strong>{display[i]}</strong>{/key}</div>
<small>{unit}</small>
<button title={'Subtract '+unit} disabled={!!left||duration===0} onclick={()=>adjust(i,-1)}><Icon name="minus"/></button>
</div>
{/each}
</div>
<div class="controls"><button class="primary" disabled={!duration&&!left} onclick={()=>timer()}><Icon name={state.finish?'pause':'play'} size={16}/>{state.finish?'Pause':left?'Resume':'Start'}</button><button onclick={()=>timer(true)}><Icon name="reset" size={16}/>Reset</button></div>
</div>
{:else if tool==='Stopwatch'}
<div class="digits">{time(elapsed)}.{Math.floor(elapsed/100)%10}</div><div class="line"><button class="primary" onclick={watch}>{state.started?'Pause':'Start'}</button><button onclick={()=>{state.started=state.elapsed=0;save()}}>Reset</button></div>
{:else}
<form onsubmit={e=>{e.preventDefault();evaluate()}}><input aria-label="Expression" bind:value={calc} maxlength="150" placeholder="0"/></form>
<div class="pad">{#each ['C','(',')','/','7','8','9','*','4','5','6','-','1','2','3','+','0','.','⌫','='] as k}
<button class={{primary:k==='='}} onclick={()=>{error='';if(k==='=')evaluate();else calc=k==='C'?'':k==='⌫'?calc.slice(0,-1):calc+k}}>{k}</button>
{/each}</div>
{/if}
{/if}
{#if error}<p>{error}</p>{/if}
</div></div>
<style>
.ess{display:grid;grid-template-columns:var(--subnav) minmax(0,1fr);gap:24px;align-items:start}
.work{background:var(--bar);padding:24px;border-radius:var(--radius);min-width:0}
h2{margin:0 0 18px}.line,form,.task{display:flex;align-items:center;gap:10px;margin-bottom:12px;flex-wrap:wrap}
input,textarea{background:var(--layer);border-radius:var(--radius);padding:12px;flex:1;accent-color:var(--tone)}
textarea{width:100%;height:280px;color:var(--ink);font:inherit;resize:vertical;box-sizing:border-box;border:none;user-select:text}
.task span{flex:1;overflow-wrap:anywhere}.done{text-decoration:line-through;color:var(--mute)}
input[type=checkbox]{flex:none;cursor:pointer;padding:0}
input[type=checkbox]{width:17px;height:17px}
.value{width:100%;margin-bottom:10px}
img{max-width:100%;width:280px;margin:20px auto}
.digits{font-size:clamp(34px,5vw,68px);font-variant-numeric:tabular-nums;margin:32px 0}
.pad{display:grid;grid-template-columns:repeat(4,1fr);gap:8px}.pad button{font-size:18px;height:54px}
.countdown{text-align:center;padding:16px 0 24px}
.reels,.controls{display:flex;gap:14px;justify-content:center}
.reels{margin:0 auto 30px;max-width:480px}
.reel{flex:1;background:var(--layer);border-radius:18px;padding:12px 0;min-width:0}
.reel button{width:calc(100% - 24px);margin:auto;height:42px;background:transparent;color:var(--mute)}
.reel button:active{transform:scale(.88)}
.reel button{transition:background .16s,transform .15s}
.reel button:enabled:hover{background:var(--high);color:var(--tone)}
.number{color:var(--ink);background:transparent;padding:0;overflow:hidden;margin-top:12px;perspective:220px}
.number strong{font:650 clamp(32px,5vw,68px)/1.14 'DM Sans Variable';font-variant-numeric:tabular-nums;display:block;animation:roll .24s cubic-bezier(.15,.7,.25,1)}
.reel small{display:block;margin:4px 0 12px;text-transform:uppercase;letter-spacing:1.6px;font-size:10px;color:var(--mute)}
.reverse{--offset:-60%}
.controls button{height:44px;min-width:114px}
@keyframes roll{from{transform:translateY(var(--offset,60%)) rotateX(-32deg);opacity:0}to{transform:none;opacity:1}}
@media(prefers-reduced-motion:reduce){.number strong{animation:none}}
@media(max-width:940px){.ess{gap:16px}.work{padding:16px}.reels{gap:6px}}
</style>
