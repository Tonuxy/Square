import {mount} from 'svelte'
import {getCurrentWindow} from '@tauri-apps/api/window'
import {api} from './api'
import App from './App.svelte'
import Command from './Command.svelte'
import Widgets from './Widgets.svelte'
import '@fontsource-variable/dm-sans/index.css'
import './theme.css'
import './layout.css'
import './glass.css'
const label=getCurrentWindow().label
const single=label.startsWith('widget-')?label[7].toUpperCase()+label.slice(8):''
const component=label==='command'?Command:label==='widgets'||single?Widgets:App
if(label!=='main')api('init').then(({lib:{settings:s}})=>{document.documentElement.classList.toggle('light',s.light);document.documentElement.style.setProperty('--accent',s.accent)})
mount(component,{target:document.getElementById('app'),props:label==='command'?{floating:true}:label==='widgets'?{dock:true}:{single}})
