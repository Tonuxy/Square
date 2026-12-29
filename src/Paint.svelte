<script>
 import {onMount} from 'svelte'
 import {api} from './api'
 import Icon from './Icon.svelte'
 import ColorPicker from './ColorPicker.svelte'
 let {pen=$bindable()}=$props()
 let canvas=$state(),tool=$state('Brush'),size=$state(8),opacity=$state(100),filled=$state(false),busy=$state(true),error=$state('')
 let undo=$state.raw([]),redo=$state.raw([]),image='',base,start,last,drag=false,queue=Promise.resolve()
 const tools={Brush:'paint',Marker:'marker',Eraser:'eraser',Line:'line',Rectangle:'rectangle',Ellipse:'circle',Sample:'pipette'}
 const shape=$derived(['Line','Rectangle','Ellipse'].includes(tool))
 const ctx=()=>canvas.getContext('2d')
 function white(){let c=ctx();c.fillStyle='#ffffff';c.fillRect(0,0,canvas.width,canvas.height)}
 async function restore(src){
 busy=true
 try{
 let img=new Image()
 if(src){img.src=src;await img.decode()}
 if(!canvas)return
 white();if(src)ctx().drawImage(img,0,0)
 image=canvas.toDataURL()
 }catch{error='Could not load drawing.'}finally{busy=false}
 }
 onMount(()=>{api('hub.load',{key:'paint'}).then(restore).catch(e=>error=String(e))})
 function save(){
 const data=image
 queue=queue.then(()=>api('hub.save',{key:'paint',data})).catch(e=>error=String(e))
 }
 function commit(){
 const next=canvas.toDataURL()
 if(next===image)return
 undo=[...undo.slice(-11),image];redo=[];image=next;save()
 }
 async function step(back){
 if(busy||drag)return
 const stack=back?undo:redo
 if(!stack.length)return
 const target=stack.at(-1)
 if(back){redo=[...redo,image];undo=undo.slice(0,-1)}
 else{undo=[...undo,image];redo=redo.slice(0,-1)}
 await restore(target);save()
 }
 function point(e){
 const r=canvas.getBoundingClientRect()
 return [(e.clientX-r.left)*canvas.width/r.width,(e.clientY-r.top)*canvas.height/r.height]
 }
 function begin(e){
 if(busy||drag||e.button!==0)return
 start=last=point(e)
 if(tool==='Sample'){
 pen='#'+Array.from(ctx().getImageData(...start,1,1).data.slice(0,3)).map(x=>x.toString(16).padStart(2,'0')).join('');tool='Brush';return
 }
 canvas.setPointerCapture(e.pointerId)
 drag=true
 if(shape||tool==='Marker'||opacity<100)base=ctx().getImageData(0,0,canvas.width,canvas.height)
 ctx().beginPath();ctx().moveTo(...start);draw(e)
 }
 function draw(e){
 if(!drag)return
 const c=ctx(),[x,y]=point(e),[a,b]=start
 if(base)c.putImageData(base,0,0)
 c.save()
 c.lineCap=c.lineJoin='round'
 c.lineWidth=tool==='Marker'?size*2:size
 c.strokeStyle=c.fillStyle=tool==='Eraser'?'white':pen
 c.globalAlpha=tool==='Eraser'?1:opacity/100*(tool==='Marker'?.32:1)
 if(shape){
 c.beginPath()
 if(tool==='Rectangle')c.rect(a,b,x-a,y-b)
 else if(tool==='Ellipse')c.ellipse((a+x)/2,(b+y)/2,Math.abs(a-x)/2,Math.abs(b-y)/2,0,0,Math.PI*2)
 else{c.moveTo(a,b);c.lineTo(x,y)}
 if(filled&&tool!=='Line')c.fill();else c.stroke()
 }else{
 if(!base){c.beginPath();c.moveTo(...last)}
 c.lineTo(x+.001,y);c.stroke();last=[x,y]
 }
 c.restore()
 }
 function end(){if(!drag)return;drag=false;base=null;commit()}
 function keys(e){
 if(!e.ctrlKey||e.target.tagName==='INPUT')return
 if(['z','y'].includes(e.key.toLowerCase())){e.preventDefault();step(e.key.toLowerCase()==='z'&&!e.shiftKey)}
 }
</script>
<svelte:window onkeydown={keys}/>
<div class="paint">
<div class="tools">
{#each Object.entries(tools) as [name,icon]}<button class="tool" title={name} aria-pressed={tool===name} onclick={()=>tool=name}><Icon name={icon} size={18}/></button>{/each}
<span></span>
<button class="tool" title="Undo" disabled={!undo.length||busy} onclick={()=>step(true)}><Icon name="undo"/></button>
<button class="tool" title="Redo" disabled={!redo.length||busy} onclick={()=>step(false)}><Icon name="redo"/></button>
<button class="tool" title="Clear drawing" disabled={busy} onclick={()=>{white();commit()}}><Icon name="trash" size={17}/></button>
<button class="primary" disabled={busy} onclick={()=>api('hub.export',{data:image}).catch(e=>error=String(e))}><Icon name="download" size={16}/>Save PNG</button>
</div>
<div class="options">
<ColorPicker bind:value={pen}/>
<label>Size <input aria-label="Brush size" type="range" min="1" max="80" bind:value={size} style:--fill={size*1.25+'%'}/><output>{size}px</output></label>
<label>Opacity <input aria-label="Opacity" type="range" min="1" max="100" bind:value={opacity} style:--fill={opacity+'%'}/><output>{opacity}%</output></label>
{#if shape&&tool!=='Line'}<button aria-pressed={filled} onclick={()=>filled=!filled}>Fill</button>{/if}
</div>
<canvas aria-label="Drawing" width="1100" height="650" bind:this={canvas} onpointerdown={begin} onpointermove={draw} onpointerup={end} onpointercancel={end} onlostpointercapture={end}></canvas>
<footer><small>{tool} · 1100 × 650</small></footer>
{#if error}<p>{error}</p>{/if}
</div>
<style>
.tools,.options,footer,label{display:flex;align-items:center;gap:8px;flex-wrap:wrap}
.tools{background:var(--layer);padding:7px;border-radius:12px;gap:4px}
.tools span,footer small{margin-right:auto}
button[aria-pressed=true]{color:var(--tone);background:var(--high)}
.options{gap:16px;margin:18px 0}
label{flex:1;min-width:154px;font-size:13px;color:var(--mute)}
input{width:0;flex:1}output{min-width:36px;font-variant-numeric:tabular-nums}
canvas{display:block;width:min(100%,max(400px,calc((100vh - 400px) * 1.6923)));margin:auto;border-radius:8px;background:white;touch-action:none;cursor:crosshair}
footer{margin-top:16px}
</style>
