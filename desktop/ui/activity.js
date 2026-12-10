// Application-wide firmware activity; independent of page mounts.
const activities = new Map();
let navigate;
let host;
let polling = false;
function render() {
 if (!host) return;
 host.replaceChildren();
 host.hidden = activities.size === 0;
 for (const [key, item] of activities) {
  const button = document.createElement('button');
  button.className = 'activity-item';
  const label = document.createElement('span');
  const known = Number.isFinite(item.total) && item.total > 0;
  label.textContent = item.label + (known ? ' · ' + Math.floor(100 * Math.min(item.done || 0,item.total)/item.total) + '%' : '');
  const bar = document.createElement('progress');
  bar.setAttribute('aria-label',item.label);
  if (known) { bar.max=item.total;bar.value=Math.min(item.done || 0,item.total); }
  button.append(label,bar);
  button.onclick=()=>navigate(item.page);
  host.append(button);
 }
}
export function setActivity(key,item) { activities.set(key,item);render(); }
export function clearActivity(key) { if(activities.delete(key))render(); }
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
 host.setAttribute('aria-label','Active firmware operations');
 host.hidden=true;
 document.querySelector('footer').prepend(host);
 if(window.__TAURI__?.core?.invoke){void pollQueue();setInterval(pollQueue,1000);}
 render();
}
