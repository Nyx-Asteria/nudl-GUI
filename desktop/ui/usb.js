export async function mountUsb(content){
 const make=(tag,text)=>{const e=document.createElement(tag);e.textContent=text;return e};
 const panel=make('section','');panel.className='firmware-item';content.append(panel);
 const select=document.createElement('select'),choose=make('button','Choose empty media folder'),path=make('p','No destination selected'),start=make('button','Copy and verify'),status=make('p',''),bar=document.createElement('progress');
 start.disabled=true;bar.hidden=true;status.setAttribute('role','status');let dest=null;
 const media=document.createElement('select');for(const kind of ['USB','SD'])media.add(new Option(kind,kind));
 const confirm=document.createElement('input');confirm.type='checkbox';const confirmation=make('label','');confirmation.className='checkbox-row';confirmation.append(confirm,document.createTextNode('I checked the required media type and filesystem for this vehicle.'));
 const ready=()=>{start.disabled=!dest||!select.options.length||!confirm.checked};confirm.onchange=ready;media.onchange=()=>{confirm.checked=false;ready()};select.onchange=()=>{confirm.checked=false;ready()};
 panel.append(make('p','Select verified firmware and an empty USB or SD card folder. Windows system folders are allowed; existing files will never be overwritten. Optical disc burning is not supported.'));const selectors=make('div','');selectors.className='actions media-selectors';selectors.append(select,media);panel.append(selectors,choose,path,confirmation,start,bar,status);
 try{
 const invoke=window.__TAURI__.core.invoke,entries=(await invoke('library_list')).filter(e=>e.verified);
 for(const [i,e] of entries.entries())select.add(new Option(e.package.name+' · '+e.package.versions.join(' · ')+' · '+(e.media_type||'Media unknown'),String(i)));
 const recommend=()=>{const kind=entries[Number(select.value)]?.media_type;if(kind==='SD'||kind==='USB')media.value=kind;confirm.checked=false;ready();};select.onchange=recommend;recommend();
 choose.onclick=async()=>{try{const p=await invoke('choose_folder');if(p!==null){dest=p;path.textContent=p;confirm.checked=false;ready()}}catch(e){status.textContent=String(e)}};
 start.onclick=async()=>{if(!dest||!entries.length||!confirm.checked)return;start.disabled=choose.disabled=select.disabled=media.disabled=confirm.disabled=true;bar.hidden=false;bar.removeAttribute('value');status.textContent='Verifying source…';
 try{const channel=new window.__TAURI__.core.Channel();channel.onmessage=p=>{bar.max=p.total||1;bar.value=p.done;status.textContent=p.done===p.total?'Verifying destination…':'Copying firmware · '+Math.floor(100*p.done/(p.total||1))+'%'};
 await invoke('usb_export',{package:entries[Number(select.value)].package,destination:dest,progress:channel});status.textContent='Copy and verification passed';
 }catch(e){status.textContent=String(e)}finally{choose.disabled=select.disabled=media.disabled=confirm.disabled=false;confirm.checked=false;ready();bar.hidden=true}};
 }catch(e){status.textContent=String(e)}
}
