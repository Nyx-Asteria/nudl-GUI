export function mountDownloads(content) {
 const make=(tag,text)=>{const e=document.createElement(tag);if(text!==undefined)e.textContent=text;return e};
 const list=make('div'), status=make('p');status.setAttribute('role','status');content.append(status,list);
 const invoke=window.__TAURI__?.core?.invoke;
 if(!invoke){status.textContent='Native application required';return}
 const samples=new Map();let busy=false;let timer;
 const bytes=n=>{if(n>=1073741824)return (n/1073741824).toFixed(2)+' GiB';return (n/1048576).toFixed(1)+' MiB'};
 const eta=n=>Number.isFinite(n)?Math.ceil(n/60)+' min':'—';
 async function refresh(){
   if(!content.contains(list)){clearInterval(timer);return}
   if(busy)return;busy=true;
   try{
     const jobs=await invoke('queue_list');if(!content.contains(list))return;
     const active=jobs.some(j=>j.status==='running');
     list.replaceChildren();if(!jobs.length)list.append(make('p','No queued firmware'));
     for(const job of jobs){
       const item=make('section');item.className='firmware-item';
       item.append(make('strong',job.package.brand+' · '+job.package.name),make('p',job.package.versions.join(' · ')),make('p',job.status));
       if(job.status==='running'){
         const p=job.progress,phase=p.phase||'Preparing';item.append(make('p',phase));
         const bar=make('progress');bar.max=p.total||1;if(p.total)bar.value=Math.min(p.done,p.total);item.append(bar);
         let rate=0;const now=performance.now(),prev=samples.get(job.id);
         if(prev&&prev.phase===phase&&now>prev.time&&p.done>=prev.done)rate=(p.done-prev.done)*1000/(now-prev.time);
         samples.set(job.id,{phase,time:now,done:p.done});
         item.append(make('p',bytes(p.done)+(p.total?' / '+bytes(p.total):'')+(phase==='download'&&rate>0?' · '+bytes(rate)+'/s · ETA '+eta((p.total-p.done)/rate):'')));
       }else samples.delete(job.id);
       if(job.error)item.append(make('p',job.error));
       if(job.status==='queued'){
         const start=make('button','Start download');start.disabled=active;
         start.onclick=async()=>{start.disabled=true;try{await invoke('queue_start',{id:job.id})}catch(e){status.textContent=String(e)}finally{refresh()}};item.append(start);
       }
       if(job.status!=='running'){
         const remove=make('button','Remove from queue');remove.onclick=async()=>{try{await invoke('queue_remove',{id:job.id});refresh()}catch(e){status.textContent=String(e)}};item.append(remove);
       }
       list.append(item);
     }
   }catch(e){status.textContent=String(e)}finally{busy=false}
 }
 timer=setInterval(refresh,1000);refresh();
}
