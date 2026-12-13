import { mountActivity } from './activity.js';
import { mountDiagnostics } from './diagnostics.js';
import { mountUpdateSettings, startUpdateCheck } from './updater.js';
import { mountUsb } from './usb.js';
import { mountExternalVerify } from './external.js';
import { mountLibrary } from './library.js';
import { mountDownloads } from './downloads.js';
import { mountBrowser } from './browser.js';
const pages = ['Browse','Downloads','Verify','Media Tools','Settings'];
const nav = document.querySelector('nav');
const content = document.querySelector('#content');
const themes = ['kia','hyundai_light','hyundai_dark','genesis'];
let theme = localStorage.getItem('appearance');
if (!themes.includes(theme)) theme = 'kia';
document.documentElement.dataset.theme = theme;
let browseView=null;let currentPage=null;let browseScroll=0;let mediaView=null;let mediaScroll=0;let mediaController=null;
let pageAnimation=null;
const scrollPositions=new Map();
let settingsDraft=null;
let settingsMessage='';
let settingsRevision=0;
function restoreScroll(page,view){
 if(currentPage===page && content.contains(view))content.scrollTop=scrollPositions.get(page)||0;
}
function animatePage(previous,page) {
 pageAnimation?.cancel();
 pageAnimation=null;
 if(!previous || window.matchMedia('(prefers-reduced-motion: reduce)').matches || !content.animate)return;
 const offset=pages.indexOf(page)>pages.indexOf(previous)?8:-8;
 // Animate the viewport without remounting cached controls or delaying navigation.
 pageAnimation=content.animate(
  [{opacity:0.65,transform:'translateX('+offset+'px)'},{opacity:1,transform:'translateX(0)'}],
  {duration:160,easing:'cubic-bezier(0.2,0,0,1)'}
 );
}
window.matchMedia('(prefers-reduced-motion: reduce)').addEventListener('change',event=>{
 if(event.matches){pageAnimation?.cancel();pageAnimation=null;}
});
function show(page,packageSelection=null) {
 if(!pages.includes(page))return;
 if(currentPage===page){if(page==='Media Tools'&&packageSelection!==null)mediaController?.refreshPackages(packageSelection);return;}
 if(currentPage)scrollPositions.set(currentPage,content.scrollTop);
 if(currentPage==='Media Tools'){mediaScroll=content.scrollTop;mediaView=document.createDocumentFragment();while(content.firstChild)mediaView.append(content.firstChild);}
 if(currentPage==='Browse'){browseScroll=content.scrollTop;browseView=document.createDocumentFragment();while(content.firstChild)browseView.append(content.firstChild)}
 const previous=currentPage;
 currentPage=page;
 animatePage(previous,page);
 for (const button of nav.querySelectorAll(':scope > button')) {
  if(button.textContent===page)button.setAttribute('aria-current','page');
  else button.removeAttribute('aria-current');
 }
 content.replaceChildren();content.scrollTop=0;
 if(page==='Browse'&&browseView){content.append(browseView);browseView=null;content.scrollTop=browseScroll;return}
 if(page==='Media Tools'&&mediaView){content.append(mediaView);mediaView=null;content.scrollTop=mediaScroll;mediaController?.refreshPackages(packageSelection);return;}
 const title = document.createElement('h1'); title.textContent = page === 'Browse' ? 'Firmware browser' : page; content.append(title);
 if (page === 'Browse') {
   mountBrowser(content); return;
 } else if (page === 'Downloads') {
   mountDownloads(content,show,()=>restoreScroll(page,title)); return;
 } else if (page === 'Verify') {
   mountExternalVerify(content); mountLibrary(content,true,show).then(()=>restoreScroll(page,title)); return;
 } else if (page === 'Media Tools') {
   mediaController=mountUsb(content,packageSelection); return;
 } else if (page === 'Settings') {
   const label=document.createElement('label'); label.textContent='Application appearance';
   const select=document.createElement('select');
   for(const [i,name] of ['Kia','Hyundai Light','Hyundai Dark','Genesis'].entries()) select.add(new Option(name,themes[i]));
   select.value=theme; select.onchange=()=>{theme=select.value; document.documentElement.dataset.theme=theme; localStorage.setItem('appearance',theme)};
   label.append(select); content.append(label);
   const section=document.createElement('section');section.className='firmware-item';content.append(section);
   const heading=document.createElement('h2');heading.textContent='Firmware storage';
   const path=document.createElement('input');path.type='text';path.placeholder='Absolute folder path';path.setAttribute('aria-label','Firmware storage folder');
   const status=document.createElement('p');status.setAttribute('role','status');
   const save=document.createElement('button');save.textContent='Save location';
   const reset=document.createElement('button');reset.textContent='Restore default';
   const invoke=window.__TAURI__?.core?.invoke;
   path.value=settingsDraft??'';status.textContent=settingsMessage;
   path.oninput=()=>{settingsRevision++;settingsDraft=path.value};
   const initialRevision=settingsRevision;
   if(invoke&&settingsDraft===null)invoke('storage_current').then(v=>{if(settingsRevision===initialRevision&&settingsDraft===null)path.value=v}).catch(e=>{if(content.contains(path))status.textContent=String(e)});
   const change=async location=>{const rev=++settingsRevision;try{const v=await invoke('storage_set',{location});if(rev!==settingsRevision)return;settingsDraft=v;settingsMessage='Saved for next launch. Existing files will not move. Queued downloads retain their original storage location.';path.value=v;status.textContent=settingsMessage}catch(e){if(rev===settingsRevision){settingsMessage=String(e);status.textContent=settingsMessage}}};
   save.onclick=()=>change(path.value);reset.onclick=()=>change(null);
   const browse=document.createElement('button');browse.textContent='Browse…';browse.onclick=async()=>{try{const selected=await invoke('choose_folder');if(selected!==null){settingsRevision++;settingsDraft=selected;path.value=selected}}catch(e){status.textContent=String(e)}};
   path.className='storage-path';const actions=document.createElement('div');actions.className='actions';actions.append(browse,save,reset);section.append(heading,path,actions,status);mountUpdateSettings(content);mountDiagnostics(content);restoreScroll(page,title);return;
 }
 const empty=document.createElement('p'); empty.className='empty'; empty.textContent='Backend connection pending. No live data loaded.'; content.append(empty);
}
for(const page of pages){const button=document.createElement('button');button.textContent=page;button.onclick=()=>show(page);nav.append(button)}
show('Browse');
mountActivity(show);
startUpdateCheck();

for(const link of document.querySelectorAll('[data-resource]'))link.onclick=async()=>{const status=document.querySelector('#footer-status');try{await window.__TAURI__.core.invoke('open_resource',{resource:link.dataset.resource});status.textContent=''}catch(e){status.textContent=String(e)}};

const windowAction=action=>window.__TAURI__.core.invoke('window_action',{action}).catch(e=>{document.querySelector('#footer-status').textContent=String(e)});
for(const button of document.querySelectorAll('[data-window]'))button.onclick=()=>windowAction(button.dataset.window);
document.querySelector('#drag-region').onmousedown=e=>{if(e.button===0)windowAction('drag')};

window.__TAURI__.core.invoke("app_version").then(version=>{document.querySelector("#title-version").textContent=" • "+version;document.title="NUDL GUI • "+version;}).catch(console.error);
