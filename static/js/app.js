import { closeDrawer, initDrawer } from './components/drawer.js';
import { closeAllModals, initModals } from './components/modals.js';
import { state } from './state.js';
import { initFeatureView, refreshFeatureView } from './views/feature.js';
import { initIssuesView, loadIssues } from './views/issues.js';
import { initPrsView, loadPrs } from './views/prs.js';

function switchView(view) {
  state.view = view;
  document.querySelectorAll('.nav-btn').forEach((btn) => {
    btn.classList.toggle('active', btn.dataset.view === view);
  });
  document.querySelectorAll('.view').forEach((sec) => {
    sec.classList.toggle('active', sec.id === `view-${view}`);
  });
  if (view === 'issues' && !state.issues.length) {
    loadIssues(false);
  }
  if (view === 'feature') {
    refreshFeatureView();
  }
}

async function refreshActiveView(forceRefresh = true) {
  const btn = document.getElementById('refreshBtn');
  btn.disabled = true;
  btn.textContent = 'Chargement...';
  try {
    if (state.view === 'prs') {
      await loadPrs(forceRefresh);
    } else if (state.view === 'issues') {
      await loadIssues(forceRefresh);
    } else {
      await loadIssues(forceRefresh);
      refreshFeatureView();
    }
  } finally {
    btn.disabled = false;
    btn.textContent = 'Actualiser';
  }
}

function bootstrap() {
  document.getElementById('ownerLabel').textContent = state.settings.owner;

  initDrawer();
  initModals({
    onSettingsSaved: () => {
      loadPrs(true);
      loadIssues(true);
    },
  });
  initPrsView();
  initIssuesView();
  initFeatureView({
    onGoToIssues: () => {
      loadIssues(true);
      switchView('issues');
    },
  });

  document.querySelectorAll('.nav-btn').forEach((btn) => {
    btn.addEventListener('click', () => switchView(btn.dataset.view));
  });

  document.getElementById('refreshBtn').addEventListener('click', () => refreshActiveView(true));

  document.addEventListener('keydown', (evt) => {
    if (evt.key === 'Escape') {
      closeDrawer();
      closeAllModals();
    }
  });

  loadPrs(false);
  loadIssues(false);
}

bootstrap();
