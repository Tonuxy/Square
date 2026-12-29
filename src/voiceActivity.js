// Read each stream locally. There is no connection to the audio output and
// no microphone data or speaking status is stored or written to Firestore.
export function voiceActivity(changed) {
  const sources = new Map()
  let ctx, timer
  function report(person, entry, on) {
    if(entry.on === on) return
    entry.on = on
    changed(person,on)
  }
  function sample() {
    const now=performance.now()
    for (const [person,e] of sources) {
      if(e.silent || !e.track.enabled || e.track.muted || e.track.readyState!=='live') {
        e.until=0
        report(person,e,false)
        continue
      }
      e.meter.getFloatTimeDomainData(e.buffer)
      let power=0
      for(let i=0;i<e.buffer.length;i++) power+=e.buffer[i]*e.buffer[i]
      const rms=Math.sqrt(power/e.buffer.length)
      // Speech has gaps, so the quietest moment of the last seconds is the room.
      // A fan or hum stays level and must not count as talking.
      e.low=Math.min(e.low,rms)
      if(++e.count>=30){e.floor=e.low;e.low=Infinity;e.count=0}
      if(rms>Math.max(.012,e.floor*2.7)) e.until=now+320
      report(person,e,now<e.until)
    }
  }
  function remove(person) {
    const e=sources.get(person)
    if(!e)return
    e.source.disconnect()
    e.meter.disconnect()
    sources.delete(person)
    report(person,e,false)
    if(!sources.size){clearInterval(timer);timer=null}
  }
  return {
    add(person,stream) {
      remove(person)
      const track=stream.getAudioTracks()[0]
      if(!track)return
      try{
        ctx??=new AudioContext()
        if(ctx.state==='suspended')ctx.resume().catch(()=>{})
        const meter=ctx.createAnalyser()
        meter.fftSize=1024
        const source=ctx.createMediaStreamSource(stream)
        source.connect(meter)
        sources.set(person,{meter,source,track,buffer:new Float32Array(meter.fftSize),on:false,floor:.003,low:Infinity,count:0,until:0})
        timer??=setInterval(sample,80)
      }catch{ /* Meter availability must never prevent a call. */ }
    },
    mute(person,muted) {
      const e=sources.get(person)
      if(!e)return
      e.silent=muted
      if(muted){e.until=0;report(person,e,false)}
    },
    remove,
    resume(){return ctx?.resume()},
    stop(){
      for(const person of [...sources.keys()])remove(person)
      ctx?.close().catch(()=>{})
    }
  }
}
