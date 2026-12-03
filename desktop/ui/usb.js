export async function mountUsb(content){
 const make=(tag,text='')=>{const e=document.createElement(tag);e.textContent=text;return e};
 const panel=make('section');panel.className='firmware-item media-panel';content.append(panel);
 const select=make('select'),drive=make('select'),media=make('select'),fs=make('select'),refresh=make('button','Refresh drives'),start=make('button','Prepare USB drive'),status=make('p'),warning=make('p'),details=make('p'),bar=make('progress');
 const label=(text,control)=>{const l=make('label',text);l.append(control);return l};
 const driveLabel=label('Select USB drive',drive);
 for(const kind of ['USB','SD'])media.add(new Option(kind==='USB'?'USB drive':'SD card',kind));
 fs.add(new Option('Select filesystem',''));for(const kind of ['exFAT','FAT32'])fs.add(new Option(kind,kind));
 const row=make('div');row.className='media-drive-row';row.append(driveLabel,refresh);
 const fsLabel=label('Filesystem',fs),fsInfo=make('p');fsInfo.className='media-fs-info';
 warning.className='media-warning';warning.setAttribute('role','note');status.setAttribute('role','status');bar.hidden=true;start.disabled=true;
 panel.append(label('Verified firmware',select),label('Media type',media),row,details,fsLabel,fsInfo,make('p','Quick format · Automatic verification before and after copying'),warning,start,bar,status);
 const dialog=make('dialog'),message=make('p'),cancel=make('button','Cancel'),erase=make('button','Format and prepare');const dialogActions=make('div');dialogActions.className='actions';dialogActions.append(cancel,erase);dialog.append(make('h2','Confirm drive formatting'),message,dialogActions);panel.append(dialog);
 let entries=[],drives=[],busy=false,expected=null,revision=0,pending=null,recommending=false;
 const invoke=window.__TAURI__.core.invoke;
 const selected=()=>drive.value===''?undefined:drives[Number(drive.value)];
 const kind=()=>media.value==='SD'?'SD card':'USB drive';
 const update=()=>{
  const d=selected();driveLabel.firstChild.textContent='Select '+kind();start.textContent='Prepare '+kind();
  const capacityHint=d&&expected==='exFAT'&&media.value==='USB'&&d.capacity<60e9?' · Check manufacturer capacity guidance (many newer systems recommend 64 GB).':'';
  details.textContent=d?d.letter+': · '+(d.label||'Unlabeled')+' · '+(d.capacity/1e9).toFixed(1)+' GB · '+(d.filesystem||'Unknown filesystem')+capacityHint:'No removable drive selected';
  warning.textContent=d?'WARNING: All existing data on '+d.letter+': will be erased.':'Select a removable drive to continue.';
  start.disabled=busy||recommending||!d||!entries.length||!fs.value;
  fsLabel.hidden=!!expected||recommending;fsInfo.hidden=!expected&&!recommending;fsInfo.textContent=recommending?'Determining filesystem…':'Filesystem: '+expected+' (automatic)';fs.disabled=busy||recommending||!!expected;refresh.disabled=busy;select.disabled=media.disabled=drive.disabled=busy;
 };
 const loadDrives=async()=>{busy=true;update();try{drives=await invoke('media_drives');drive.replaceChildren(new Option('Select a removable drive',''));for(const [i,d] of drives.entries())drive.add(new Option(d.letter+': — '+(d.label||'Removable drive')+' ('+(d.capacity/1e9).toFixed(1)+' GB)',String(i)));drive.value='';status.textContent=drives.length?'':'No eligible removable drives detected.';}catch(e){drives=[];drive.replaceChildren();status.textContent=String(e)}finally{busy=false;update()}};
 const recommend=async()=>{const rev=++revision;expected=null;recommending=true;fs.value='';update();const entry=entries[Number(select.value)];if(!entry){recommending=false;update();return;}if(['USB','SD'].includes(entry.media_type))media.value=entry.media_type;try{const result=await invoke('media_filesystem',{package:entry.package});if(rev!==revision)return;expected=result;fs.value=result||'';status.textContent=result?'':'Unknown platform: select the documented filesystem manually.';}catch(e){if(rev!==revision)return;status.textContent=String(e)}recommending=false;update()};
 drive.onchange=media.onchange=fs.onchange=update;select.onchange=recommend;refresh.onclick=loadDrives;
 cancel.onclick=()=>{pending=null;dialog.close()};dialog.oncancel=()=>{pending=null};
 start.onclick=()=>{const d=selected();if(!d||!fs.value||busy||recommending)return;pending={drive:d,package:entries[Number(select.value)].package,filesystem:fs.value,confirmation:'ERASE '+d.letter+':'};message.textContent='Permanently erase all data on '+d.letter+': — '+(d.label||'Unlabeled')+' ('+(d.capacity/1e9).toFixed(1)+' GB), format as '+fs.value+', and copy verified firmware?';dialog.showModal()};
 erase.onclick=async()=>{if(!pending||busy)return;const request=pending;pending=null;dialog.close();busy=true;document.documentElement.dataset.mediaBusy='true';update();bar.hidden=false;bar.removeAttribute('value');status.textContent='Checking media…';try{const channel=new window.__TAURI__.core.Channel();channel.onmessage=p=>{const phases={verifying_source:'Verifying source firmware…',formatting:'Waiting for administrator approval / formatting drive…',copying:'Copying firmware…',verifying_destination:'Verifying destination firmware…',complete:'Preparation complete'};status.textContent=phases[p.phase]||p.phase;if(p.total){bar.max=p.total;bar.value=p.done}else bar.removeAttribute('value')};await invoke('media_prepare',{...request,progress:channel});status.textContent='Preparation complete. Use Windows Safely Remove Hardware before unplugging.';}catch(e){status.textContent=String(e)}finally{busy=false;delete document.documentElement.dataset.mediaBusy;bar.hidden=true;drives=[];drive.replaceChildren();update()}};
 try{entries=(await invoke('library_list')).filter(e=>e.verified&&e.media_type!=='DVD');for(const [i,e] of entries.entries())select.add(new Option(e.package.name+' · '+e.package.versions.join(' · '),String(i)));await loadDrives();await recommend()}catch(e){status.textContent=String(e);update()}
}
