// PDF.js runs locally. Read four-line systems first, with a bass-clef fallback.
function readSystems(ctx,items,scale,strings){
 const {width:w,height:h}=ctx.canvas,rgba=ctx.getImageData(0,0,w,h).data;
 const ink=(x,y)=>rgba[(Math.round(y)*w+Math.round(x))*4]<155;
 const lines=[];
 for(let y=0;y<h;y++){
  let n=0,l=w,r=0;
  for(let x=0;x<w;x++)if(ink(x,y)){n++;if(l===w)l=x;r=x}
  if(n<w*.27)continue;
  const p=lines.at(-1);
  if(p&&p.end===y-1){p.end=y;p.y=(p.start+y)/2}
  else lines.push({start:y,end:y,y,l,r})
 }
 const nums=[];
 for(const item of items){
  const raw=item.str.trim();
  if(!/^\d+(\s+\d+)*$/.test(raw))continue;
  for(const hit of raw.matchAll(/\d+/g)){
   const f=Number(hit[0]);if(f>24)continue;
   nums.push({x:scale*(item.transform[4]+item.width*(hit.index+hit[0].length/2)/raw.length),
    y:h-scale*(item.transform[5]+item.height*.34),f})
  }
 }
 const tab=[],staff=[];
 for(let i=0;i+3<lines.length;i++){
  const {y,l,r}=lines[i],d=lines[i+1].y-y;
  if(d<5||d>w*.035)continue;
  let size=2;
  while(size<6&&lines[i+size]&&Math.abs(lines[i+size].y-y-size*d)<d*.19)size++;
  if(size!==4&&size!==5)continue;
  const gap=(lines[i+size-1].y-y)/(size-1);
  let row=[];
  if(size===4){
   for(const n of nums){
    const offset=(n.y-y)/gap,str=Math.round(offset);
    if(str<0||str>3||Math.abs(offset-str)>.42||n.x<l||n.x>r)continue;
    row.push({x:n.x,str,fret:n.f,m:strings[str]+n.f})
   }
  }else{
   // A written bass-clef G2 on the bottom line sounds G1 on bass guitar.
   // Score oval interiors against nearby empty space to reject stems and barlines.
   const candidates=[];
   for(let k=-4;k<=14;k++){
    const cy=y+(4-k/2)*gap;
    const m=31+Math.floor(k/7)*12+[0,2,4,5,7,9,10][(k+7)%7];
    for(let x=Math.ceil(l+3.6*gap);x<r-gap;x+=Math.max(1,Math.floor(gap/10))){
     let core=0,outer=0;
     for(const a of [-.34,0,.34])for(const b of [-.24,0,.24])
      core+=+ink(x+a*gap,cy+(b-a*.32)*gap);
     if(core<8)continue;
     for(const a of [-.34,0,.34])for(const b of [-.68,.68])
      outer+=+ink(x+a*gap,cy+b*gap);
     if(outer<=2)candidates.push({x,m,staff:true,q:core-outer})
    }
   }
   for(const c of candidates.sort((a,b)=>b.q-a.q))
    if(!row.some(n=>Math.abs(n.x-c.x)<gap*.95))row.push(c)
  }
  row.sort((a,b)=>a.x-b.x);
  // Only propose spacing for complete, regularly spaced 4/4 bars.
  const bars=[];
  for(let x=Math.ceil(l);x<=r;x++){
   let dark=0;
   for(let k=0;k<12;k++)dark+=+ink(x,y+(size-1)*gap*(k+.5)/12);
   if(dark>=11&&(!bars.length||x-bars.at(-1)>gap*.5))bars.push(x)
  }
  for(let b=1;b<bars.length;b++){
   const beat=row.filter(n=>n.x>bars[b-1]&&n.x<bars[b]);
   if(![4,8,16].includes(beat.length))continue;
   const step=(beat.at(-1).x-beat[0].x)/(beat.length-1);
   if(beat.some((n,j)=>Math.abs(n.x-beat[0].x-j*step)>step*.2))continue;
   beat.forEach((n,j)=>{n.tick=j*16/beat.length;n.group=beat[0]})
  }
  (size===4?tab:staff).push(...row);
  i+=size-1
 }
 return {tab,staff}
}

async function readPdf(file,strings,progress){
 if(file.size>lowkeyConfig.imports.pdf_mb*1000000)throw Error('Choose a PDF up to '+lowkeyConfig.imports.pdf_mb+' MB.');
 const lib=await import('/pdf.min.mjs');
 lib.GlobalWorkerOptions.workerSrc='/pdf.worker.min.mjs';
 const task=lib.getDocument({data:await file.arrayBuffer(),isEvalSupported:false,enableXfa:false});
 try{
  const doc=await task.promise;
  if(doc.numPages>lowkeyConfig.imports.pdf_pages)throw Error('Use a passage of up to '+lowkeyConfig.imports.pdf_pages+' pages.');
  const tab=[],staff=[],ascii=[];
  for(let page=1;page<=doc.numPages;page++){
   progress(page,doc.numPages);
   const pg=await doc.getPage(page),base=pg.getViewport({scale:1});
   const scale=Math.min(1800/base.width,3000/base.height),viewport=pg.getViewport({scale});
   const canvas=document.createElement('canvas');
   canvas.width=Math.ceil(viewport.width);canvas.height=Math.ceil(viewport.height);
   const ctx=canvas.getContext('2d',{willReadFrequently:true});
   await pg.render({canvasContext:ctx,viewport}).promise;
   const {items}=await pg.getTextContent();
   const rows=readSystems(ctx,items,scale,strings);
   tab.push(...rows.tab);staff.push(...rows.staff);
   const lines=new Map();
   for(const a of items){
    const y=Math.round(a.transform[5]);lines.set(y,(lines.get(y)||'')+a.str)
   }
   for(const line of lines.values())if(/^\s*[GDAE]\s*\|/i.test(line))ascii.push(line);
   canvas.width=0;pg.cleanup()
  }
  if(tab.length<4&&ascii.length){
   try{return parseTab(ascii.join('\n')).map(n=>({...n,m:strings[n.str]+n.fret}))}catch{}
  }
  return tab.length>=4?tab:staff
 }finally{await task.destroy()}
}

// Local sequence alignment with octave equivalence. Reuse passages across repeats.
function alignPdf(audio,ref,strings){
 if(ref.length<4)throw Error('No readable four-string tab or bass-clef passage. Try a digital PDF with selectable fret numbers.');
 const w=ref.length+1;
 if(w*(audio.length+1)>24000000)throw Error('Choose a shorter excerpt for this song.');
 const path=new Uint8Array(w*(audio.length+1)),scores=new Int32Array(w),ends=[];
 const groups=new Map(),hits=[];
 for(let i=1;i<=audio.length;i++){
  let diag=0,peak=0,col=0;
  for(let j=1;j<w;j++){
   const n=ref[j-1],diff=Math.abs(audio[i-1][2]-n.m),dist=Math.abs(diff-12*Math.round(diff/12));
   const prev=scores[j],pair=diag+(dist===0?(diff?5:6):n.staff&&dist===1?1:-5);
   const up=prev-3,left=scores[j-1]-3,s=Math.max(0,pair,up,left);
   scores[j]=s;diag=prev;
   path[i*w+j]=!s?0:s===pair?1:s===up?2:3;
   if(s>peak){peak=s;col=j}
  }
  if(peak>=19)ends.push({i,j:col,peak})
 }
 const used=new Set();
 for(const end of ends.sort((a,b)=>b.peak-a.peak)){
  let {i,j}=end,exact=0;const run=[];
  while(i&&j&&!used.has(i-1)){
   const move=path[i*w+j];if(!move)break;
   if(move===1){
    const n=ref[j-1],pitch=audio[i-1][2],delta=pitch-n.m;
    const acc=delta-12*Math.round(delta/12),m=n.m+acc;
    if((!acc||n.staff&&Math.abs(acc)===1)&&strings.some(s=>m>=s&&m<=s+24)){
     if(!acc)exact++;
     if(!groups.has(n.group))groups.set(n.group,groups.size);
     run.push([i-1,{m,str:n.str,fret:n.fret,tick:n.tick??null,group:'pdf'+groups.get(n.group)}])
    }
   }
   if(move!==3)i--;if(move!==2)j--
  }
  const required=Math.min(6,ref.length,audio.length);
  if(exact<required||run.length<(end.i-i)*.46||run.length<(end.j-j)*.46)continue;
  // Short repeated roots alone are weak evidence for a different arrangement.
  if(run.length<12&&new Set(run.map(([,n])=>n.m%12)).size<2&&ref.length>12)continue;
  for(let k=i;k<end.i;k++)used.add(k);
  for(const [k,n] of run){n.group+='-'+end.i;hits.push([k,n])}
 }
 if(hits.length<Math.max(4,Math.min(18,Math.ceil(Math.min(audio.length,ref.length)*.25))))
  throw Error('No reliable passage matched. Check the song, tuning and score layout. Your current reference is unchanged.');
 return hits.sort((a,b)=>a[0]-b[0])
}

// A short isolated octave displacement is more likely a detector error than
// a whole melodic phrase. Never move a note if its neighbors disagree.
function smoothOctaves(input,locked,strings){
 const proposed=input.map((n,i)=>{
  if(!i||i===input.length-1||locked.has(i))return n;
  const a=input[i-1],b=input[i+1],m=n[2];
  if(n[0]-a[0]>.8||b[0]-n[0]>.8||Math.abs(a[2]-b[2])>4)return n;
  const target=m+(m>a[2]?-12:12);
  if(Math.min(Math.abs(m-a[2]),Math.abs(m-b[2]))<10||
    Math.max(Math.abs(target-a[2]),Math.abs(target-b[2]))>3||
    !strings.some(s=>target>=s&&target<=s+24))return n;
  return [n[0],n[1],target]
 })
 // Consecutive candidates can indicate an intentional alternating octave riff.
 return proposed.map((n,i)=>proposed[i-1]!==input[i-1]||proposed[i+1]!==input[i+1]?input[i]:n)
}

function guidedScore(input,base,reference,auto,strings){
 const matches=new Map(base.matches);
 let corrections=0,adjusted=0;
 const score=input.slice();
 if(reference)for(const [i,hit] of reference.hits){
  const n=input[i];
  if(!n||matches.has(i)||(hit.m-n[2])%12!==0)continue;
  matches.set(i,hit);
  if(hit.m!==n[2]){score[i]=[n[0],n[1],hit.m];adjusted++}
 }
 const result=auto?smoothOctaves(score,matches,strings):score;
 if(auto)result.forEach((n,i)=>{if(n!==score[i])corrections++});
 return {result,adjusted,corrections,aligned:{matches}}
}

let importedPdf=null;
function pdfControls(){
 const ref=importedPdf;
 $('pdfLabel').hidden=!ref&&!positionGuide;
 $('pdfCaption').textContent=ref?'Use PDF reference':'Use PDF octaves';
 $('pdfClear').hidden=$('pdfDownload').hidden=!ref;
 $('pdfTimingLabel').hidden=!ref||!!chartBeats||!ref.hits.some(([,h])=>h.tick!=null);
 $('pdfInfo').textContent=ref?ref.name+' · '+ref.type+' · '+ref.hits.length+' of '+notes.length+' attacks matched':'';
 $('autoLabel').hidden=!!chartBeats;
}
function setupPdf(){
 const file=$('pdfFile');
 $('pdfImport').onclick=()=>file.click();
 $('autoOct').onchange=$('pdfTiming').onchange=updateScore;
 $('pdf').onchange=()=>{
  if(chartBeats&&$('pdf').checked)$('fingering').value='auto';
  updateScore()
 };
 file.onchange=async()=>{
  const f=file.files[0];file.value='';if(!f)return;
  const id=songId,active=notes;
  $('pdfImport').disabled=true;
  $('pdfMessage').textContent='Reading PDF…';
  try{
   const strings=tuning.map((s,i)=>s+(chartTuning?.[i]??0));
   const ref=await readPdf(f,strings,(i,n)=>{if(active===notes)$('pdfMessage').textContent='Reading page '+i+' of '+n+'…'});
   if(active!==notes||songId!==id)return;
   const data={name:f.name,type:ref[0]?.staff?'Bass clef estimate':'Tab',hits:alignPdf(active,ref,strings)};
   if(importedPdf&&!confirm('Replace the current PDF with '+f.name+'? '+data.hits.length+' of '+active.length+' attacks matched.'))return;
   await post('/pdf-save',id,new Blob([JSON.stringify(data)+'\n',f]));
   if(active!==notes||songId!==id)return;
   importedPdf=data;$('pdf').checked=true;$('pdfTiming').checked=true;
   $('fingering').value='auto';pdfControls();updateScore()
  }catch(err){if(active===notes)$('pdfMessage').textContent=err.message}
  finally{
   $('pdfImport').disabled=false;
   if($('pdfMessage').textContent.startsWith('Reading'))$('pdfMessage').textContent=''
  }
 };
 $('pdfClear').onclick=async()=>{
  if(!confirm('Remove this saved PDF and its guidance from LowKey?'))return;
  const id=songId;
  try{
   await post('/pdf-clear',id);
   if(id!==songId)return;
   importedPdf=null;$('pdf').checked=false;$('pdfMessage').textContent='';pdfControls();updateScore()
  }catch(e){$('pdfMessage').textContent=e.message}
 };
 $('pdfDownload').onclick=async()=>{
  try{
   const a=document.createElement('a');a.download=importedPdf.name;
   a.href=URL.createObjectURL(await (await post('/pdf-download',songId)).blob());
   a.click();setTimeout(()=>URL.revokeObjectURL(a.href),30000)
  }catch(e){$('pdfMessage').textContent=e.message}
 }
}
