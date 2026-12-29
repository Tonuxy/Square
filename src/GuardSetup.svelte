<script>
 import {onMount} from 'svelte'
 import {fade} from 'svelte/transition'
 import {api} from './api'
 import Icon from './Icon.svelte'
 let {tell}=$props()
 let connected=$state(false),setup=$state(null),copied=$state('')
 async function check(){if(document.hidden)return;try{connected=(await api('guard.status')).connected}catch{}}
 onMount(()=>{check();const t=setInterval(check,1500);return()=>clearInterval(t)})
 async function begin(){try{setup=await api('guard.setup');copied=''}catch(e){tell(e)}}
 async function copy(name,text){try{await navigator.clipboard.writeText(text);copied=name;return true}catch{tell('Copying failed. Try again.')}}
 async function open(){if(await copy('page',setup.page))try{await api('guard.browser')}catch(e){tell(e)}}
 function close(){setup=null}
 function portal(node){document.getElementById('app').append(node);return()=>node.remove()}
</script>
<svelte:window onkeydowncapture={e=>{if(setup&&e.key==='Escape'){e.stopPropagation();close()}}}/>
<div class="option guard">
 <span><b>Browser extension<em class={{on:connected}}>{connected?'Connected':'Not connected'}</em></b><small>Optional. Asks before a program starts downloading, and follows the setting above.</small></span>
 <button onclick={begin}>{connected?'Details':'Set up'}</button>
</div>
{#if setup}
<div class="shade" {@attach portal} transition:fade={{duration:140}} role="presentation" onmousedown={e=>{if(e.target===e.currentTarget)close()}}>
 <div class="dialog guide" role="dialog" aria-modal="true" aria-labelledby="guide">
 {#if connected}
 <h2 id="guide">You're all set</h2>
 <p>Your browser now asks before it downloads a program. To remove the extension, open <b>{setup.page}</b> and choose Remove.</p>
 <div class="end"><button class="primary" onclick={close}>Done</button></div>
 {:else}
 <h2 id="guide">Add Download Guard to {setup.browser}</h2>
 <ol>
 <li><div><b>Open the extensions page</b><p>{setup.browser} opens with the address copied. Press Ctrl + V in the address bar, then Enter.</p></div><button class="primary" onclick={open}>{copied==='page'?'Open again':'Open '+setup.browser}</button></li>
 <li><div><b>Turn on Developer mode</b><p>The switch is on that page. {setup.browser} needs it for extensions outside its store.</p></div></li>
 <li><div><b>Choose Load unpacked</b><p>Paste the folder path in the window that opens, then choose Select Folder.</p></div><button onclick={()=>copy('folder',setup.folder)}>{#if copied==='folder'}<Icon name="check" size={16}/>Copied{:else}Copy path{/if}</button></li>
 </ol>
 <div class="end"><span role="status">Waiting for {setup.browser}…</span><button onclick={close}>Close</button></div>
 {/if}
 </div>
</div>
{/if}
