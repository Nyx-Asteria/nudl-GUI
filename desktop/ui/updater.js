const invoke = (...args) => window.__TAURI__.core.invoke(...args);
let pending = null;
let state = { phase: 'idle', candidate: null, message: '' };
const subscribers = new Set();

function publish(next) {
 state = next;
 for (const listener of subscribers) listener(state);
}

export function checkForUpdate() {
 if (pending) return pending;
 publish({ phase: 'checking', candidate: null, message: 'Checking for updates…' });
 pending = Promise.resolve().then(() => invoke('update_check')).then(candidate => {
  publish(candidate
   ? { phase: 'available', candidate, message: 'Version ' + candidate.version + ' is available.' }
   : { phase: 'current', candidate: null, message: 'You are running the latest stable version.' });
 }).catch(error => {
  publish({ phase: 'error', candidate: null, message: String(error) });
 }).finally(() => { pending = null; });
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
 button.onclick = () => checkForUpdate();
 function render(value) {
  status.textContent = value.message || 'Check for the latest stable NUDL GUI release.';
  button.disabled = value.phase === 'checking';
 }
 section.append(heading, status, button);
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
