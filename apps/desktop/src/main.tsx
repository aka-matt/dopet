import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './app/App';
import { bootstrap } from './app/bootstrap';
import './app/styles/global.css';

void bootstrap().then(() => {
  const container = document.getElementById('root');
  if (!container) {
    throw new Error('dopet: #root container missing');
  }
  createRoot(container).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
});
