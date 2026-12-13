let panel=null;
export function mountDiagnostics(content) {
 if(panel){content.append(panel);return;}
 const make=(tag,text='')=>{const node=document.createElement(tag);node.textContent=text;return node;};
 const invoke=window.__TAURI__.core.invoke;
 panel=make('section');panel.className='firmware-item';
 const heading=make('h2','Diagnostic logging');
 const description=make('p','Optional local troubleshooting logs. No uploads. Retains up to two 1 MiB log files.');
 const label=make('label');label.className='checkbox-row';
 const checkbox=make('input');checkbox.type='checkbox';checkbox.disabled=true;
 label.append(checkbox,document.createTextNode('Enable diagnostic logging'));
 const folder=make('button','Open log folder');
 const status=make('p');status.setAttribute('role','status');
 let enabled=false;
 invoke('diagnostics_enabled').then(value=>{enabled=value;checkbox.checked=value;checkbox.disabled=false;}).catch(error=>{status.textContent=String(error);});
 checkbox.onchange=async()=>{
  checkbox.disabled=true;const next=checkbox.checked;
  try{await invoke('diagnostics_set',{enabled:next});enabled=next;status.textContent=next?'Diagnostic logging enabled.':'Diagnostic logging disabled. Existing logs remain available.';}
  catch(error){checkbox.checked=enabled;status.textContent=String(error);}
  finally{checkbox.disabled=false;}
 };
 folder.onclick=async()=>{folder.disabled=true;try{await invoke('diagnostics_open_folder');}catch(error){status.textContent=String(error);}finally{folder.disabled=false;}};
 panel.append(heading,description,label,folder,status);content.append(panel);
}
