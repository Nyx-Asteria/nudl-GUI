import { setActivity, clearActivity } from './activity.js';
let externalPanel=null;

export function mountExternalVerify(content){
 if(externalPanel){content.append(externalPanel);return;}
 const make=(tag,text)=>{const e=document.createElement(tag);e.textContent=text;return e};
 const panel=make('section','');panel.className='firmware-item';
 const path=make('p','No folder selected'),status=make('p',''),choose=make('button','Choose external firmware folder'),verify=make('button','Verify folder'),bar=document.createElement('progress');
 verify.disabled=true;bar.hidden=true;status.setAttribute('role','status');let selected=null;
 const invoke=window.__TAURI__?.core?.invoke;
 choose.onclick=async()=>{try{const value=await invoke('choose_folder');if(value!==null){selected=value;path.textContent=value;verify.disabled=false;status.textContent=''}}catch(e){status.textContent=String(e)}};
 verify.onclick=async()=>{choose.disabled=true;verify.disabled=true;bar.hidden=false;bar.removeAttribute('value');status.textContent='Verifying…';let total=0,done=0;setActivity('external',{page:'Verify',label:'Verifying external firmware'});
 try{const channel=new window.__TAURI__.core.Channel();channel.onmessage=e=>{if(e.kind==='verify_total'){total=e.bytes;done=0}if(e.kind==='verify_delta')done+=e.bytes;setActivity('external',{page:'Verify',label:'Verifying external firmware',done,total});if(total>0){bar.max=total;bar.value=Math.min(done,total);status.textContent='Verifying · '+Math.floor(100*done/total)+'%'}};
 await invoke('external_verify',{directory:selected,progress:channel});status.textContent='Verification passed';
 }catch(e){status.textContent='Verification failed: '+String(e)}finally{clearActivity('external');choose.disabled=false;verify.disabled=false;bar.hidden=true}};
 panel.append(make('h2','External firmware'),path,choose,verify,bar,status);externalPanel=panel;content.append(panel);
}
