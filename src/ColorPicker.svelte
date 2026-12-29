<script>
 let {value=$bindable('#94ae9f'),apply,inline=false}=$props()
 let open=$state(false),draft=$state(''),text=$state(''),active=$state(false)
 const palette=['#273033','#62696d','#aba69d','#e9e5db','#ffffff','#496455','#879f8c','#8298ad','#a3909e','#bc8474','#bc9c66','#74635c']
 const hex=v=>v.toString(16).padStart(2,'0')
 let current=$derived(inline?value:draft||value)
 let channels=$derived([1,3,5].map(i=>parseInt(current.slice(i,i+2),16)))
 function pick(color){if(inline)value=color;else draft=color;text=color}
 function channel(i,n){const c=[...channels];c[i]=+n;pick('#'+c.map(hex).join(''))}
 function commit(){if(apply)apply(current);else value=current;open=false}
</script>
{#if !inline}
<button class="chip" title="Custom color" aria-expanded={open} onclick={()=>{draft=text=value;open=!open}}><i style:background={value}></i>{value.toUpperCase()}</button>
{/if}
{#if inline||open}
<div class="picker">
<div class="preview" style:background={current}></div>
<div class="mix">
{#each ['Red','Green','Blue'] as label,i}
<label><span>{label}</span><input aria-label={label} type="range" style:--fill={channels[i]*100/255+"%"} min="0" max="255" value={channels[i]} oninput={e=>channel(i,e.currentTarget.value)}/><output>{channels[i]}</output></label>
{/each}
</div>
<div class="samples">
{#each palette as color}<button title={color} style:background={color} onclick={()=>pick(color)}></button>{/each}
</div>
<div class="actions">
<input aria-label="Hex color" class="hex" maxlength="7" value={active?text:current} onfocus={()=>{text=current;active=true}} oninput={e=>{text=e.currentTarget.value;if(/^#?[0-9a-f]{6}$/i.test(text))pick('#'+text.replace('#',''))}} onblur={()=>active=false}/>
{#if !inline}<button onclick={()=>open=false}>Cancel</button><button class="primary" onclick={commit}>Apply</button>{/if}
</div>
</div>
{/if}
<style>
.chip{display:inline-flex;font-variant-numeric:tabular-nums;gap:8px;align-items:center;padding:0 10px}
.chip i{height:18px;width:18px;border-radius:6px}
.picker{width:100%;margin:12px 0;padding:16px;background:var(--bar);border-radius:14px;display:grid;grid-template-columns:minmax(60px,1fr) 3fr;gap:16px}
.preview{border-radius:10px}
.mix{display:grid;gap:10px}
label{display:grid;grid-template-columns:42px minmax(32px,1fr) 30px;align-items:center;font-size:12px;gap:8px}
output{text-align:right;font-variant-numeric:tabular-nums}
input{width:100%}
.hex{font:inherit;background:var(--layer);border-radius:8px;padding:10px;max-width:136px;user-select:text;margin-right:auto}
.samples,.actions{grid-column:1/-1;display:flex;gap:8px;flex-wrap:wrap}
.samples button{flex:1;min-width:16px;min-height:26px;padding:0;border-radius:7px}
.samples button:hover{transform:translateY(-2px)}
</style>

