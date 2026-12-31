// Parse only the displayed filename stem. No path, audio or duration is uploaded.
function albumQuery(name){
 let clean=name.replaceAll('_',' ').replace(/\s+/g,' ').trim()
  .replace(/^(?:cd|disc)\s*\d+\s*[-.: ]+\s*/i,'')
  .replace(/^(?:\d[-.])?\d{1,3}\s*[-.)–—]+\s*(?=.{2,})|^0\d{1,2}\s+(?=.{2,})/,'')
  .replace(/\s*[\[(](?:official\b|lyrics?\b|audio\b|music video\b|hd\b|hq\b|visuali[sz]er\b|(?:\d{4} )?remaster(?:ed)?\b|[0-9]+ ?kbps\b)[^\])]*[\])]/ig,' ')
  .replace(/\s+(?:[-–—]\s*)?(?:official (?:music )?video|lyrics? video|\d+ ?kbps)$/i,'')
  .replace(/\s+/g,' ').trim();
 const parts=clean.split(/\s+[-–—|]\s+|\s*[–—|]\s*/);
 const artist=parts.length>1?parts.shift().trim():'';
 const title=parts.join(' - ').trim();
 return {artist,title,query:[artist,title].filter(Boolean).join(' ').slice(0,220)}
}
function artKey(s){return s.normalize('NFKD').toLowerCase().replace(/[\u0300-\u036f]/g,'').replace(/&/g,'and').replace(/[^\p{L}\p{N}]/gu,'')}
function albumMatches(rows,guess,seconds){
 const seen=new Set(),list=[];
 for(const [index,r] of rows.entries()){
  const a=artKey(r.artist),t=artKey(r.title),q=artKey(guess.query);
  const pair=!!a&&!!t&&(q===a+t||q===t+a);
  const exact=t===q&&!guess.artist;
  const delta=Math.abs(r.seconds-seconds);
  const popularity=Math.min(1,(r.rank||0)/600000);
  const score=(pair?100:exact?65:0)+(delta<2?24:delta<5?18:delta<10?9:0)+popularity*10-index*.6;
  list.push({...r,score,pair,exact,delta});
 }
 list.sort((a,b)=>b.score-a.score);
 const sorted=list.filter(r=>!seen.has(r.key)&&seen.add(r.key)).slice(0,6);
 const top=sorted[0];
 const rival=top&&sorted.find(r=>artKey(r.artist)!==artKey(top.artist)&&(r.exact||r.pair));
 const confident=!!top&&(top.pair&&top.delta<=12||top.exact&&top.delta<=4)&&(!rival||top.score-rival.score>=9);
 return {sorted,confident}
}
const albumCache=new Map();
let activeAlbum=null,lookupRun=0;
function jpegUrl(bytes){
 return new Promise((resolve,reject)=>{
  const reader=new FileReader();reader.onload=()=>resolve(reader.result);reader.onerror=reject;
  reader.readAsDataURL(new Blob([bytes],{type:'image/jpeg'}))
 })
}
async function showAlbum(host,entry){
 if(!entry.art)return;
 const key=entry.id+entry.art.key;
 host.dataset.cover=key;
 try{
  if(!albumCache.has(key)){
   if(albumCache.size>80)albumCache.delete(albumCache.keys().next().value);
   albumCache.set(key,post('/art-read',entry.id).then(r=>r.arrayBuffer()).then(jpegUrl))
  }
  const img=new Image();img.className='cover';img.alt=entry.art.album;
  img.src=await albumCache.get(key);
  if(host.isConnected&&host.dataset.cover===key)host.replaceChildren(img)
 }catch{albumCache.delete(key)}
}
function updateAlbum(entry,art){
 const row=catalog.find(x=>x.id===entry.id);
 if(row)row.art=art;
 entry.art=art;
 if(!duration&&!loading)renderCatalog();
 if(songId!==entry.id)return;
 const old=$('title').textContent;
 $('title').textContent=titleOf(entry);
 if($('query').value===old){$('query').value=titleOf(entry);searchLink()}
 if($('rsQuery').value===old)$('rsQuery').value=titleOf(entry);
 $('album').dataset.cover='';$('album').replaceChildren();
 $('albumText').textContent=art?art.album+' · Cover via Deezer':'';
 $('clearAlbum').hidden=!art;
 $('artTools').querySelector('summary').textContent=art?'Change album art':'Find album art';
 if(art)showAlbum($('album'),entry)
}
function setupAlbum(entry,fromFile){
 activeAlbum=entry;lookupRun++;
 $('artTools').hidden=!!chartBeats;
 $('artTools').open=false;$('albumList').replaceChildren();
 $('artStatus').textContent='';$('albumText').textContent='';
 $('album').dataset.cover='';
 if(chartBeats)return;
 const guess=albumQuery(rawTitle(entry));
 $('albumQuery').value=entry.art?entry.art.artist+' '+entry.art.title:guess.query;
 updateAlbum(entry,entry.art);
 if(fromFile&&!entry.art&&$('autoArt').checked&&guess.query.length>=2&&!/^(track|recording|untitled|audio)\s*\d*$/i.test(guess.query))lookupAlbum(guess)
}
async function saveAlbum(entry,r,run,bytes){
 if(run!==lookupRun)return;
 $('artStatus').textContent='Saving cover…';
 const data=await bytes;
 if(run!==lookupRun)return;
 const img=new Image();img.src=await jpegUrl(data);await img.decode();
 if(run!==lookupRun)return;
 const art={artist:r.artist,title:r.title,album:r.album,key:r.key};
 await post('/art-save',entry.id,new Blob([JSON.stringify(art)+'\n',data]));
 albumCache.set(entry.id+art.key,Promise.resolve(img.src));
 updateAlbum(entry,art);
 if(run!==lookupRun)return;
 $('artTools').open=false;$('artStatus').textContent='';$('albumList').replaceChildren();
}
async function lookupAlbum(guess){
 const auto=!!guess,entry=activeAlbum;
 const query=(guess?.query||$('albumQuery').value).trim();
 if(!query)return;
 const run=++lookupRun;
 $('albumList').replaceChildren();$('artStatus').textContent='Looking up album art…';
 const fail=e=>{if(run===lookupRun)$('artStatus').textContent='Could not load artwork. '+e.message+' You can retry in Find album art.'};
 try{
  const rows=await (await post('/art-search','',query)).json();
  if(run!==lookupRun)return;
  const {sorted,confident}=albumMatches(rows,guess||albumQuery(query),entry.duration);
  if(!sorted.length){$('artStatus').textContent='No album match. Try the artist and song title.';return}
  const fetchImage=r=>post('/art-image','',r.key).then(res=>res.arrayBuffer());
  if(auto&&confident){
   await saveAlbum(entry,sorted[0],run,fetchImage(sorted[0]));return
  }
  $('artTools').open=true;
  $('artStatus').textContent=auto?'Several versions may fit. Choose the recording you want.':'Choose a recording to save its title, artist and cover.';
  for(const r of sorted.slice(0,6)){
   const b=document.createElement('button'),img=new Image(),label=document.createElement('span');
   b.type='button';img.alt='';img.className='cover';
   label.textContent=r.artist+' — '+r.title+'\n'+r.album+' · '+time(r.seconds);
   b.append(img,label);$('albumList').append(b);
   let bytes;
   const observer=new IntersectionObserver(items=>{
    if(!items.some(x=>x.isIntersecting))return;
    observer.disconnect();if(run!==lookupRun)return;
    bytes=fetchImage(r);
    bytes.then(jpegUrl).then(url=>img.src=url).catch(()=>{bytes=null;img.hidden=true})
   });
   observer.observe(b);
   b.onclick=()=>{
    if(run!==lookupRun)return;
    const chosen=++lookupRun;
    saveAlbum(entry,r,chosen,bytes||fetchImage(r)).catch(e=>{
     if(chosen===lookupRun){lookupRun=run;fail(e)}
    })
   }
  }
 }catch(e){fail(e)}
}
function initAlbum(){
 $('artForm').onsubmit=e=>{e.preventDefault();lookupAlbum()};
 $('clearAlbum').onclick=async()=>{
  const entry=activeAlbum;lookupRun++;
  try{
   await post('/art-clear',entry.id);updateAlbum(entry,null);
   if(entry.id===songId){$('albumList').replaceChildren();$('artStatus').textContent='';$('albumQuery').value=albumQuery(rawTitle(entry)).query}
  }catch(e){$('artStatus').textContent=e.message}
 };
 $('autoArt').onchange=async()=>{
  try{await post('/art-auto','',String($('autoArt').checked))}
  catch(e){$('error').textContent=e.message}
 };
 post('/art-auto').then(r=>r.json()).then(v=>{$('autoArt').checked=v}).catch(()=>{$('autoArt').checked=false})
}
