export const commands=[
 ["volume","Set volume","sound level|volume|vol|sound","volume"],
 ["brightness","Set brightness","brightness|screen brightness|bright","sun"],
 ["mute","Mute audio","mute|silence|sound off","volume"],
 ["unmute","Unmute audio","unmute|sound on","volume"],
 ["wifi","Open Wi-Fi settings","wifi|wi fi|wireless","wifi"],
 ["bluetooth","Open Bluetooth settings","bluetooth|bt","bluetooth"],
 ["downloads","Open Downloads","downloads|downloads folder","folder"],
 ["settings","Open Windows Settings","settings|windows settings","settings"],
 ["empty","Empty Recycle Bin","empty recycle bin|clear recycle bin","trash"],
 ["display","Display resolution","resolution|display","pc"],
 ["refresh","Display refresh rate","refresh rate|hertz","pc"],
 ["night","Night light","night mode|night light","moon"],
 ["hdr","HDR settings","hdr","sun"],
 ["wallpaper","Wallpaper settings","wallpaper|background","image"]
]
export function distance(a,b){
 let prev=Array.from({length:b.length+1},(_,i)=>i),older
 for(let i=1;i<=a.length;i++){
 const row=[i]
 for(let j=1;j<=b.length;j++){
 row[j]=Math.min(row[j-1]+1,prev[j]+1,prev[j-1]+(a[i-1]!==b[j-1]?1:0))
 if(i>1&&j>1&&a[i-1]===b[j-2]&&a[i-2]===b[j-1])row[j]=Math.min(row[j],older[j-2]+1)
 }
 older=prev;prev=row
 }
 return prev[b.length]
}
export const clean=q=>q.toLowerCase().trim().replace(/^(open|opn|launch|start|run|play|find|search|search for|show|öppna|starta|spela|hitta|sök)\s+(?=\S)/,'')
export function suggest(q){
 if(!q||q.length>70)return []
 const value=q.match(/\b(\d{1,3})%?$/)
 const term=clean(q).replace(/\b(please|set|change|make|my|the|to|at|turn|adjust)\b/g,'').replace(/\d+%?$/,'').replace(/-/g,' ').replace(/\s+/g,' ').trim()
 if(!term)return []
 return commands.flatMap(([kind,label,aliases,icon],idx)=>{
 const score=Math.max(...aliases.split('|').map(v=>v===term?200:term.length>=2&&(v.startsWith(term)||v.includes(' '+term))?104:term.length>=4&&distance(term,v)<=Math.min(2,Math.floor(v.length/4))?112:0))
 if(!score||idx<2&&(!value||+value[1]>100)||idx>=2&&value)return []
 return [{kind,value:value?+value[1]:0,name:label+(idx<2?' to '+value[1]+'%':''),icon,score,meta:score===112?'Suggested correction · Windows':'Windows command'}]
 }).sort((a,b)=>b.score-a.score)
}
