import init, * as bindings from './tracedraw.js';

try {
  await init();
  window.wasmBindings = bindings;
} catch (error) {
  const loading = document.getElementById('loading');
  loading.textContent = 'TraceDraw could not start: ' + error.message;
  loading.setAttribute('data-start-error', '');
}
