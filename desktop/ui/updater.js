import { setActivity, clearActivity } from './activity.js';
const invoke = (...args) => window.__TAURI__.core.invoke(...args);
let pending = null;
let state = { phase: 'idle', candidate: null, message: '' };
const subscribers = new Set();
let dismissedVersion = null;
let dialog = null;
let manualRequested = false;
let supported = false;
let installing = false;
let cancelRequested = false;
const active = () => ['downloading','waiting','installing','canceling'].includes(state.phase);
const delay = ms => new Promise(resolve => setTimeout(resolve, ms));
const mib = bytes => (bytes / 1048576).toFixed(1) + ' MiB';

async function runUpdate(candidate) {
 if (active() || !supported) return;
 cancelRequested = false;
 publish({phase:'downloading',candidate,message:'Downloading signed update…',downloaded:0,total:null});
 try {
  const progress = new window.__TAURI__.core.Channel();
  progress.onmessage = ({downloaded,total}) => {
   if (state.phase === 'downloading') publish({phase:'downloading',candidate,downloaded,total,message:'Downloading update · '+mib(downloaded)+(total?' / '+mib(total):'')});
  };
  await invoke('update_download',{version:candidate.version,progress});
  publish({phase:'waiting',candidate,message:'Update verified. Waiting for firmware operations to finish…'});
  while (!cancelRequested) {
   installing = true;
   publish({phase:'installing',candidate,message:'Checking whether installation can begin…'});
   let launched;
   try { launched = await invoke('update_install'); }
   finally { installing = false; }
   if (launched) {
    publish({phase:'installing',candidate,message:'Installer launched. NUDL GUI will close.'});
    return;
   }
   publish({phase:'waiting',candidate,message:'Update verified. Waiting for active or queued firmware work to finish…'});
   await delay(1500);
  }
  publish({phase:'canceling',candidate,message:'Discarding pending update…'});
  await invoke('update_cancel_pending');
  publish({phase:'available',candidate,message:'Pending installation canceled.'});
 } catch (error) {
  try { await invoke('update_cancel_pending'); } catch (_) {}
  publish({phase:'available',candidate,message:'Update failed: '+String(error)});
 }
}
function cancelPending() {
 if (state.phase === 'waiting' && !installing) {
  cancelRequested = true;
  publish({...state,phase:'canceling',message:'Canceling pending installation…'});
 }
}
function renderProgress(bar,value) {
 bar.hidden = value.phase !== 'downloading';
 if (value.total > 0) { bar.max=value.total; bar.value=Math.min(value.downloaded||0,value.total); }
 else bar.removeAttribute('value');
}


function showUpdate(candidate, force = false) {
 if (!candidate || (!force && dismissedVersion === candidate.version)) return;
 if (dialog?.open) return;
 const previousFocus = document.activeElement;
 const modal = document.createElement('dialog');
 modal.className = 'update-dialog';
 modal.setAttribute('aria-labelledby', 'update-dialog-heading');
 const heading = document.createElement('h2');
 heading.id = 'update-dialog-heading';
 heading.textContent = 'Application update available';
 const version = document.createElement('p');
 version.className = 'update-version';
 version.textContent = candidate.current_version + ' → ' + candidate.version;
 const notes = document.createElement('pre');
 notes.className = 'update-notes';
 notes.tabIndex = 0;
 notes.setAttribute('aria-label', 'Release notes');
 notes.textContent = candidate.notes || 'No release notes provided.';
 const status = document.createElement('p');
 status.className = 'update-status';
 status.setAttribute('role', 'status');
 const actions = document.createElement('div');
 actions.className = 'actions';
 const later = document.createElement('button');
 later.textContent = 'Later';
 const update = document.createElement('button');
 update.textContent = 'Update';
 const bar = document.createElement('progress');
 bar.className = 'update-progress';
 bar.setAttribute('aria-label','Update download progress');
 const cancel = document.createElement('button');
 cancel.textContent = 'Cancel pending update';
 cancel.onclick = cancelPending;
 update.onclick = () => {
  modal.close();
  void runUpdate(candidate);
 };
 function render(value) {
  status.textContent = supported ? value.message : 'Automatic installation is unavailable for this build. Use the appropriate installer or package manager.';
  update.disabled = !supported || active();
  update.hidden = active();
  cancel.hidden = value.phase !== 'waiting';
  later.textContent = active() ? 'Hide' : 'Later';
  renderProgress(bar,value);
 }
 render(state);
 subscribers.add(render);
 function dismiss() {
  dismissedVersion = candidate.version;
  modal.close();
 }
 later.onclick = dismiss;
 modal.addEventListener('cancel', event => { event.preventDefault(); dismiss(); });
 modal.addEventListener('close', () => {
  subscribers.delete(render);
  modal.remove();
  if (dialog === modal) dialog = null;
  if (previousFocus?.isConnected) previousFocus.focus();
 }, { once: true });
 actions.append(later, cancel, update);
 modal.append(heading, version, notes, status, bar, actions);
 document.body.append(modal);
 dialog = modal;
 modal.showModal();
 later.focus();
}

function publish(next) {
 state = next;
 if(active() || (next.phase==='available' && next.message.startsWith('Update failed:'))) {
  const labels={downloading:'App update',waiting:'Update waiting',installing:'Installing update',canceling:'Canceling update',available:'Update failed'};
  setActivity('app-update',{label:next.message,shortLabel:labels[next.phase],done:next.downloaded,total:next.total,open:()=>showUpdate(state.candidate,true)});
 } else clearActivity('app-update');
 for (const listener of subscribers) listener(state);
}

export function checkForUpdate(manual = false) {
 if (active()) return Promise.resolve();
 if (manual) manualRequested = true;
 if (pending) return pending;
 publish({ phase: 'checking', candidate: null, message: 'Checking for updates…' });
 pending = Promise.resolve().then(async () => {
  supported = await invoke('update_install_supported');
  return invoke('update_check');
 }).then(candidate => {
  publish(candidate
   ? { phase: 'available', candidate, message: 'Version ' + candidate.version + ' is available.' }
   : { phase: 'current', candidate: null, message: 'You are running the latest stable version.' });
  if (candidate) showUpdate(candidate, manualRequested);
 }).catch(error => {
  publish({ phase: 'error', candidate: null, message: String(error) });
 }).finally(() => { pending = null; manualRequested = false; });
 return pending;
}

export function mountUpdateSettings(content) {
 const section = document.createElement('section');
 section.className = 'firmware-item';
 const heading = document.createElement('h2');
 heading.textContent = 'Application updates';
 const status = document.createElement('p');
 status.setAttribute('role', 'status');
 const button = document.createElement('button');
 button.textContent = 'Check for updates';
 button.onclick = () => checkForUpdate(true);
 const details = document.createElement('button');
 details.textContent = 'View available update';
 details.hidden = true;
 details.onclick = () => showUpdate(state.candidate, true);
 const bar = document.createElement('progress');
 bar.className = 'update-progress';
 bar.setAttribute('aria-label','Update download progress');
 const cancel = document.createElement('button');
 cancel.textContent = 'Cancel pending update';
 cancel.onclick = cancelPending;
 function render(value) {
  renderProgress(bar,value);
  cancel.hidden = value.phase !== 'waiting';
  status.textContent = value.message || 'Check for the latest stable NUDL GUI release.';
  button.disabled = value.phase === 'checking' || active();
  details.hidden = !value.candidate;
  details.textContent = active() ? 'View update status' : 'View available update';
 }
 const actions = document.createElement('div');
 actions.className = 'actions';
 actions.append(button, details, cancel);
 section.append(heading, status, bar, actions);
 content.append(section);
 render(state);
 subscribers.add(render);
 const observer = new MutationObserver(() => {
  if (!section.isConnected) {
   subscribers.delete(render);
   observer.disconnect();
  }
 });
 observer.observe(content, { childList: true });
}

export function startUpdateCheck() {
 // The shell is already mounted. Neither navigation nor startup awaits this.
 void checkForUpdate();
}
