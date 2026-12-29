<script>
 import MarkdownIt from 'markdown-it'
 import Icon from './Icon.svelte'
 let {value=$bindable(''),change}=$props()
 let input=$state(),preview=$state(false)
 const parser=new MarkdownIt({html:false,breaks:true,linkify:false}).disable(['link','image','autolink'])
 const formats=[
 ['bold','Bold (Ctrl+B)','**','**'],['italic','Italic (Ctrl+I)','*','*'],['strike','Strikethrough','~~','~~'],['code','Inline code','`','`'],
 ['heading','Heading','## '],['list','Bullet list','- '],['ordered','Numbered list','1. '],['quote','Quote','> ']]
 function format([,label,start,end]){
 const a=input.selectionStart,b=input.selectionEnd
 let from=a,to=b,content=value.slice(a,b),insert='',offset=0
 if(end){
 if(a>=start.length&&value.slice(a-start.length,a)===start&&value.slice(b,b+end.length)===end){
 from-=start.length;to+=end.length;insert=content
 }else{insert=start+content+end;offset=start.length}
 }else{
 from=value.lastIndexOf('\n',a-1)+1
 const lines=value.slice(from,b).split('\n'),strip=lines.every(l=>l.startsWith(start))
 insert=lines.map((l,i)=>strip?l.slice(start.length):(start==='1. '?i+1+'. ':start)+l).join('\n')
 offset=insert.length;content=''
 }
 input.focus();input.setRangeText(insert,from,to,'end')
 input.setSelectionRange(from+offset,from+offset+content.length)
 value=input.value;change()
 }
 function key(e){
 if(!e.ctrlKey)return
 let i=['b','i'].indexOf(e.key.toLowerCase())
 if(i>=0){e.stopPropagation();e.preventDefault();format(formats[i])}
 }
</script>
<div class="notebook">
<div class="bar">
{#each formats as f}
<button class="tool" title={f[1]} disabled={preview} onclick={()=>format(f)}><Icon name={f[0]} size={17}/></button>
{/each}
<button class="preview" onclick={()=>preview=!preview}><Icon name={preview?'edit':'eye'} size={16}/>{preview?'Write':'Preview'}</button>
</div>
{#if preview}
<div class="prose">{@html parser.render(value)}</div>
{:else}
<textarea bind:this={input} bind:value oninput={change} onkeydown={key} placeholder="Write a note in Markdown…" aria-label="Note"></textarea>
{/if}
<footer>Markdown <span>{value.trim()?value.trim().split(/\s+/).length:0} words</span></footer>
</div>
<style>
.notebook{background:var(--layer);border-radius:14px;overflow:hidden}
.bar,footer{display:flex;align-items:center;gap:3px;flex-wrap:wrap;padding:10px 12px;background:var(--bar)}
.preview,footer span{margin-left:auto}
textarea,.prose{display:block;width:100%;padding:20px 24px;min-height:320px;height:40vh;resize:vertical;overflow:auto;background:transparent;color:inherit;font:inherit;line-height:1.75;user-select:text;overflow-wrap:anywhere}
.prose :global(blockquote){border-left:3px solid var(--tone);margin:14px 0;padding-left:14px;color:var(--mute)}
.prose :global(code){background:var(--layer);padding:3px 6px;border-radius:4px}
.prose :global(pre){white-space:pre-wrap}
.prose :global(:first-child){margin-top:0}
footer{padding:10px 20px;color:var(--mute);font-size:12px}
</style>
