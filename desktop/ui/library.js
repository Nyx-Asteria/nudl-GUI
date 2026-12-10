import { setActivity, clearActivity } from './activity.js';
// Retain running verification rows even when the page is unmounted.
const running = new Map();
const results = new Map();
const keyFor = e => JSON.stringify([e.path,e.package]);

export async function mountLibrary(content, verifyOnly=false,show=()=>{}){
 const make=(tag,text)=>{const e=document.createElement(tag);e.textContent=text;return e};
 const list=make('div','Loading local firmware…');content.append(list);
 try{
  const entries=(await window.__TAURI__.core.invoke('library_list')).filter(e=>e.complete);
  if(!content.contains(list))return;
  list.replaceChildren();
  if(!entries.length)list.append(make('p','No managed firmware packages found.'));
  for(const e of entries){
   const key=keyFor(e);
   if(running.has(key)){list.append(running.get(key));continue;}
   const item=make('section','');item.className='firmware-item';
   item.append(make('strong',e.package.brand+' · '+e.package.name),make('p',e.package.versions.join(' · ')),make('p',e.verified?'Previously verified':'Ready to verify'),make('p',e.path));
   const button=make('button','Verify firmware');
   const media=make('button','Open Media Tools');media.hidden=e.media_type==='DVD';media.onclick=()=>show('Media Tools',e.package);
   const result=make('p','');result.setAttribute('role','status');
   const bar=document.createElement('progress');bar.hidden=true;bar.style.width='100%';
   const previous=results.get(key);
   if(previous && previous.verified===e.verified)result.textContent=previous.message;
   button.onclick=async()=>{
    if(running.has(key))return;
    running.set(key,item);
    button.disabled=true;media.hidden=true;bar.hidden=false;bar.removeAttribute('value');result.textContent='Verifying…';
    let total=0,done=0;
    const activityKey='library:'+key;
    setActivity(activityKey,{page:'Verify',label:'Verifying '+e.package.name});
    try{
     const channel=new window.__TAURI__.core.Channel();
     channel.onmessage=event=>{
      if(event.kind==='verify_total'){total=event.bytes;done=0;}
      if(event.kind==='verify_delta')done+=event.bytes;
      setActivity(activityKey,{page:'Verify',label:'Verifying '+e.package.name,done,total});
      if(total>0){bar.max=total;bar.value=Math.min(done,total);result.textContent='Verifying · '+Math.floor(100*done/total)+'%';}
     };
     await window.__TAURI__.core.invoke('library_verify',{package:e.package,progress:channel});
     result.textContent='Verification passed';item.children[2].textContent='Previously verified';
    }catch(err){result.textContent='Verification failed: '+String(err);item.children[2].textContent='Verification status needs refresh';}
    finally{clearActivity(activityKey);running.delete(key);results.set(key,{message:result.textContent,verified:result.textContent==='Verification passed'});button.disabled=false;media.hidden=e.media_type==='DVD';bar.hidden=true;}
   };
   const actions=make('div','');actions.className='actions';actions.append(button,media);item.append(actions,bar,result);list.append(item);
  }
  for(const [key,item] of running){if(!entries.some(e=>keyFor(e)===key))list.append(item);}
 }catch(e){list.textContent=String(e)}
}
