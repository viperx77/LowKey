// One monotonic time grid for the notation and Web Audio. A tick is a sixteenth.
let detected=null,beatPlan=null,beatScale=1,downbeat=0,beatSource='fixed',oldPulse=-1;
const mod=(n,m)=>((n%m)+m)%m;
function positionIn(times,t){
 let a=0,b=times.length;
 while(a<b){const i=(a+b)>>1;if(times[i]<=t)a=i+1;else b=i}
 const i=Math.max(0,Math.min(times.length-2,a-1));
 return i+(t-times[i])/(times[i+1]-times[i])
}
function timeIn(times,t){
 const i=Math.max(0,Math.min(times.length-2,Math.floor(t)));
 return times[i]+(times[i+1]-times[i])*(t-i)
}
function meterParts(label){
 const [n,d]=label.split('/').map(Number);
 const compound=d===8&&n>=6&&n%3===0;
 return {count:compound?n/3:n,unit:compound?6:16/d}
}
function chartMeter(n){return [6,9,12].includes(n)?n+'/8':n+'/4'}
function planBeats(){
 const offset=Number($('offset').value)||0;
 const map=chartBeats|| (beatSource==='track'?detected?.beats:null);
 const rate=+ $('bpm').value||100;
 const time=b=>offset+(map?timeIn(map,b/beatScale):b*60/rate);
 const pulse=t=>map?positionIn(map,t-offset)*beatScale:(t-offset)*rate/60;
 const auto=$('meter').value==='auto';
 const marked=chartBeats&&auto&&beatScale===1&&downbeat===0?companion?.downbeats:null;
 const boundaries=marked?.length>=2&&marked.length<chartBeats.length*.9?marked:null;
 const label=auto?detected?.meter||'4/4':$('meter').value;
 const {count,unit}=meterParts(label);
 let begin=mod(downbeat,count);
 if(begin>0)begin-=count;
 // A small positive attack offset rounds to tick zero, not a pickup bar.
 if(!chartBeats&&pulse(0)<begin-.5/unit)begin-=count;
 if(boundaries)begin=0;
 const bars=[],times=[],clicks=[];
 let b=begin,idx=0;
 let prev=4;
 const limit=pulse(duration);
 if(!Number.isFinite(limit)||limit>100000)throw Error('Invalid beat spacing');
 while(b<limit||!bars.length){
  let beats=count,size=count*unit,sig=label;
  if(boundaries){
   while(idx<boundaries.length&&boundaries[idx]<=b)idx++;
   const span=idx<boundaries.length?boundaries[idx]-b:prev;
   beats=span>0&&span<=16?span:prev;
   prev=beats;sig=chartMeter(beats);size=beats*16/Number(sig.split('/')[1])
  }
  const base=times.length;
  bars.push({base,size,sig});
  const group=meterParts(sig).unit;
  for(let j=0;j<size;j++){
   const at=time(b+j*beats/size);
   times.push(at);
   if(j%group||at<-.00001||at>=duration)continue;
   if(chartBeats&&(b+j*beats/size)>(chartBeats.length-1)*beatScale)continue;
   // Discard implausibly close chart markers, e.g. a second click 40 ms after zero.
   if(clicks.length&&at-clicks.at(-1).at<.105)continue;
   clicks.push({at,accent:j===0,sig,num:j/group+1})
  }
  b+=beats;
  if(times.length>250000)throw Error('Score is too long')
 }
 times.push(time(b));
 const tickAt=t=>positionIn(times,t);
 const tickTime=t=>timeIn(times,t);
 oldPulse=-1;
 $('meterInfo').textContent=(chartBeats?(boundaries?'Chart measures':'Chart pulse'):map?'Tracked beats':'Fixed tempo')+
  (auto&&!boundaries?(detected?(detected.uncertain?' · Check estimated meter':' · Estimated meter'):' · Assumed 4/4'):'')+
  (beatScale!==1?' · '+beatScale+'×':'');
 return {bars,times,clicks,tickAt,tickTime}
}
// One bar of clicks at the tempo and meter of the playback position.
function countInTiming(plan,position,speed){
 const tick=plan.tickAt(position);
 const bar=plan.bars.find(b=>tick<b.base+b.size)||plan.bars.at(-1);
 const {count}=meterParts(bar.sig);
 const span=plan.tickTime(bar.base+bar.size)-plan.tickTime(bar.base);
 return {count,interval:span/count/speed}
}
function showPulse(t){
 if(!beatPlan)return;
 const clicks=beatPlan.clicks;
 let lo=0,hi=clicks.length;
 while(lo<hi){const mid=(lo+hi)>>1;if(clicks[mid].at<=t)lo=mid+1;else hi=mid}
 if(lo===oldPulse)return;oldPulse=lo;
 const p=clicks[lo-1],a=Math.max(0,lo-3),b=Math.min(clicks.length-1,lo+1);
 const dt=p&&b>a?(clicks[b].at-clicks[a].at)/(b-a):0;
 const bpm=dt>=.15&&dt<=2.5?60/dt:+$('bpm').value;
 const sig=p?.sig||beatPlan.bars[0].sig;
 $('beatReadout').textContent=sig+' · '+(p?'Beat '+p.num:'Ready')+' · '+Math.round(bpm*audio.playbackRate)+' BPM';
 $('beatReadout').title=meterParts(sig).unit===6?'Dotted-quarter pulses per minute':'Pulses per minute at playback speed'
}
function restoreMeter(meta,manual){
 detected=chartBeats?null:meta.pulse;
 const saved=meta.meterSettings;
 beatSource=chartBeats?'chart':detected&&(saved?saved.source==='track':!manual)?'track':'fixed';
 beatScale=beatSource==='fixed'?1:saved?.scale||1;
 $('meter').value=saved?.meter||'auto';
 if(!$('meter').value)$('meter').value='auto';
 downbeat=saved?.first??(beatSource==='track'?detected.first:0);
 $('bpm').value=beatSource==='track'?+(detected.bpm*beatScale).toFixed(2):meta.bpm;
 $('offset').value=saved||beatSource==='fixed'?+meta.phase.toFixed(3):0;
 $('offset').parentElement.hidden=false;
 $('offsetLabel').textContent=beatSource==='fixed'?'Beat offset (s)':'Beat shift (s)';
 $('bpm').step='0.01';
 $('bpm').max=360;
 $('bpm').min=25;
 $('beatReset').textContent=chartBeats?'Reset chart':'Reset beats';
}
function meterSettings(){return {meter:$('meter').value,first:downbeat,scale:beatScale,source:beatSource,display:beatPlan?.bars[0]?.sig}}
function changeMeter(){
 cancelCountIn();
 $('offsetLabel').textContent=beatSource==='fixed'?'Beat offset (s)':'Beat shift (s)';
 updateScore();restartClicks()
}
function setupMeter(){
 $('meter').onchange=()=>{if(chartBeats)downbeat=0;changeMeter()};
 $('offset').onchange=changeMeter;
 $('bpm').onchange=()=>{
  if(beatSource==='track')$('offset').value=+(+$('offset').value+detected.beats[0]).toFixed(3);
  downbeat=0;beatScale=1;beatSource='fixed';changeMeter()
 };
 $('beatReset').onclick=()=>{
  beatScale=1;beatSource=chartBeats?'chart':detected?'track':'fixed';
  downbeat=detected?.first||0;
  $('meter').value='auto';$('offset').value=0;
  if(detected)$('bpm').value=detected.bpm;
  changeMeter()
 };
 for(const [id,factor] of [['halfBeat',.5],['doubleBeat',2]]){
  $(id).onclick=()=>{
   const rate=+$('bpm').value*factor;
   if(rate<25||rate>360)return;
   if(beatSource!=='fixed')beatScale*=factor;
   $('bpm').value=+rate.toFixed(2);downbeat=Math.round(downbeat*factor);changeMeter()
  }
 }
 $('setOne').onclick=()=>{
  const t=audio.currentTime;
  const map=chartBeats||(beatSource==='track'?detected.beats:null);
  if(chartBeats&&$('meter').value==='auto'){
   const sig=$('beatReadout').textContent.split(' ')[0];
   $('meter').value=sig;if(!$('meter').value)$('meter').value='4/4'
  }
  const period=60/+$('bpm').value;
  const relative=t-Number($('offset').value);
  downbeat=Math.round(map?positionIn(map,relative)*beatScale:relative/period);
  $('offset').value=+(t-(map?timeIn(map,downbeat/beatScale):downbeat*period)).toFixed(3);
  changeMeter()
 }
}
