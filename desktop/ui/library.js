export async function mountLibrary(content, verifyOnly=false){
 const make=(tag,text)=>{const e=document.createElement(tag);e.textContent=text;return e};
 const list=make('div','Loading local firmware…');content.append(list);
 try{
  const entries=await window.__TAURI__.core.invoke('library_list');
  if(!content.contains(list))return;
  list.replaceChildren();
  if(!entries.length)list.append(make('p','No managed firmware packages found.'));
  for(const e of entries){
   const item=make('section','');item.className='firmware-item';
   item.append(make('strong',e.package.brand+' · '+e.package.name),make('p',e.package.versions.join(' · ')),make('p',e.verified?'Previously verified':'Incomplete / not verified'),make('p',e.path));
   const button=make('button','Verify firmware');
   const result=make('p','');result.setAttribute('role','status');
   const bar=document.createElement('progress');bar.hidden=true;bar.style.width='100%';
   button.onclick=async()=>{
    button.disabled=true;bar.hidden=false;bar.removeAttribute('value');result.textContent='Verifying…';
    let total=0,done=0;
    try{
     const channel=new window.__TAURI__.core.Channel();
     channel.onmessage=event=>{
      if(event.kind==='verify_total'){total=event.bytes;done=0;}
      if(event.kind==='verify_delta')done+=event.bytes;
      if(total>0){bar.max=total;bar.value=Math.min(done,total);result.textContent='Verifying · '+Math.floor(100*done/total)+'%';}
     };
     await window.__TAURI__.core.invoke('library_verify',{package:e.package,progress:channel});
     result.textContent='Verification passed';item.children[2].textContent='Previously verified';
    }catch(err){result.textContent='Verification failed: '+String(err);item.children[2].textContent='Verification status needs refresh';}
    finally{button.disabled=false;bar.hidden=true;}
   };
   item.append(button,bar,result);list.append(item);
  }
 }catch(e){list.textContent=String(e)}
}
