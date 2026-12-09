import { api } from '../api.js';
import { showToast } from '../components/toast.js';
import { state } from '../state.js';
import { esc } from '../utils.js';

const root = () => document.getElementById('view-quota');

function fmtNum(n) {
  if (typeof n !== 'number' || !Number.isFinite(n)) return '0';
  if (n >= 1_000_000) return `${(n / 1_000_000).toFixed(2)}M`;
  if (n >= 1_000) return `${(n / 1_000).toFixed(1)}k`;
  return String(n);
}

export function initQuotaView() {
  root().innerHTML = `
    <div class="toolbar">
      <div class="meta-inline">
        <h2 style="margin:0;font-size:16px;">Quota Google Antigravity</h2>
        <span class="muted small" id="quotaCheckedAt"></span>
      </div>
      <div class="meta-inline">
        <button type="button" class="btn btn-sm" id="quotaRefreshBtn">Forcer l'actualisation</button>
      </div>
    </div>
    <div id="quotaContent"></div>
  `;

  document.getElementById('quotaRefreshBtn').addEventListener('click', () => loadQuota(true));
}

export async function loadQuota(refresh = false) {
  const el = document.getElementById('quotaContent');
  if (el && !state.quota) {
    el.innerHTML = '<div class="card empty-state">Chargement des quotas Antigravity...</div>';
  }
  try {
    const data = await api.getQuota(refresh);
    state.quota = data;
    renderQuota();
    if (refresh) showToast('Quotas actualisés', 'success');
  } catch (err) {
    if (el) el.innerHTML = `<div class="card empty-state">⚠️ ${esc(err.message)}</div>`;
  }
}

function renderQuota() {
  const el = document.getElementById('quotaContent');
  const q = state.quota;
  if (!el || !q) return;

  const ts = document.getElementById('quotaCheckedAt');
  if (ts && q.checked_at) {
    ts.textContent = `Vérifié ${new Date(q.checked_at).toLocaleTimeString('fr-FR')}`;
  }

  if (q.available === false && q.error) {
    el.innerHTML = `<div class="card empty-state">⚠️ Quota indisponible : ${esc(q.error)}</div>`;
    return;
  }

  const accounts = Array.isArray(q.accounts) ? q.accounts : [];
  const limits = q.limits || {};
  const total429 = accounts.reduce((acc, a) => acc + Number(a.recent_429_errors || 0), 0);
  const activeCount = accounts.filter((a) => !a.exhausted && a.status !== 'exhausted').length;

  const kpiHtml = `
    <div class="kpi-grid">
      <div class="kpi-card">
        <span class="kpi-label">Comptes disponibles</span>
        <span class="kpi-value">${activeCount} / ${accounts.length}</span>
      </div>
      <div class="kpi-card">
        <span class="kpi-label">Limite fenêtre 5h</span>
        <span class="kpi-value">${fmtNum(limits.quota_5h_tokens)}</span>
      </div>
      <div class="kpi-card">
        <span class="kpi-label">Limite fenêtre 24h</span>
        <span class="kpi-value">${fmtNum(limits.quota_24h_tokens)}</span>
      </div>
      <div class="kpi-card">
        <span class="kpi-label">Erreurs 429 récentes</span>
        <span class="kpi-value" style="color:${total429 > 0 ? 'var(--red)' : 'var(--green)'}">${total429}</span>
      </div>
    </div>
  `;

  if (!accounts.length) {
    el.innerHTML = `${kpiHtml}<div class="card empty-state">Aucun compte Antigravity remonté par Amaraki.</div>`;
    return;
  }

  const cardsHtml = accounts
    .map((acc) => {
      const name = acc.name || acc.account || acc.email || 'compte';
      const pctRaw = acc.remaining_pct ?? acc.quota_remaining_pct ?? acc.pct_remaining;
      const pct = typeof pctRaw === 'number' ? Math.max(0, Math.min(100, Math.round(pctRaw))) : null;
      const barCls = pct === null ? '' : pct <= 15 ? 'err' : pct <= 40 ? 'warn' : 'ok';
      const resetAt = acc.reset_at || acc.next_reset || acc.resets_in || '';
      const models = Array.isArray(acc.models) ? acc.models : [];

      return `
      <div class="quota-card">
        <div class="row-title-line" style="justify-content:space-between;">
          <strong>${esc(name)}</strong>
          <span class="lozenge ${acc.exhausted ? 'lozenge-err' : 'lozenge-ok'}">${acc.exhausted ? 'Épuisé' : esc(acc.status || 'Actif')}</span>
        </div>
        ${
          pct !== null
            ? `<div>
                <div class="meta-inline" style="justify-content:space-between;">
                  <span class="muted small">Quota restant</span>
                  <strong>${pct}%</strong>
                </div>
                <div class="progress-track"><div class="progress-fill ${barCls}" style="width:${pct}%"></div></div>
              </div>`
            : ''
        }
        <div class="row-meta">
          ${acc.tokens_5h !== undefined ? `<span>5h : <strong>${fmtNum(acc.tokens_5h)}</strong></span>` : ''}
          ${acc.tokens_24h !== undefined ? `<span>24h : <strong>${fmtNum(acc.tokens_24h)}</strong></span>` : ''}
          ${acc.recent_429_errors ? `<span style="color:var(--red);">429 : ${acc.recent_429_errors}</span>` : ''}
          ${resetAt ? `<span>🔄 Reset : ${esc(resetAt)}</span>` : ''}
        </div>
        ${
          models.length
            ? `<div class="meta-inline">${models
                .slice(0, 6)
                .map((m) => `<span class="lozenge lozenge-neutral">${esc(m.model || m.name)}: ${m.remaining_pct ?? m.pct ?? '?'}%</span>`)
                .join('')}</div>`
            : ''
        }
      </div>`;
    })
    .join('');

  el.innerHTML = `${kpiHtml}<div class="quota-grid">${cardsHtml}</div>`;
}
