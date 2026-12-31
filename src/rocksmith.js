// Local reference search. Protected archives contribute file names only.
let rockIndex=null,rockRef=null,preview=null,rockLimit=30;
const rockCache=new Map();
function mainSearch(){return $('rsPanel').parentElement.id==='rsBrowse'}
function loadResults(){
 const main=mainSearch(),saved=rockCache.get(main);
 $('rsReady').parentElement.hidden=main;
 $('rsAll').textContent=main?'Show all folders':'Show all playable references';
 $('rsQuery').placeholder=main?'Artist, title, folder or chart filename':'Artist, title, song pack or file code';
 $('rsPanel').querySelector('summary').textContent=main?'Rocksmith · '+lowkeyConfig.rocksmith:'Rocksmith · Search local songs and bass references';
 $('rsHelp').hidden=main;
 $('rsResults').replaceChildren();$('rsCount').textContent='';$('rsMore').hidden=true;
 rockIndex=saved?.rows??null;
 $('rsScan').disabled=false;
 $('rsInfo').textContent=saved?.info??'';
 $('rsRoots').textContent=saved?.roots??'';
 if(rockIndex)renderRock();
}
function normal(s){return s.normalize('NFKD').replace(/[\u0300-\u036f]/g,'').toLowerCase().replace(/[^a-z0-9]+/g,' ').trim()}
function rockTitle(key,bass){return bass?[bass.artist,bass.title].filter(Boolean).join(' — ')||key:key.replace(/(_na|_dd)+$/i,'').replaceAll('_',' ')}
async function scanRock(){
 const main=mainSearch();
 $('rsScan').disabled=true;$('rsInfo').textContent=main?'Scanning '+lowkeyConfig.rocksmith+'…':'Scanning local folders…';
 try{
 const data=await (await post(main?'/rocksmith-main':'/rocksmith')).json();
 const rows=Object.entries(data.items).map(([key,row])=>{
 const title=rockTitle(row.folder||key,row.chart||row.bass),names=normal([row.folder||key,title,...row.paths.map(p=>p.split('\\').slice(-2).join(' '))].join(' '));
 return {key,title,names,compact:names.replaceAll(' ',''),...row}
 }).sort((a,b)=>Number(!!(b.bass||b.chart))-Number(!!(a.bass||a.chart))||a.title.localeCompare(b.title));
 const total=rows.filter(x=>x.chart).length;
 const info=main?data.folders.toLocaleString()+' folders · '+total.toLocaleString()+' bass charts · '+rows.filter(x=>!x.chart).length+' folders without a usable bass chart':data.packages.toLocaleString()+' packages · '+total+' chart files · '+rows.filter(x=>x.bass).length+' Sloppak references';
 rockCache.set(main,{rows,info,roots:data.roots.join('  •  ')});
 if(main===mainSearch())loadResults()
 }catch(err){if(main===mainSearch()){$('rsInfo').textContent=err.message;$('rsScan').disabled=false}}
}
function renderRock(){
 stopSample();
 if(!rockIndex)return;
 const query=normal($('rsQuery').value),words=query.split(' ').filter(Boolean);
 const results=rockIndex.filter(x=>(!$('rsReady').checked||x.bass||x.chart)&&words.every(w=>x.names.includes(w)||x.compact.includes(w)));
 const list=$('rsResults');list.replaceChildren();
 $('rsCount').textContent=results.length?results.length.toLocaleString()+' matches':'No matches. Try fewer words, an artist or the package code.';
 for(const item of results.slice(0,rockLimit)){
 const row=document.createElement('div');row.className='row rsItem';
 row.innerHTML='<div class="name"><b></b><details><summary></summary><small></small></details></div><span></span>';
 row.querySelector('b').textContent=item.title;
 row.querySelector('summary').textContent=item.folder?item.folder+' · Show path':item.paths.length+' file'+(item.paths.length===1?'':'s')+' · Show paths';
 row.querySelector('small').textContent=item.paths.join('\n');
 const status=row.querySelector('span');
 if(item.chart){
 const art=document.createElement('div');row.prepend(art);
 if(mainSearch()){
  const observer=new IntersectionObserver(entries=>{
   if(entries.some(x=>x.isIntersecting)){observer.disconnect();cover(art,'',item.key)}
  },{rootMargin:'80px'});
  observer.observe(row)
 }
 const chart=item.chart;
 const detail=document.createElement('small');
 detail.textContent='Bass chart · '+time(chart.duration)+' · '+chart.bpm+' BPM';
 row.querySelector('.name').append(detail);
 const add=(label,fn)=>{const b=document.createElement('button');b.textContent=label;b.onclick=fn;status.append(b)};
 if(songId&&!chartBeats)add('Compare bass',async()=>{
  try{
   const id=songId,arr=await (await post('/rs-chart','',JSON.stringify({key:item.key}))).json();
   if(id!==songId)return;
   compareRock({...item,bass:{...chart,notes:arr.filter(([,s])=>chart.tuning[s]===0)}})
  }catch(e){$('rsMessage').textContent=e.message}
 });
 if(chart.audio){
  add('Preview',e=>playSample(e.currentTarget,item.key));
  add('Open full mix',()=>load(null,null,{...item,split:false}));
  add('Import with stems',()=>load(null,null,{...item,split:true}))
 }else if(!songId)status.textContent='Compare with a practice song';
 }
 else if(!item.bass)status.textContent=item.folder?'No usable bass chart':'Filename only';
 else if(!songId||chartBeats)status.textContent='Bass available · Open an audio transcription to compare';
 else{
 const button=document.createElement('button');button.textContent='Compare bass';
 button.onclick=()=>compareRock(item);status.append(button)
 }
 list.append(row)
 }
 $('rsMore').hidden=results.length<=rockLimit
}
function compareRock(item){
 preview=null;$('rsApply').hidden=true;
 try{
 const ref=item.bass.notes.map(([t,str,fret])=>({t,str,fret,m:tuning[str]+fret}));
 const aligned=matchTab(notes,ref);
 // Estimate recording offset from the largest cluster of matched attacks.
 const pairs=Array.from(aligned.matches,([i,h])=>({i,h,delta:notes[i][0]-h.t})).sort((a,b)=>a.delta-b.delta);
 let lo=0,start=0,size=0;
 for(let j=0;j<pairs.length;j++){
 while(pairs[j].delta-pairs[lo].delta>.36)lo++;
 if(j-lo+1>size){start=lo;size=j-lo+1}
 }
 const shift=pairs[start+Math.floor(size/2)].delta;
 const hits=pairs.filter(p=>Math.abs(p.delta-shift)<=.2).map(p=>[p.i,p.h.str,p.h.fret,Math.round((p.h.t+shift)*1000)]).sort((a,b)=>a[0]-b[0]);
 if(hits.length<Math.max(6,.12*Math.min(notes.length,ref.length)))throw Error('Too few notes agree in pitch and time. Try another version or check the recording.');
 preview={title:item.title,path:item.bass.path,hits,total:ref.length};
 $('rsMessage').textContent=item.title+' · '+hits.length+' of '+notes.length+' detected notes agree in pitch and timing. Applying replaces the current reference.';
 $('rsApply').hidden=false
 }catch(err){$('rsMessage').textContent=err.message}
}
function restoreRock(data){
 if(!data?.hits?.length)throw Error('Missing reference data.');
 const hits=new Map();
 for(const [i,str,fret,ms] of data.hits){
 if(!notes[i]||tuning[str]+fret!==notes[i][2]||!Number.isFinite(ms))continue;
 hits.set(i,{str,fret,time:ms/1000,tick:null})
 }
 if(!hits.size)throw Error('The saved reference does not match the recording.');
 setReference('');rockRef=data;match={matches:hits,total:data.total,first:Math.min(...hits.keys())};
 $('rsClear').hidden=false;
}
function mountRock(inSong){
 const panel=$('rsPanel');
 $(inSong?'rsStudio':'rsBrowse').append(panel);
 panel.open=false;preview=null;$('rsApply').hidden=true;$('rsMessage').textContent='';
 $('rsQuery').value=inSong?$('title').textContent.replace(/ \((full mix|stems)\)$/i,''):'';$('rsReady').checked=false;
 $('rsClear').hidden=!inSong||!rockRef;rockLimit=30
 loadResults()
}
function rockSetup(){
 $('rsPanel').hidden=!lowkeyConfig.rocksmithEnabled;
 loadResults();
 $('rsPanel').ontoggle=()=>{if($('rsPanel').open){if(rockIndex)renderRock();else scanRock()}else stopSample()};
 $('rsScan').onclick=scanRock;
 $('rsQuery').oninput=$('rsReady').onchange=()=>{preview=null;$('rsApply').hidden=true;$('rsMessage').textContent='';rockLimit=30;renderRock()};
 $('rsMore').onclick=()=>{rockLimit+=30;renderRock()};
 $('rsAll').onclick=()=>{$('rsQuery').value='';$('rsReady').checked=!mainSearch();$('rsQuery').oninput()};
 $('rsApply').onclick=()=>{
 if(!preview)return;
 restoreRock(preview);updateScore();$('rsMessage').textContent='Applied. The original transcription is preserved.';$('rsApply').hidden=true;preview=null
 };
 $('rsClear').onclick=()=>{setReference('');updateScore();$('rsMessage').textContent='Original transcription restored.'}
}
