import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './app/App';
import { bootstrap, notifyFrontendReadySafely } from './app/bootstrap';
import './app/styles/global.css';

// 1. Install global error handlers BEFORE React mounts so the first
//    render is already covered.
// 2. Render synchronously — handlers are now in place.
// 3. Defer the `lifecycle_frontend_ready` IPC to the next animation
//    frame so the browser has actually committed the first paint; this
//    is what prevents the white flash the `visible: false` default is
//    protecting against (see review Important #2).
void bootstrap();

const container = document.getElementById('root');
if (!container) {
  throw new Error('dopet: #root container missing');
}
createRoot(container).render(
  <StrictMode>
    <App />
  </StrictMode>,
);

requestAnimationFrame(() => {
  void notifyFrontendReadySafely();
});
