import { saveSettings, state } from '../state.js';
import { showToast } from './toast.js';

export function openModal(id) {
  const el = document.getElementById(id);
  if (!el) return;
  el.classList.add('open');
  el.setAttribute('aria-hidden', 'false');
}

export function closeModal(id) {
  const el = document.getElementById(id);
  if (!el) return;
  el.classList.remove('open');
  el.setAttribute('aria-hidden', 'true');
}

export function closeAllModals() {
  document.querySelectorAll('.modal-backdrop.open').forEach((el) => {
    el.classList.remove('open');
    el.setAttribute('aria-hidden', 'true');
  });
}

export function initModals({ onSettingsSaved }) {
  document.getElementById('connectUrlBox').textContent = `${location.origin}/atlassian-connect.json`;
  syncSettingsForm();

  document.getElementById('jiraModalBtn').addEventListener('click', () => openModal('jiraModal'));
  document.getElementById('settingsModalBtn').addEventListener('click', () => {
    syncSettingsForm();
    openModal('settingsModal');
  });

  document.querySelectorAll('[data-close-modal]').forEach((btn) => {
    btn.addEventListener('click', () => closeModal(btn.dataset.closeModal));
  });

  document.querySelectorAll('.modal-backdrop').forEach((backdrop) => {
    backdrop.addEventListener('click', (evt) => {
      if (evt.target === backdrop) closeModal(backdrop.id);
    });
  });

  document.getElementById('saveSettingsBtn').addEventListener('click', () => {
    saveSettings({
      owner: document.getElementById('cfgOwner').value.trim() || 'JZacharie',
      mergeMethod: document.getElementById('cfgMergeMethod').value,
      agent: document.getElementById('cfgAgent').value,
      token: document.getElementById('cfgToken').value.trim(),
    });
    document.getElementById('ownerLabel').textContent = state.settings.owner;
    closeModal('settingsModal');
    showToast('Réglages enregistrés', 'success');
    onSettingsSaved();
  });
}

function syncSettingsForm() {
  document.getElementById('cfgOwner').value = state.settings.owner;
  document.getElementById('cfgMergeMethod').value = state.settings.mergeMethod;
  document.getElementById('cfgAgent').value = state.settings.agent;
  document.getElementById('cfgToken').value = state.settings.token;
}
