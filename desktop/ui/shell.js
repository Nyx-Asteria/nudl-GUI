import { mountBrowser, invalidateBrowser } from './browser.js';
const pages = ['Browse','Downloads','Library','Verify','USB Tools','Settings'];
const nav = document.querySelector('nav');
const content = document.querySelector('#content');
const themes = ['kia','hyundai_light','hyundai_dark'];
let theme = localStorage.getItem('appearance');
if (!themes.includes(theme)) theme = 'kia';
document.documentElement.dataset.theme = theme;
function show(page) {
 invalidateBrowser();
 for (const button of nav.children) button.setAttribute('aria-current', button.textContent === page ? 'page' : 'false');
 content.replaceChildren();
 const title = document.createElement('h1'); title.textContent = page === 'Browse' ? 'Firmware browser' : page; content.append(title);
 if (page === 'Browse') {
   mountBrowser(content); return;
 } else if (page === 'Downloads') {
   const list=document.createElement('div');content.append(list);
   const refresh=async()=>{try{const invoke=window.__TAURI__.core.invoke;const jobs=await invoke('queue_list');list.replaceChildren();if(!jobs.length)list.textContent='No queued firmware';for(const job of jobs){const item=document.createElement('div');item.className='firmware-item';const title=document.createElement('strong');title.textContent=job.package.name;const detail=document.createElement('p');detail.textContent=job.package.versions.join(' · ')+' — '+job.status;const remove=document.createElement('button');remove.textContent='Remove';remove.disabled=job.status==='running';remove.onclick=async()=>{try{await invoke('queue_remove',{id:job.id});await refresh()}catch(e){detail.textContent=String(e)}};item.append(title,detail,remove);list.append(item)}}catch(e){list.textContent=String(e)}};
   const note=document.createElement('p');note.textContent='Queue staging only — transfer worker integration pending.';content.append(note);refresh();return;
 } else if (page === 'Settings') {
   const label=document.createElement('label'); label.textContent='Application appearance';
   const select=document.createElement('select');
   for(const [i,name] of ['Kia','Hyundai Light','Hyundai Dark'].entries()) select.add(new Option(name,themes[i]));
   select.value=theme; select.onchange=()=>{theme=select.value; document.documentElement.dataset.theme=theme; localStorage.setItem('appearance',theme)};
   label.append(select); content.append(label); return;
 }
 const empty=document.createElement('p'); empty.className='empty'; empty.textContent='Backend connection pending. No live data loaded.'; content.append(empty);
}
for(const page of pages){const button=document.createElement('button');button.textContent=page;button.onclick=()=>show(page);nav.append(button)}
show('Browse');
