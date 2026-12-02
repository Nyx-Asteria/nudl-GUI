import { mountLibrary } from './library.js';
import { mountDownloads } from './downloads.js';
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
   mountDownloads(content); return;
 } else if (page === 'Library') {
   mountLibrary(content); return;
 } else if (page === 'Verify') {
   mountLibrary(content,true); return;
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
