(() => {
 const h=lowkeyConfig.hardware, gpu=h.driver&&h.cuda&&h.addon;
 function checks(id){
  const list=$(id);
  list.className='checks';
  const add=(ok,text)=>{
   const row=document.createElement('div');
   row.className=ok?'ok':'';
   row.textContent=(ok?'✓ ':'• ')+text;
   list.append(row);
  };
  add(h.model&&h.directml, h.model&&h.directml?'CPU model and DirectML installed':'Missing '+[!h.model&&'CPU model',!h.directml&&'DirectML'].filter(Boolean).join(' and ')+'. Reinstall LowKey.');
  const missing=[!h.driver&&'NVIDIA driver',!h.addon&&'CUDA add-on',!h.cuda&&'CUDA 12 / cuDNN 8'].filter(Boolean);
  add(gpu,gpu?'NVIDIA components detected':'Optional GPU needs '+missing.join(', '));
  add(h.decoder,h.decoder?'Rocksmith decoder detected':'Optional Rocksmith decoder not found');
  if(!h.curl)add(false,'Windows curl is required for album artwork.');
 }
 checks('components');
 if(!gpu){
  for(const select of [engine,$('initialEngine')]){
   const option=select.querySelector('option[value=cuda]');
   option.disabled=true;
   option.textContent='NVIDIA GPU unavailable';
   select.value='cpu';
  }
  const hints=[];
  if(!h.driver)hints.push('Install an NVIDIA driver for a compatible GPU.');
  if(!h.addon)hints.push('Run setup on the NVIDIA PC or extract the matching CUDA add-on next to LowKey.exe.');
  if(!h.cuda)hints.push('Under Settings → Separation, choose the CUDA libraries folder containing cublas64_12.dll and cudnn64_8.dll.');
  for(const parent of ['components','setupChecks']){
   const help=document.createElement('small');
   help.textContent=hints.join(' ')+' Save settings or restart after installing components.';
   $(parent).after(help);
  }
 }
 $('buildVersion').textContent='Version '+lowkeyConfig.version+' · Windows x64';
 $('aboutBtn').onclick=()=>$('aboutDialog').showModal();
 $('closeAbout').onclick=()=>$('aboutDialog').close();
 $('checkUpdate').onclick=async()=>{
  const status=$('upgradeStatus'), link=$('releaseLink'), button=$('checkUpdate');
  button.disabled=true; link.hidden=true; status.textContent='Checking GitHub…';
  try {
   const response=await fetch('https://api.github.com/repos/viperx77/LowKey/releases/latest',
    {credentials:'omit',referrerPolicy:'no-referrer',cache:'no-store',signal:AbortSignal.timeout(10000)});
   if(response.status===404){status.textContent='No public stable release found yet.';return}
   if(!response.ok)throw Error();
   const release=await response.json();
   if(release.draft||release.prerelease||!/^v\d{1,9}\.\d{1,9}\.\d{1,9}$/.test(release.tag_name))throw Error();
   const version=release.tag_name.slice(1).split('.').map(Number);
   const local=lowkeyConfig.version.split('-')[0].split('.').map(Number);
   const diff=version.map((n,i)=>n-local[i]).find(n=>n!==0);
   const newer=diff===undefined?lowkeyConfig.version.includes('-'):diff>0;
   status.textContent=newer?'LowKey '+release.tag_name+' is available.':'You’re up to date. Latest stable release is '+release.tag_name+'.';
   link.hidden=!newer;
  } catch {
   status.textContent='Could not check GitHub. Check your connection or try again later.';
   link.hidden=false;
  } finally {button.disabled=false}
 };
 if(!lowkeyConfig.firstRun)return;
 const wizard=$('wizard'), next=$('setupNext'), back=$('setupBack');
 let last=false;
 $('initialEngine').value=gpu?'cuda':'cpu';
 $('initialArt').checked=lowkeyConfig.imports.find_album_art&&h.curl;
 function step(second){
  last=second;
  $('deviceStep').hidden=second; $('practiceStep').hidden=!second;
  $('stepNumber').textContent='SETUP  ·  '+(second?'2':'1')+' / 2';
  $('setupHeading').textContent=second?'Make it yours':'Welcome to LowKey';
  back.textContent=second?'Back':'Skip for now';
  next.textContent=second?'Start practicing':'Next';
  $('setupHeading').focus();
 }
 checks('setupChecks');
 back.onclick=()=>last?step(false):wizard.close();
 next.onclick=async()=>{
  if(!last){step(true);return}
  back.disabled=next.disabled=true;
  wizard.oncancel=e=>e.preventDefault();
  try {
   await post('/first-run','',JSON.stringify({
    engine:$('initialEngine').value, view:$('initialView').value,
    metronome:$('initialClick').checked,count_in:$('initialCount').checked,
    find_album_art:$('initialArt').checked
   }));
   location.reload();
  } catch(e) {
   $('setupError').textContent=e.message;
   back.disabled=next.disabled=false;
   wizard.oncancel=null;
  }
 };
 wizard.showModal();step(false);
})();
