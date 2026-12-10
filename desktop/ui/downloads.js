export function mountDownloads(content,show,onFirstRender=()=>{}) {
 const make=(tag,text)=>{const e=document.createElement(tag);if(text!==undefined)e.textContent=text;return e};
 const list=make('div'), status=make('p');status.setAttribute('role','status');content.append(status,list);
 const invoke=window.__TAURI__?.core?.invoke;
 if(!invoke){status.textContent='Native application required';return}
 const run=make('button','Start queued downloads');content.insertBefore(run,list);
 run.onclick=async()=>{run.disabled=true;try{await invoke('queue_run')}catch(e){status.textContent=String(e)}finally{refresh()}};
 const stop=make('button','Stop after current package');stop.disabled=true;content.insertBefore(stop,list);
 stop.onclick=async()=>{stop.disabled=true;try{await invoke('queue_stop_after_current');refresh()}catch(e){status.textContent=String(e)}};
 const pause=make('button','Pause active download');pause.disabled=true;
 pause.onclick=async()=>{pause.disabled=true;try{await invoke('queue_pause');refresh()}catch(e){status.textContent=String(e)}};
 const archive=make('section');content.append(archive);const samples=new Map();let busy=false;let timer;let firstRender=true;
 const bytes=n=>{if(n>=1073741824)return (n/1073741824).toFixed(2)+' GiB';return (n/1048576).toFixed(1)+' MiB'};
 const eta=n=>Number.isFinite(n)?Math.ceil(n/60)+' min':'—';
 async function refresh(){
   if(!content.contains(list)){clearInterval(timer);return}
   if(busy)return;busy=true;
   try{
     const jobs=await invoke('queue_list');if(!content.contains(list))return;
     const active=await invoke('queue_active')||jobs.some(j=>j.status==='running');
     const stopping=await invoke('queue_stop_pending');stop.disabled=!active||stopping;stop.textContent=stopping?'Stopping after current package…':'Stop after current package';
     const pausing=await invoke('queue_pause_pending');if(!content.contains(list))return;pause.disabled=pausing||!jobs.some(j=>j.status==='running'&&!j.progress.verifying);pause.textContent=pausing?'Pausing — waiting for workers…':'Pause active download';
     run.disabled=active||!jobs.some(j=>j.status==='queued'&&j.root);
     const scroll=content.scrollTop;
     list.replaceChildren();if(!jobs.length)list.append(make('p','No queued firmware'));
     for(const job of jobs){
       const item=make('section');item.className='firmware-item';
       item.append(make('strong',job.package.brand+' · '+job.package.name),make('p',job.package.versions.join(' · ')),make('p',job.status));
       if(job.status==='running'){
         const p=job.progress,now=performance.now(),prev=samples.get(job.id);
         const rate=prev&&now>prev.time&&p.download.done>=prev.done?(p.download.done-prev.done)*1000/(now-prev.time):0;
         samples.set(job.id,{time:now,done:p.download.done});
         for(const [label,c] of [['Downloading',p.download],['Postprocessing',p.postprocess],...(p.verifying?[['Verifying',p.verify]]:[])]){
           item.append(make('p',label));const bar=make('progress');bar.max=c.total||1;if(c.total)bar.value=Math.min(c.done,c.total);item.append(bar);
           const speed=label==='Downloading'&&rate>0&&c.total>c.done?' · '+bytes(rate)+'/s · ETA '+eta((c.total-c.done)/rate):'';
           item.append(make('p',bytes(c.done)+(c.total?' / '+bytes(c.total):'')+speed));
         }
       }else samples.delete(job.id);
       if(job.root)item.append(make('p','Storage: '+job.root));
       if(job.error)item.append(make('p',job.error));
       const actions=make('div');actions.className='actions';
       if(job.status==='running'){actions.append(pause)}
       if(job.status==='queued'||job.status==='failed'||job.status==='paused'){
         const start=make('button',job.status==='paused'?'Resume download':job.status==='failed'?'Retry / resume':'Start download');start.disabled=active;
         start.onclick=async()=>{start.disabled=true;try{await invoke('queue_start',{id:job.id})}catch(e){status.textContent=String(e)}finally{refresh()}};actions.append(start);
       }
       if(job.status!=='running'){
         const remove=make('button','Remove from queue');remove.onclick=async()=>{try{await invoke('queue_remove',{id:job.id});refresh()}catch(e){status.textContent=String(e)}};actions.append(remove);
       }
       if(job.status==='completed'&&job.media_type!=='DVD'){const media=make('button','Media Tools');media.onclick=()=>show('Media Tools',job.package);actions.append(media)}
       item.append(actions);list.append(item);
     }
     const entries=await invoke('library_list');if(!content.contains(list))return;archive.replaceChildren(make('h2','Local firmware'));for(const e of entries.filter(e=>e.complete&&!jobs.some(j=>j.status==='completed'&&JSON.stringify(j.package)===JSON.stringify(e.package)))){const item=make('section');item.className='firmware-item';item.append(make('strong',e.package.name),make('p',e.package.versions.join(' · ')),make('p',e.verified?'Previously verified':'Download complete'),make('p',e.path));if(e.media_type!=='DVD'){const media=make('button','Media Tools');media.onclick=()=>show('Media Tools',e.package);item.append(media);}archive.append(item)}
     if(firstRender){firstRender=false;onFirstRender();}else content.scrollTop=scroll;
   }catch(e){status.textContent=String(e)}finally{busy=false}
 }
 timer=setInterval(refresh,1000);refresh();
}
