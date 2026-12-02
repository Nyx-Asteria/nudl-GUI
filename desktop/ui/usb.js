export async function mountUsb(content){
 const make=(tag,text)=>{const e=document.createElement(tag);e.textContent=text;return e};
 const panel=make('section','');panel.className='firmware-item';content.append(panel);
 const select=document.createElement('select'),choose=make('button','Choose empty USB folder'),path=make('p','No destination selected'),start=make('button','Copy and verify'),status=make('p',''),bar=document.createElement('progress');
 start.disabled=true;bar.hidden=true;status.setAttribute('role','status');let dest=null;
 panel.append(make('p','Select firmware and an empty destination. Existing files will never be overwritten.'),select,choose,path,start,bar,status);
 try{
 const invoke=window.__TAURI__.core.invoke,entries=await invoke('library_list');
 for(const [i,e] of entries.entries())select.add(new Option(e.package.name+' · '+e.package.versions.join(' · '),String(i)));
 choose.onclick=async()=>{try{const p=await invoke('choose_folder');if(p!==null){dest=p;path.textContent=p;start.disabled=!entries.length}}catch(e){status.textContent=String(e)}};
 start.onclick=async()=>{if(!dest||!entries.length)return;start.disabled=choose.disabled=select.disabled=true;bar.hidden=false;bar.removeAttribute('value');status.textContent='Verifying source…';
 try{const channel=new window.__TAURI__.core.Channel();channel.onmessage=p=>{bar.max=p.total||1;bar.value=p.done;status.textContent=p.done===p.total?'Verifying destination…':'Copying firmware · '+Math.floor(100*p.done/(p.total||1))+'%'};
 await invoke('usb_export',{package:entries[Number(select.value)].package,destination:dest,progress:channel});status.textContent='Copy and verification passed';
 }catch(e){status.textContent=String(e)+' — partial files may remain.'}finally{start.disabled=choose.disabled=select.disabled=false;bar.hidden=true}};
 }catch(e){status.textContent=String(e)}
}
