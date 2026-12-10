const invoke = (...args) => window.__TAURI__.core.invoke(...args);
let pending = null;
let state = { phase: 'idle', candidate: null, message: '' };
const subscribers = new Set();
let dismissedVersion = null;
let dialog = null;
let manualRequested = false;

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
 // Installation is deliberately unavailable until the signed backend is wired.
 update.disabled = true;
 status.textContent = 'Signed installer integration is not yet available in this development build.';
 function dismiss() {
  dismissedVersion = candidate.version;
  modal.close();
 }
 later.onclick = dismiss;
 modal.addEventListener('cancel', event => { event.preventDefault(); dismiss(); });
 modal.addEventListener('close', () => {
  modal.remove();
  if (dialog === modal) dialog = null;
  if (previousFocus?.isConnected) previousFocus.focus();
 }, { once: true });
 actions.append(later, update);
 modal.append(heading, version, notes, status, actions);
 document.body.append(modal);
 dialog = modal;
 modal.showModal();
 later.focus();
}

function publish(next) {
 state = next;
 for (const listener of subscribers) listener(state);
}

export function checkForUpdate(manual = false) {
 if (manual) manualRequested = true;
 if (pending) return pending;
 publish({ phase: 'checking', candidate: null, message: 'Checking for updates…' });
 pending = Promise.resolve().then(() => invoke('update_check')).then(candidate => {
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
 function render(value) {
  status.textContent = value.message || 'Check for the latest stable NUDL GUI release.';
  button.disabled = value.phase === 'checking';
  details.hidden = value.phase !== 'available';
 }
 const actions = document.createElement('div');
 actions.className = 'actions';
 actions.append(button, details);
 section.append(heading, status, actions);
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
