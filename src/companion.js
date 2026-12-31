// Optional local chart assets. Existing audio and full chart stay untouched.
let companion=null,fullNotes=[],level=2,native=[],lastSection=-2,lastVoice=-2,lastChord=-2;
let coverCache=new Map(),sampleAudio=null,previewButton=null,chartIndex=null;
function decodeArt(raw){
 const d=new DataView(raw);
 if(d.byteLength<128)return '';
 const w=d.getUint32(16,true),h=d.getUint32(12,true);
 if(!w||!h||w%4||h%4||w>1024||h>1024||d.byteLength<128+w*h/2)return '';
 const c=document.createElement('canvas');c.width=w;c.height=h;
 const ctx=c.getContext('2d'),im=ctx.createImageData(w,h);
 const rgb=n=>[(n>>11)*255/31,((n>>5)&63)*255/63,(n&31)*255/31];
 let p=128;
 for(let y=0;y<h;y+=4)for(let x=0;x<w;x+=4,p+=8){
  const a=d.getUint16(p,true),b=d.getUint16(p+2,true),bits=d.getUint32(p+4,true);
  const u=rgb(a),v=rgb(b),blend=t=>u.map((n,k)=>n*t+v[k]*(1-t));
  const colors=[u,v,blend(a>b?2/3:.5),a>b?blend(1/3):[0,0,0]];
  for(let i=0;i<16;i++){
   const which=(bits>>>(2*i))&3,offset=((y+(i>>2))*w+x+i%4)*4;
   im.data.set(colors[which],offset);im.data[offset+3]=which===3&&a<=b?0:255
  }
 }
 ctx.putImageData(im,0,0);return c.toDataURL()
}
async function cover(host,id,key){
 const cacheKey=key||id;
 if(!coverCache.has(cacheKey)){
  const task=post(key?'/rs-art':'/cover',id,key?JSON.stringify({key}):null)
    .then(r=>r.arrayBuffer()).then(decodeArt).catch(()=>'');
  if(coverCache.size>=120)coverCache.delete(coverCache.keys().next().value);
  coverCache.set(cacheKey,task)
 }
 const url=await coverCache.get(cacheKey);
 if(!url||!host.isConnected)return;
 const img=new Image();img.alt='';img.className='cover';img.src=url;
 host.replaceChildren(img)
}
function stopSample(){
 if(sampleAudio){sampleAudio.pause();URL.revokeObjectURL(sampleAudio.src);sampleAudio=null}
 if(previewButton)previewButton.textContent='Preview';
 previewButton=null
}
async function playSample(button,key){
 const same=button===previewButton;stopSample();if(same)return;
 cancelCountIn();audio.pause();previewButton=button;button.textContent='Loading…';
 try{
  const res=await post('/rs-preview','',JSON.stringify({key}));
  const blob=new Blob([await res.arrayBuffer()],{type:'audio/wav'});
  if(previewButton!==button)return;
  sampleAudio=new Audio(URL.createObjectURL(blob));
  sampleAudio.onended=()=>{if(previewButton===button)stopSample()};
  button.textContent='Stop preview';await sampleAudio.play()
 }catch(e){if(previewButton===button){stopSample();button.textContent='Preview unavailable';button.title=e.message}}
}
async function chartExtras(id,entry,rs){
 const cached=await (await post('/companion',id)).json();
 if(cached?.downbeats)return cached;
 try{
 const attach=async key=>(await post('/attach-chart',id,JSON.stringify({key}))).json();
 if(rs)return attach(rs.key);
 // Older entries did not store their source path. Find candidates by title,
 // then the server verifies every attack and fret before caching the chart.
 let rows=rockCache.get(true)?.rows;
 if(!rows){
  chartIndex??=post('/rocksmith-main').then(r=>r.json()).then(d=>Object.entries(d.items).map(([key,item])=>({key,...item}))).catch(e=>{chartIndex=null;throw e});
  rows=await chartIndex
 }
 const name=normal(titleOf(entry).replace(/ \((stems|full mix)\)$/i,''));
 for(const item of rows){
  if(!item.chart||normal(rockTitle(item.key,item.chart))!==name)continue;
  try{return await attach(item.key)}catch{}
 }
 }catch(e){if(!cached)throw e}
 return cached
}
function editKey(k){return companion&&level!==2?level+'-'+k:k}
function chartLabel(k){
 if(!companion||techEdits[editKey(k)])return '';
 const row=native[k],mask=row[4];
 const tag=[[512,'H'],[1024,'PO'],[8|131072,'×'],[64,'PM'],[32,'NH'],[32768,'PH'],[16384,'T'],[4096,'B'],[65536,'~'],[16,'TR'],[67108864,'>']].find(([flag])=>mask&flag);
 return tag?.[1]||''
}
function setupChart(meta){
 $('chartTools').hidden=$('cueRow').hidden=!companion;
 $('album').replaceChildren();lastSection=lastChord=lastVoice=-2;
 fullNotes=notes;native=[];level=2;
 if(!companion)return;
 coverCache.delete(songId);cover($('album'),songId);
 $('difficulty').replaceChildren();
 for(const i of [0,1,2]){
  const rows=companion.parts[i];
  if(rows.length)$('difficulty').add(new Option(['Easy','Medium','Full'][i]+' · '+rows.length,i))
 }
 $('difficulty').value=companion.parts[meta.level]?.length?meta.level:2;
 // Retain repeated chord attacks for timing, but point to the next change.
 let change=-1;
 for(let i=companion.chords.length-1;i>=0;i--){
  const row=companion.chords[i];
  if(row[1]!==companion.chords[i+1]?.[1])change=i+1;
  row[2]=change
 }
 $('partSelect').replaceChildren(new Option('Jump to section',''));
 const occurrences={};
 companion.sections.forEach(([t,end,name],i)=>{
  let label=name==='noguitar'?'Break':name[0]?.toUpperCase()+name.slice(1);
  occurrences[label]=(occurrences[label]||0)+1;
  $('partSelect').add(new Option(time(t)+' · '+label+' ('+occurrences[label]+')',i))
 });
 $('sectionGroup').hidden=!companion.sections.length;
 for(const [id,rows] of [['voiceCue',companion.voice],['chordCue',companion.chords]]){
  $(id).parentElement.hidden=!rows.length;
  $(id).checked=!!rows.length&&(meta[id]??(id==='chordCue'))
 }
 applyLevel()
}
function applyLevel(){
 level=+$('difficulty').value;
 const part=companion.parts[level];
 native=[];notes=[];
 const seen=new Map(fullNotes.map(n=>[n[0],n]));
 for(let i=0;i<part.length;i++){
  const row=part[i],[t,s,f,sus]=row;
  const end=Math.min(part[i+1]?.[0]??duration,duration,t+(sus>.02?sus:30/+$('bpm').value));
  if(end<=t)continue;
  notes.push(level===2?seen.get(t)||fullNotes[i]:[t,end,tuning[s]+chartTuning[s]+f,s,f]);
  native.push(row)
 }
 techniques=native.map(([,s,f,sus,mask,slide,unpitched])=>{
  const to=slide>=0?slide:unpitched;
  return [0,to>=0?Math.sign(to-f):0,mask&128?1:mask&256?2:0]
 });
 $('summary').textContent=notes.length+' chart attacks · '+native.filter(r=>r[7].length).length+' multi-note attacks';
 $('chartInfo').textContent='Rocksmith beat map · H hammer-on · PO pull-off · × mute · PM palm mute · > accent · NH/PH harmonic · T tap · B bend · ~ vibrato · TR tremolo · Dashed slide = unpitched';
 $('pdfImport').disabled=level!==2;
 $('pdfImport').title=level===2?'':'Switch to Full to import a PDF';
 if(importedPdf)$('pdfLabel').hidden=level!==2;
 lastChord=lastVoice=-2
}
function cueIndex(list,t){
 let a=0,b=list.length;
 while(a<b){let i=(a+b)>>1;if(list[i][0]<=t)a=i+1;else b=i}
 return a-1
}
function updateCues(t){
 if(!companion)return;
 const {voice,chords,sections}=companion;
 const s=cueIndex(sections,t);
 if(s!==lastSection&&document.activeElement!==$('partSelect')){
  $('partSelect').value=s<0?'':String(s);lastSection=s
 }
 const c=cueIndex(chords,t),v=cueIndex(voice,t);
 $('cueRow').hidden=!$('voiceCue').checked&&!$('chordCue').checked;
 $('chordNow').hidden=!$('chordCue').checked;
 $('words').hidden=!$('voiceCue').checked;
 const active=c>=0&&t-chords[c][0]<3;
 const key=(c+1)*2+Number(active);
 if(key!==lastChord){
  lastChord=key;
  const next=chords[active?chords[c][2]:c+1];
  $('chordNow').textContent='Guitar  '+(active?chords[c][1]:'—')+(next?'   →   '+next[1]:'')
 }
 if(v!==lastVoice){
  lastVoice=v;$('words').replaceChildren();
  for(let j=Math.max(0,v-2);j<Math.min(voice.length,v+6);j++){
   const el=document.createElement(j===v?'strong':'span');
   el.textContent=voice[j][2].replace(/\+$/,'')+' ';
   $('words').append(el)
  }
 }
 if(voice.length)$('words').style.visibility=v>=0&&t<=voice[v][0]+voice[v][1]+1||voice[v+1]?.[0]-t<1.5?'visible':'hidden'
}
function jumpSection(i,repeat){
 const item=companion.sections[i];if(!item)return;
 const [start,end]=item;
 if(repeat){A=Math.max(0,start);B=Math.min(duration,end);looping=B>A}
 else looping=false;
 loopUI();audio.currentTime=Math.max(0,start);lastSection=-2;
 $('partSelect').value=String(i);
 const ev=events.find(ev=>ev.t>=start);
 if(ev&&audio.paused){
  const player=$('player'),pad=getComputedStyle(player).position==='sticky'?player.offsetHeight+20:10;
  window.scrollBy(0,rows[ev.row].svg.getBoundingClientRect().top-pad)
 }
}
function setupCompanion(){
 $('difficulty').onchange=()=>{applyLevel();updateScore()};
 $('partSelect').onchange=()=>{if($('partSelect').value!=='')jumpSection(+$('partSelect').value,false);$('partSelect').blur()};
 $('partLoop').onclick=()=>jumpSection(+$('partSelect').value,true);
 $('voiceCue').onchange=$('chordCue').onchange=()=>{updateCues(audio.currentTime);saveSettings()};
 audio.addEventListener('play',stopSample)
}
