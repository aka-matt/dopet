import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './app/App';
import { bootstrap } from './app/bootstrap';
import './app/styles/global.css';

// 1. Install global error handlers BEFORE React mounts so the first
//    render is already covered.
// 2. Render synchronously — handlers are now in place.
// 3. The `lifecycle_frontend_ready` IPC is sent from `App`'s mount
//    effect (deferred to the next animation frame): an effect is
//    guaranteed to run after React's first commit, while a bare
//    `requestAnimationFrame` after `render()` is not (see review
//    High #2). This ordering is what prevents the white flash the
//    `visible: false` default is protecting against.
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
