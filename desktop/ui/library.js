export async function mountLibrary(content){
 const make=(tag,text)=>{const e=document.createElement(tag);e.textContent=text;return e};
 const list=make('div','Loading local firmware…');content.append(list);
 try{
  const entries=await window.__TAURI__.core.invoke('library_list');
  if(!content.contains(list))return;
  list.replaceChildren();
  if(!entries.length)list.append(make('p','No managed firmware packages found.'));
  for(const e of entries){
   const item=make('section','');item.className='firmware-item';
   item.append(make('strong',e.package.brand+' · '+e.package.name),make('p',e.package.versions.join(' · ')),make('p',e.verified?'Previously verified':'Incomplete / not verified'),make('p',e.path));
   list.append(item);
  }
 }catch(e){list.textContent=String(e)}
}
