(() => {
 const groups=[
 ['practice','Practice','Starting choices for new songs. Saved song settings take priority.',[
  ['practice.view','Score view',{tab:'Tab only',staff:'Bass clef',both:'Tab and bass clef'}],
  ['practice.fingering','Fingering',{auto:'Automatic',low:'Low position',fretted:'Prefer fretted',fifth:'Fifth position'}],
  ['practice.rhythm','Rhythm',{simple:'Simplified',detail:'Detailed'}],
  ['practice.metronome','Metronome'],['practice.count_in','One-bar count-in'],
  ['practice.click_volume','Click volume (%)',[0,100]],['practice.follow','Follow playback'],['practice.show_techniques','Show techniques']
 ]],
 ['rocksmith','Rocksmith','Use local, already decrypted Rocksmith files. LowKey does not decrypt archives.',[
  ['rocksmith.enabled','Enable Rocksmith search and import'],
  ['rocksmith.songs_folder','Song root folder','folder','Choose the parent folder containing the unpacked song folders.'],
  ['rocksmith.reference_folders','Additional reference folders','list','Used for matching bass references while practicing. The song root is searched automatically.'],
  ['rocksmith.scan_depth','Maximum scan depth',[1,64]],
  ['paths.decoder','Audio decoder','decoder','vgmstream is needed for Rocksmith audio. You can search charts without it.']
 ]],
 ['audio','Separation','Choose how new imports are processed. GPU processing falls back to CPU when unavailable.',[
  ['separation.engine','Preferred engine',{cpu:'CPU',cuda:'NVIDIA GPU (Auto)'}],
  ['separation.threads','Processing threads',[1,256]],['separation.shifts','Separation passes',[1,32],'More passes increase processing time.'],
  ['paths.cpu_model','CPU model','model'],['paths.gpu_folder','GPU add-on folder','folder'],
  ['paths.gpu_model','GPU model','model','Relative model paths start in the GPU add-on folder.'],
  ['paths.cuda_libraries','CUDA libraries','folder','Leave blank for automatic detection, or choose the folder containing cublas64_12.dll and cudnn64_8.dll.']
 ]],
 ['files','Library & imports','Switching libraries opens the selected folder. Existing songs stay in their original location.',[
  ['paths.library','Song library','folder'],['paths.guides','Practice guides','folder'],
  ['imports.find_album_art','Find album artwork','bool','Sends artist and title to Deezer. Audio stays local.'],
  ['imports.audio_mb','Audio size limit (MB)',[1,2000]],['imports.pdf_mb','PDF size limit (MB)',[1,200]],['imports.pdf_pages','PDF page limit',[1,500]]
 ]],
 ['startup','Startup','These changes apply the next time you start LowKey.',[
  ['startup.open_browser','Open browser automatically','bool','When off, open the address printed in the LowKey console.'],
  ['startup.port','Local port',[0,65535],'Use 0 to choose a free port automatically.']
 ]]
 ];
 const dlg=document.createElement('dialog');
 dlg.id='preferences';dlg.setAttribute('aria-labelledby','prefsHeading');
 dlg.innerHTML=`<div class="prefsTop"><h2 id="prefsHeading">Settings</h2><button id="prefsClose" aria-label="Close settings">×</button></div>
 <div class="prefsGrid"><nav aria-label="Settings categories"></nav><div class="prefsBody"></div></div>
 <footer><button id="prefsReset">Reset section</button><small id="prefsStatus" role="status"></small><button id="prefsCancel">Cancel</button><button class="primary" id="prefsSave">Save changes</button></footer>`;
 document.body.append(dlg);
 const body=dlg.querySelector('.prefsBody'),nav=dlg.querySelector('nav'),status=$('prefsStatus');
 let original,defaults,base,current,busy=false;
 const controls=new Map(),api=async(name,data)=>(await post('/preferences/'+name,'',data?JSON.stringify(data):null)).json();
 const el=(name,parent,text)=>{const n=document.createElement(name);parent.append(n);if(text!==undefined)n.textContent=text;return n};
 const button=(parent,name,click)=>{const b=el('button',parent,name);b.onclick=click;return b};
 function lock(state,message=''){
  busy=state;status.textContent=message;
  for(const n of dlg.querySelectorAll('button'))n.disabled=state;
  body.inert=state;
 }
 async function action(msg,fn){
  if(busy)return;
  lock(true,msg);
  try{const result=await fn();lock(false,result||'')}catch(e){lock(false,e.message);if(!dlg.open)$('error').textContent=e.message}
 }
 function pathBox(row,kind,value,label,remove=false){
  const wrap=el('div',row);wrap.className='pathBox';
  const input=el('input',wrap);input.type='text';input.value=value??'';input.setAttribute('aria-label',label);
  button(wrap,'Browse…',()=>action('Choose a location in Windows…',async()=>{
   const path=await api(kind);
   if(path)input.value=path
  })).setAttribute('aria-label','Browse for '+label);
  if(remove)button(wrap,'×',()=>wrap.remove()).setAttribute('aria-label','Remove reference folder');
  return input
 }
 function show(group){
  current=group;
  for(const b of nav.children)b.setAttribute('aria-pressed',String(b.dataset.group===group));
  for(const section of body.children)section.hidden=section.dataset.group!==group;
  body.scrollTop=0;status.textContent=''
 }
 function render(value){
  controls.clear();body.replaceChildren();nav.replaceChildren();
  for(const [group,title,description,fields] of groups){
   button(nav,title,()=>show(group)).dataset.group=group;
   const section=el('section',body);section.dataset.group=group;
   el('h3',section,title);el('p',section,description);
   for(const [key,label,type='bool',hint] of fields){
    const [part,field]=key.split('.'),initial=value[part][field];
    const row=el('div',section);row.className='prefRow';
    const caption=el('label',row,label);
    let input;
    if(type==='list'){
     const list=el('div',row);row.classList.add('prefPath');
     const add=v=>pathBox(list,'folder',v,'Reference folder',true);
     initial.forEach(add);
     button(row,'+ Add folder',()=>add('').focus());
     controls.set(key,{group,get:()=>[...list.querySelectorAll('input')].map(n=>n.value.trim()).filter(Boolean)})
    }else{
     if(type==='bool'){input=el('input',row);input.type='checkbox';input.checked=initial}
     else if(Array.isArray(type)){
      input=el('input',row);input.type='number';input.required=true;
      [input.min,input.max]=type;input.value=initial;input.title=type.join(' – ')
     }else if(typeof type==='object'){
      input=el('select',row);for(const [v,text] of Object.entries(type))input.add(new Option(text,v));input.value=initial
     }else{
      row.classList.add('prefPath');input=pathBox(row,type,initial,label);
      input.required=field!=='cuda_libraries';if(!input.required)input.placeholder='Automatic'
     }
     input.id='pref-'+part+'-'+field;caption.htmlFor=input.id;
     controls.set(key,{group,input,get:()=>type==='bool'?input.checked:Array.isArray(type)?input.valueAsNumber:input.value.trim()||null})
    }
    if(hint)el('small',row,hint);
    if(key==='separation.engine'){
     const h=lowkeyConfig.hardware;
     if(!h.driver||!h.addon||!h.cuda)el('small',row,'CPU is active until all NVIDIA components are detected. See About for details.')
    }
    if(key==='paths.decoder'){
     const info=el('small',row,lowkeyConfig.hardware.decoder?'Decoder detected.':'Decoder not detected at the saved location.');
     const install=button(row,'Install audio decoder',()=>{
      if(!confirm('Download vgmstream r2168 from GitHub, verify the checksum and install it in the LowKey folder now? The installation will remain if you cancel Settings.'))return;
      action('Installing decoder…',async()=>{
       await api('install-decoder');input.value=defaults.paths.decoder;install.hidden=true;
       info.textContent='Installed. Save changes to use this decoder.'
      })
     });
     install.hidden=lowkeyConfig.hardware.decoder
    }
   }
   if(['rocksmith','audio','files'].includes(group))el('small',section,'Relative paths start in '+base+' unless noted.')
  }
  show(current||'practice')
 }
 function collect(validate){
  const result=structuredClone(original);
  for(const [key,{input,get,group}] of controls){
   const [part,field]=key.split('.');
   if(validate&&input&&(!input.checkValidity()||(input.required&&input.type==='text'&&!input.value.trim()))){
    show(group);input.focus();input.reportValidity();status.textContent='Check the highlighted setting.';return null
   }
   result[part][field]=get()
  }
  return result
 }
 $('preferencesBtn').onclick=()=>action('Reading settings…',async()=>{
  const data=await api('read');original=data.value;defaults=data.defaults;base=data.base;
  render(original);dlg.showModal()
 });
 $('prefsReset').onclick=()=>{
  const result=collect(false);
  for(const [key,{group}] of controls)if(group===current){
   const [part,field]=key.split('.');result[part][field]=defaults[part][field]
  }
  render(result);status.textContent='Defaults restored for this section. Save to apply.'
 };
 $('prefsCancel').onclick=$('prefsClose').onclick=()=>dlg.close();
 dlg.oncancel=e=>{if(busy)e.preventDefault()};
 $('prefsSave').onclick=()=>{
  const value=collect(true);if(!value)return;
  action('Saving…',async()=>{
   await api('save',{original,value});
   location.reload()
  })
 };
})();
