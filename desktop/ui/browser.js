// Live catalog browser; never substitute sample firmware for failed requests.
let generation = 0;
export function invalidateBrowser(){ generation++; }
export function mountBrowser(content) {
 const make=(tag,text)=>{const e=document.createElement(tag); if(text!==undefined)e.textContent=text; return e};
 const fields=make('div'); fields.className='fields';
 const region=make('select'),year=make('select');
 for(const [code,name] of [['','Automatic'],['US','United States'],['CA','Canada'],['EU','Europe'],['BR','Brazil'],['ID','Indonesia'],['IN','India'],['JP','Japan'],['KR','South Korea'],['ME','Middle East'],['NZ','New Zealand'],['RU','Russia'],['SG','Singapore'],['TR','Türkiye']])region.add(new Option(name,code));
 year.add(new Option('All years',''));
 for(const [name,control] of [['Country / Region',region],['Model year',year]]){const label=make('label',name);label.append(control);fields.append(label)}
 const label=make('label','Vehicle'), search=make('input');search.placeholder='Search or select vehicle…';search.autocomplete='off';search.setAttribute('aria-label','Search vehicles');label.append(search);
 const choices=make('div');choices.className='vehicle-options';choices.hidden=true;
 const status=make('p');status.setAttribute('role','status');const results=make('section');const refresh=make('button','Refresh catalog');
 content.append(fields,label,choices,refresh,status,results);
 let cars=[],selected=null;
 const years=car=>[...new Set((car.name.match(/\b(?:19[9][0-9]|20[0-9]{2}|2100)\b/g)||[]))];
 function clear(){selected=null;results.replaceChildren()}
 function renderChoices(){
   choices.replaceChildren();
   const words=search.value.toLowerCase().trim().split(/\s+/);
   const filtered=cars.filter(c=>(!year.value||!years(c).length||years(c).includes(year.value))&&words.every(w=>[c.brand,c.name,c.model,c.id].join(' ').toLowerCase().includes(w)));
   for(const car of filtered){const b=make('button',car.brand+' · '+car.name+' · '+car.id);b.onclick=()=>{selected=car;search.value=car.name;choices.hidden=true;renderFirmware()};choices.append(b)}
   if(!filtered.length)choices.append(make('p','No matching vehicles'));
   choices.hidden=false;
 }
 function renderFirmware(){
   results.replaceChildren();if(!selected)return;
   results.append(make('h2','Available firmware'));
   const item=make('div');item.className='firmware-item';
   item.append(make('strong',selected.name),make('p',selected.id));
   for(const version of selected.versions)item.append(make('p',version));
   item.append(make('small','Versions listed together belong to this catalog package.'));
   const download=make('button','Add to downloads');download.onclick=async()=>{download.disabled=true;try{await window.__TAURI__.core.invoke('enqueue',{package:{brand:selected.brand,region:selected.region,model_id:selected.id,name:selected.name,versions:selected.versions}});download.textContent='Added to queue'}catch(e){status.textContent=String(e);download.disabled=false}};item.append(download);results.append(item);
 }
 async function load(){
   const ticket=++generation;cars=[];clear();search.value='';search.disabled=true;year.disabled=true;choices.hidden=true;status.textContent='Loading catalog…';
   try{
     const invoke=window.__TAURI__?.core?.invoke;
     if(!invoke)throw new Error('Open the native desktop application to load firmware.');
     const groups=await invoke('catalog',{region:region.value||null});
     if(ticket!==generation)return;
     cars=groups.flatMap(g=>g.vehicles.map(c=>({...c,brand:g.brand,region:g.region})));
     const failures=groups.filter(g=>g.error).map(g=>g.brand+': '+g.error);
     year.replaceChildren(new Option('All years',''));
     for(const y of [...new Set(cars.flatMap(years))].sort().reverse())year.add(new Option(y,y));
     status.textContent=cars.length+' catalog entries'+(failures.length?' · '+failures.join(' · '):'');
   }catch(e){if(ticket===generation)status.textContent=String(e)}
   finally{if(ticket===generation){search.disabled=!cars.length;year.disabled=!cars.length}}
 }
 region.onchange=load;refresh.onclick=load;year.onchange=()=>{clear();search.value='';renderChoices()};
 search.onfocus=renderChoices;search.oninput=()=>{clear();renderChoices()};
 search.onkeydown=e=>{if(e.key==='Escape')choices.hidden=true;if(e.key==='ArrowDown'){e.preventDefault();choices.querySelector('button')?.focus()}};
 choices.onkeydown=e=>{if(e.key==='Escape'){choices.hidden=true;search.focus()}if(e.key==='ArrowDown')e.target.nextElementSibling?.focus();if(e.key==='ArrowUp')e.target.previousElementSibling?.focus()};
 load();
}
