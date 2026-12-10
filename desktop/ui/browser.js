// Live catalog browser; never substitute sample firmware for failed requests.
let generation = 0;
export function invalidateBrowser(){ generation++; }
export function mountBrowser(content) {
 const make=(tag,text)=>{const e=document.createElement(tag); if(text!==undefined)e.textContent=text; return e};
 const fields=make('div'); fields.className='fields';
 const region=make('select'),year=make('select');
 region.add(new Option('Select country / region…',''));
 const directRegions=[["AU","Australia"],["BR","Brazil"],["CA","Canada"],["IN","India"],["ID","Indonesia"],["JP","Japan"],["MX","Mexico"],["NZ","New Zealand"],["RU","Russia"],["SG","Singapore"],["KR","South Korea"],["TR","Türkiye"],["US","United States"]];
 const europeanCountries=[["AT","Austria"],["BY","Belarus"],["BE","Belgium"],["BG","Bulgaria"],["HR","Croatia"],["CY","Cyprus"],["CZ","Czechia"],["DK","Denmark"],["EE","Estonia"],["FI","Finland"],["FR","France"],["DE","Germany"],["GR","Greece"],["HU","Hungary"],["IS","Iceland"],["IE","Ireland"],["IT","Italy"],["LV","Latvia"],["LI","Liechtenstein"],["LT","Lithuania"],["LU","Luxembourg"],["MT","Malta"],["NL","Netherlands"],["MK","North Macedonia"],["NO","Norway"],["PL","Poland"],["PT","Portugal"],["RO","Romania"],["SK","Slovakia"],["SI","Slovenia"],["ES","Spain"],["SE","Sweden"],["CH","Switzerland"],["UA","Ukraine"],["GB","United Kingdom"]];
 const middleEasternCountries=[["DZ","Algeria"],["BH","Bahrain"],["EG","Egypt"],["JO","Jordan"],["KW","Kuwait"],["LB","Lebanon"],["MA","Morocco"],["OM","Oman"],["QA","Qatar"],["SA","Saudi Arabia"],["TN","Tunisia"],["AE","United Arab Emirates"]];
 const addGroup=(label,entries)=>{
   const group=document.createElement('optgroup');group.label=label;
   for(const [code,name] of entries)group.append(new Option(name,code));
   region.append(group);
 };
 addGroup('Countries / regional catalogs',directRegions);
 addGroup('Europe — shared EU catalog',[['EU','Europe (all)'],...europeanCountries]);
 addGroup('Middle East and North Africa — shared ME catalog',[['ME','Middle East (all)'],...middleEasternCountries]);
 year.add(new Option('All years',''));
 for(const [name,control] of [['Country / Region',region],['Model year',year]]){const label=make('label',name);label.append(control);fields.append(label)}
 const label=make('label','Vehicle'), search=make('input');search.placeholder='Search or select vehicle…';search.autocomplete='off';search.setAttribute('aria-label','Search vehicles');const combo=make('div');combo.className='vehicle-combo';const arrow=make('button','▾');arrow.type='button';arrow.setAttribute('aria-label','Show vehicles');combo.append(search,arrow);label.append(combo);
 const choices=make('div');choices.className='vehicle-options';choices.hidden=true;
 const status=make('p');status.setAttribute('role','status');const results=make('section');const refresh=make('button','Refresh catalog');
 content.append(fields,label,choices,refresh,status,results);
 let cars=[],selected=null;
 const years=car=>(car.years||[]).map(String);
 const vehicleName=car=>car.vehicle_english?.trim()||car.model?.trim()||car.name;
 const eligible=car=>!year.value||!years(car).length||years(car).includes(year.value);
 function clear(){selected=null;results.replaceChildren()}
 function renderChoices(all=false){
   choices.replaceChildren();
   const words=(all?'':search.value).toLowerCase().trim().split(/\s+/);
   const grouped=new Map();
   for(const car of cars.filter(eligible)){
     const name=vehicleName(car),key=JSON.stringify([car.brand,car.model?.trim()||name]);
     if(!grouped.has(key))grouped.set(key,{brand:car.brand,name,packages:[]});
     grouped.get(key).packages.push(car);
   }
   const filtered=[...grouped.values()].filter(g=>words.every(w=>[g.brand,g.name,...g.packages.flatMap(c=>[c.name,c.name_english,c.model,c.id,...(c.model_names||[])])].join(' ').toLowerCase().includes(w)));
   filtered.sort((a,b)=>(a.brand+' '+a.name).localeCompare(b.brand+' '+b.name));
   for(const group of filtered){
     const b=make('button',group.brand+' · '+group.name+' ('+group.packages.length+')');
     b.onclick=()=>{selected=group;search.value=group.name;choices.hidden=true;renderFirmware()};choices.append(b);
   }
   if(!filtered.length)choices.append(make('p','No matching vehicles'));
   choices.hidden=false;
 }
 function renderFirmware(){
   results.replaceChildren();if(!selected)return;
   results.append(make('h2','Available firmware — '+selected.brand+' '+selected.name));
   for(const car of selected.packages){
     const item=make('div');item.className='firmware-item';
     item.append(make('strong',car.name_english?.trim()||car.name),make('p',car.id));
     if(car.name_english?.trim()&&car.name_english!==car.name)item.append(make('small',car.name));
     for(const version of car.versions)item.append(make('p',version));
     const metadata=[['Model years',years(car).join(', ')||'Not specified'],['Platform code',car.platform_code],['Update media',car.media_type],['Technical models',(car.model_names||[]).join(', ')],['Release date',car.release_date],['Catalog ID',car.catalog_id]];
     const details=make('dl');details.className='catalog-metadata';
     for(const [label,value] of metadata){if(value){details.append(make('dt',label),make('dd',value));}}
     item.append(details);
     if(car.versions.length>1)item.append(make('small','Versions listed together belong to this catalog package.'));
     const download=make('button','Add to downloads');
     download.onclick=async()=>{download.disabled=true;try{await window.__TAURI__.core.invoke('enqueue',{mediaType:car.media_type||null,package:{brand:car.brand,region:car.region,model_id:car.id,name:car.name,versions:car.versions}});download.textContent='Added to queue'}catch(e){status.textContent=String(e);download.disabled=false}};
     item.append(download);results.append(item);
   }
 }
 async function load(){
   const ticket=++generation;cars=[];clear();search.value='';search.disabled=true;year.disabled=true;choices.hidden=true;status.textContent='Loading catalog…';
   if(!region.value){status.textContent='Select a country or region to load firmware.';return}
   try{
     const invoke=window.__TAURI__?.core?.invoke;
     if(!invoke)throw new Error('Open the native desktop application to load firmware.');
     const selection=region.value;
     const groups=await invoke('catalog',{region:selection});
     if(ticket!==generation)return;
     cars=groups.flatMap(g=>g.vehicles.map(c=>({...c,brand:g.brand,region:g.region})));
     const failures=groups.filter(g=>g.error).map(g=>g.brand+': '+g.error);
     year.replaceChildren(new Option('All years',''));
     for(const y of [...new Set(cars.flatMap(years))].sort().reverse())year.add(new Option(y,y));
     const shared=europeanCountries.some(([code])=>code===selection)?'European (EU)':middleEasternCountries.some(([code])=>code===selection)?'Middle East (ME)':null;
     status.textContent=cars.length+' catalog entries'+(shared?' · Shared '+shared+' catalog; not country-filtered':'')+(failures.length?' · '+failures.join(' · '):'');
   }catch(e){if(ticket===generation)status.textContent=String(e)}
   finally{if(ticket===generation){search.disabled=!cars.length;year.disabled=!cars.length}}
 }
 region.onchange=load;refresh.onclick=load;year.onchange=()=>{clear();search.value='';renderChoices()};
 arrow.onclick=()=>{if(search.disabled)return;if(!choices.hidden){choices.hidden=true;return}renderChoices(true)};search.onfocus=()=>renderChoices(!!selected);search.oninput=()=>{clear();renderChoices()};
 search.onkeydown=e=>{if(e.key==='Escape')choices.hidden=true;if(e.key==='ArrowDown'){e.preventDefault();choices.querySelector('button')?.focus()}};
 choices.onkeydown=e=>{if(e.key==='Escape'){search.focus();choices.hidden=true}if(e.key==='ArrowDown')e.target.nextElementSibling?.focus();if(e.key==='ArrowUp')e.target.previousElementSibling?.focus()};
 load();
}
