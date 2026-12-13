// Application-wide operation activity; independent of page mounts.
const activities = new Map();
let navigate;
let host;
let polling = false;
const rows = new Map();
let frame = null;
function render() {
 if (!host) return;
 host.hidden = activities.size === 0;
 for (const [key,row] of rows) {
  if (!activities.has(key)) { row.button.remove(); rows.delete(key); }
 }
 for (const [key,item] of activities) {
  let row=rows.get(key);
  if (!row) {
   const button=document.createElement('button');
   button.type='button';button.className='activity-item';
   const label=document.createElement('span');
   const percent=document.createElement('span');percent.className='activity-percent';
   const bar=document.createElement('progress');
   button.append(label,percent,bar);
   button.onclick=()=>{const current=activities.get(key);if(current){if(current.open)current.open();else navigate(current.page);}};
   row={button,label,percent,bar};rows.set(key,row);host.append(button);
  }
  const {button,label,percent,bar}=row;
  const known=Number.isFinite(item.total)&&item.total>0;
  const done=Math.max(0,Math.min(Number.isFinite(item.done)?item.done:0,known?item.total:0));
  const short=item.shortLabel??(item.page==='Downloads'?(item.label.startsWith('Verifying')?'Verifying':item.label.startsWith('Postprocessing')?'Extracting':item.label.startsWith('Processing')?'Queued work':'Downloading'):item.page==='Verify'?'Verifying':item.label.startsWith('Copying')?'Copying firmware':item.label.startsWith('Waiting')?'Formatting':item.label.startsWith('Verifying')?'Verifying media':'Preparing media');
  const value=known?Math.floor(100*done/item.total)+'%':'…';
  if(label.textContent!==short)label.textContent=short;
  if(percent.textContent!==value)percent.textContent=value;
  button.title=item.label;
  button.setAttribute('aria-label',item.label+(known?' · '+value:'')+' — open '+(item.page||'update details'));
  bar.setAttribute('aria-label',item.label);
  if(known){bar.max=item.total;bar.value=done;}else{bar.removeAttribute('value');}
 }
}
function scheduleRender(){
 if(frame!==null)return;
 frame=requestAnimationFrame(()=>{frame=null;render();});
}
export function setActivity(key,item){activities.set(key,item);scheduleRender();}
export function clearActivity(key){if(activities.delete(key))scheduleRender();}
async function pollQueue() {
 if(polling)return;
 polling=true;
 try {
  const invoke=window.__TAURI__.core.invoke;
  const jobs=await invoke('queue_list');
  const running=jobs.find(j=>j.status==='running');
  if(running){
   const p=running.progress;
   const [label,counter]=p.verifying?['Verifying download',p.verify]:p.download.total>0&&p.download.done>=p.download.total?['Postprocessing download',p.postprocess]:['Downloading firmware',p.download];
   setActivity('queue',{page:'Downloads',label,done:counter.done,total:counter.total});
  } else if(await invoke('queue_active')){
   setActivity('queue',{page:'Downloads',label:'Processing download queue'});
  } else clearActivity('queue');
 }catch(_){ /* Preserve last known state on transient polling failure. */ }
 finally{polling=false;}
}
export function mountActivity(show) {
 navigate=show;
 host=document.createElement('div');
 host.className='activity-strip';
 host.setAttribute('aria-label','Active operations');
 host.hidden=true;
 document.querySelector('nav').append(host);
 if(window.__TAURI__?.core?.invoke){void pollQueue();setInterval(pollQueue,1000);}
 render();
}
