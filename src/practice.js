// All reference data comes from the user's local tab. No network access here.
const tuning=[43,38,33,28];
function parseTab(source){
 const rows=[],ref=[];
 for(const line of source.split(/\r?\n/)){
  const row=line.match(/^\s*([GDAE])\s*\|([0-9xXhHpPbBrRsS~.^()\\/\-| \t]+)$/i);
  if(!row)continue;
  if(row[1].toUpperCase()!=='GDAE'[rows.length])throw Error('Use four lines in G, D, A, E order, each starting with the string letter and |.');
  rows.push(row[2].trimEnd().replace(/\|$/,'').split('|'));
  if(rows.length!==4)continue;
  if(rows.some(r=>r.length!==rows[0].length))throw Error('Line up the bar lines on all four strings.');
  for(let bar=0;bar<rows[0].length;bar++){
   const lines=rows.map(r=>r[bar]),width=lines[0].length;
   if(!width||lines.every(l=>!l))continue;
   const timed=lines.every(l=>l.length===width&&!/\t/.test(l));
   const hits=[];
   lines.forEach((l,str)=>{
    for(const match of l.matchAll(/\d+/g)){
     const fret=Number(match[0]);
     if(fret>24)throw Error('Use fret numbers from 0 through 24.');
     hits.push({str,fret,m:tuning[str]+fret,col:match.index})
    }
   });
   hits.sort((a,b)=>a.col-b.col);
   for(let k=0;k<hits.length;k++){
    const hit=hits[k];
    if(hits[k-1]?.col===hit.col)throw Error('Use a single-note tab without stacked chords.');
    hit.group=lines;
    hit.tick=timed?Math.round(16*hit.col/width):null;
    ref.push(hit)
   }
  }
  rows.length=0
 }
 if(rows.length||ref.length<3)throw Error('Paste at least three notes in complete four-string ASCII tab blocks.');
 return ref
}

// Local sequence alignment allows occasional missing or extra detections.
// Trace back one best passage and only use exact pitch matches.
function matchTab(notes,source){
 const ref=Array.isArray(source)?source:parseTab(source),width=ref.length+1;
 if((notes.length+1)*width>16000000)throw Error('Use a shorter passage for this recording.');
 const path=new Uint8Array((notes.length+1)*width),scores=new Int32Array(width);
 let best=0,iBest=0,jBest=0;
 for(let i=1;i<=notes.length;i++){
  let diagonal=0;
  for(let j=1;j<width;j++){
   const prev=scores[j],pair=diagonal+(notes[i-1][2]===ref[j-1].m?4:-4);
   const skipAudio=prev-3,skipRef=scores[j-1]-3;
   const s=Math.max(0,pair,skipAudio,skipRef);
   scores[j]=s;diagonal=prev;
   if(!s)continue;
   path[i*width+j]=s===pair?1:s===skipAudio?2:3;
   if(s>best){best=s;iBest=i;jBest=j}
  }
 }
 const matches=new Map();
 let i=iBest,j=jBest;
 while(i&&j){
  const move=path[i*width+j];if(!move)break;
  if(move===1&&notes[i-1][2]===ref[j-1].m)matches.set(i-1,ref[j-1]);
  if(move!==3)i--;if(move!==2)j--
 }
 if(matches.size<3||best<12)throw Error('No reliable pitch match. Check the tuning or try a longer passage.');
 return {matches,total:ref.length,first:Math.min(...matches.keys())}
}

// State includes the index-finger position, even while an open string rings.
// Retain the cheapest path to each state, then backtrack through the phrase.
function positions(notes,matches=new Map(),mode='auto',strings=tuning){
 let last=[],result=Array(notes.length);
 function finish(i){
  let p=last.reduce((a,b)=>a.cost<b.cost?a:b);
  while(p){result[i--]=[p.str,p.fret];p=p.prev}
  last=[]
 }
 for(let i=0;i<notes.length;i++){
  const [t,,m]=notes[i],fixed=mode==='auto'&&matches.get(i),choices=[];
  const gap=i?t-notes[i-1][1]:0,dt=i?t-notes[i-1][0]:0;
  if(last.length&&gap>1)finish(i-1);
  const haste=1.6/(.9+Math.max(0,dt)+2*Math.max(0,gap));
  for(let str=0;str<4;str++){
   const fret=m-strings[str];
   if(fret<0||fret>24||(fixed&&strings[fixed.str]+fixed.fret===m&&fixed.str!==str))continue;
   for(let hand=Math.max(1,fret-3);hand<=Math.min(21,fret||21);hand++){
    let local=mode==='fifth'?Math.abs(hand-5)*.48:hand*(mode==='low'?.4:.075);
    if(!fret)local+=mode==='fretted'?9:mode==='low'?-.8:hand*.21-.36;
    else local+=.06*(fret-hand)+((fret-hand===3&&hand<5)?.24:0);
    let cost=Infinity,prev=null;
    for(const p of last){
     const move=Math.abs(hand-p.hand),cross=Math.abs(str-p.str);
     const stretch=fret&&p.fret?Math.abs(fret-p.fret):0;
     const shift=move?(1.15+move*.9)*(p.fret&&fret?1:.62):0;
     const change=shift+cross*.22+Math.max(0,cross-1)*.48+
       stretch*.055+Math.max(0,stretch-3)*1.2+(cross&&notes[i-1][2]===m?3:0);
     const next=p.cost+change*haste;
     if(next<cost){cost=next;prev=p}
    }
    choices.push({str,fret,hand,cost:(prev?cost:0)+local,prev})
   }
  }
  if(!choices.length){
   if(last.length)finish(i-1);
   result[i]=[m<strings[3]?3:0,'?']
  }
  last=choices
 }
 if(last.length)finish(notes.length-1);
 return result
}

// Optional local guide. Only move octaves for matching pitch classes.
// Reference tabs take priority over the guide.
function arrange(notes,match,mode,chart,offsets,guide){
 const strings=tuning.map((m,k)=>m+(offsets?.[k]??0));
 if(chart&&mode==='original')return {score:notes,finger:notes.map(n=>n.slice(3,5)),changes:0};
 const fixed=new Map(match.matches);
 let changes=0;
 const score=!guide?notes:notes.map((n,i)=>{
  if(fixed.has(i))return n;
  const [t,e,m]=n,region=guide.find(r=>t>=r.start&&t<r.end);
  const pos=region?.positions.find(([s,f])=>(strings[s]+f-m)%12===0);
  if(!pos){
   // Fit unmatched high detections inside the guide's reach if possible.
   if(region&&m>strings[0]+region.maxFret&&m-12>=strings[3]){
    changes++;
    return [t,e,m-12]
   }
   return n
  }
  const [str,fret]=pos,pitch=strings[str]+fret;
  fixed.set(i,{str,fret});
  if(pitch!==m)changes++;
  return [t,e,pitch]
 });
 return {score,finger:positions(score,fixed,mode,strings),changes}
}
// Give short adjacent attacks distinct positions. Keep the note timestamps
// untouched even when a cluster needs a neighboring sixteenth-note slot.
function preserveAttacks(slots,ticks){
 if(slots.length>ticks)return;
 let next=0;
 for(let k=0;k<slots.length;k++){
  slots[k]=Math.min(ticks-slots.length+k,Math.max(next,slots[k]));
  next=slots[k]+1;
 }
}
function makeGrid(notes,ticks,phase,step,simple,match,useTiming,finger=positions(notes,match.matches),tickAt=t=>(t-phase)/step){
 const grid=Array(ticks).fill(null);
 const slots=notes.map(([t])=>Math.max(0,Math.round(tickAt(t))));
 let guided=0;
 // Use the aligned reference for written placement only. Actual attacks stay on the audio clock.
 for(let k=0;k<notes.length;k++){
  const hit=match.matches.get(k);
  if(!Number.isFinite(hit?.time)||Math.abs(hit.time-notes[k][0])>step*.85)continue;
  const target=Math.round(tickAt(hit.time));
  if(target>(slots[k-1]??-1)&&target<(slots[k+1]??ticks)){
   slots[k]=target;guided++
  }
 }
 if(useTiming){
  const groups=new Map();
  for(const [k,hit] of match.matches){
   if(hit.tick===null)continue;
   if(!groups.has(hit.group))groups.set(hit.group,[]);
   groups.get(hit.group).push([k,hit.tick])
  }
  for(const group of groups.values()){
   if(group.length<3)continue;
   const offsets=group.map(([k,tick])=>tickAt(notes[k][0])-tick).sort((a,b)=>a-b);
   const start=Math.round(offsets[Math.floor(offsets.length/2)]);
   if(offsets.some(delta=>Math.abs(delta-start)>.9))continue;
   for(const [k,tick] of group){
    const target=start+tick;
    if(target>(slots[k-1]??-1)&&target<(slots[k+1]??ticks)){
     slots[k]=target;guided++
    }
   }
  }
 }
 preserveAttacks(slots,ticks);
 for(let k=0;k<notes.length;k++){
  const [t,e,m]=notes[k],i=slots[k],next=slots[k+1]??ticks;
  let j=Math.min(next,ticks,Math.max(i+1,Math.round(tickAt(e))));
  if(j<=i)continue;
  let detached=false;
  if(simple){
   // Infer articulation only over a short metrical unit, never through a long rest.
   let span=next-i;
   if(![2,4].includes(span)||k===notes.length-1){
    const before=i-slots[k-1];
    span=([2,4].includes(before)&&before<=span&&i%before===0)?before:0
   }
   const ratio=span?(e-t)/(span*step):0;
   if(span&&i%span===0&&ratio>=.20&&ratio<=1.15&&j<=i+span){
    j=i+span;
    detached=ratio<.77
   }
  }
  grid.fill({t,e,m,i,detached,finger:finger[k],note:k},i,j)
 }
 return {grid,guided}
}
