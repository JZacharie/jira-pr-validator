import { api } from '../api.js';
import { showToast } from '../components/toast.js';
import { state } from '../state.js';
import { esc, timeAgo } from '../utils.js';

const root = () => document.getElementById('view-pipelines');

function statusMeta(run) {
  if (run.status === 'in_progress' || run.status === 'queued' || run.status === 'waiting') {
    return { icon: '⏳', cls: 'lozenge-warn', label: run.status };
  }
  if (run.conclusion === 'success') {
    return { icon: '✅', cls: 'lozenge-ok', label: 'success' };
  }
  if (run.conclusion === 'failure' || run.conclusion === 'timed_out') {
    return { icon: '❌', cls: 'lozenge-err', label: run.conclusion };
  }
  return { icon: '⚪', cls: 'lozenge-neutral', label: run.conclusion || run.status || 'unknown' };
}

export function initPipelinesView() {
  root().innerHTML = `
    <div class="toolbar">
      <div class="pill-tabs" id="pipelineTabs">
        <button type="button" class="pill-tab active" data-ptab="all">Tous (<span id="pcAll">0</span>)</button>
        <button type="button" class="pill-tab" data-ptab="running">En cours (<span id="pcRun">0</span>)</button>
        <button type="button" class="pill-tab" data-ptab="failed">Échecs (<span id="pcFail">0</span>)</button>
        <button type="button" class="pill-tab" data-ptab="success">Réussis (<span id="pcOk">0</span>)</button>
      </div>
      <div class="filter-controls">
        <input type="search" id="pipelineSearch" placeholder="Filtrer workflow, branche, SHA..." />
        <select id="pipelineRepoFilter"><option value="">Tous les dépôts</option></select>
      </div>
    </div>
    <div class="card" id="pipelinesList"></div>
  `;

  document.getElementById('pipelineTabs').addEventListener('click', (evt) => {
    const btn = evt.target.closest('[data-ptab]');
    if (!btn) return;
    state.pipelineTab = btn.dataset.ptab;
    document.querySelectorAll('#pipelineTabs .pill-tab').forEach((b) => b.classList.toggle('active', b === btn));
    renderPipelines();
  });

  document.getElementById('pipelineSearch').addEventListener('input', (evt) => {
    state.pipelineSearch = evt.target.value;
    renderPipelines();
  });

  document.getElementById('pipelineRepoFilter').addEventListener('change', (evt) => {
    state.pipelineRepo = evt.target.value;
    renderPipelines();
  });
}

export async function loadPipelines(refresh = false) {
  const list = document.getElementById('pipelinesList');
  if (list && !state.pipelines.length) {
    list.innerHTML = '<div class="empty-state">Chargement des workflows GitHub Actions...</div>';
  }
  try {
    const data = await api.listPipelines(state.settings.owner, refresh);
    state.pipelines = Array.isArray(data.runs) ? data.runs : [];
    const badge = document.getElementById('navPipelineCount');
    if (badge) badge.textContent = String(state.pipelines.length);
    updateRepoOptions();
    updateCounts();
    renderPipelines();
  } catch (err) {
    if (list) list.innerHTML = `<div class="empty-state">⚠️ ${esc(err.message)}</div>`;
    showToast(err.message, 'error');
  }
}

function updateRepoOptions() {
  const sel = document.getElementById('pipelineRepoFilter');
  if (!sel) return;
  const repos = [...new Set(state.pipelines.map((r) => r.repo))].sort((a, b) => a.localeCompare(b));
  sel.innerHTML = `<option value="">Tous les dépôts (${repos.length})</option>` +
    repos.map((r) => `<option value="${esc(r)}">${esc(r)}</option>`).join('');
  sel.value = state.pipelineRepo;
}

function updateCounts() {
  const runs = state.pipelines;
  const running = runs.filter((r) => r.status === 'in_progress' || r.status === 'queued' || r.status === 'waiting').length;
  const failed = runs.filter((r) => r.conclusion === 'failure' || r.conclusion === 'timed_out').length;
  const ok = runs.filter((r) => r.conclusion === 'success').length;
  document.getElementById('pcAll').textContent = String(runs.length);
  document.getElementById('pcRun').textContent = String(running);
  document.getElementById('pcFail').textContent = String(failed);
  document.getElementById('pcOk').textContent = String(ok);
}

function renderPipelines() {
  const list = document.getElementById('pipelinesList');
  if (!list) return;

  const q = state.pipelineSearch.trim().toLowerCase();
  const filtered = state.pipelines.filter((r) => {
    if (state.pipelineTab === 'running' && !['in_progress', 'queued', 'waiting'].includes(r.status)) return false;
    if (state.pipelineTab === 'failed' && !['failure', 'timed_out'].includes(r.conclusion)) return false;
    if (state.pipelineTab === 'success' && r.conclusion !== 'success') return false;
    if (state.pipelineRepo && r.repo !== state.pipelineRepo) return false;
    if (q) {
      const hay = `${r.repo} ${r.workflowName} ${r.displayTitle} ${r.headBranch} ${r.headSha} ${r.actor}`.toLowerCase();
      if (!hay.includes(q)) return false;
    }
    return true;
  });

  if (!filtered.length) {
    list.innerHTML = '<div class="empty-state">Aucun pipeline ne correspond aux filtres.</div>';
    return;
  }

  list.innerHTML = filtered
    .map((r) => {
      const meta = statusMeta(r);
      const prLinks = (r.pullRequests || [])
        .map((p) => `<a class="lozenge lozenge-neutral" href="${esc(p.url)}" target="_blank" rel="noopener">PR #${p.number}</a>`)
        .join(' ');
      return `
      <div class="row pipeline-row">
        <div class="pipeline-icon" title="${esc(meta.label)}">${meta.icon}</div>
        <div style="min-width:0;">
          <div class="row-title-line">
            <span class="repo-tag">${esc(r.repo)}</span>
            <a class="row-title" href="${esc(r.htmlUrl)}" target="_blank" rel="noopener">${esc(r.workflowName)}</a>
            <span class="lozenge ${meta.cls}">${esc(meta.label)}</span>
            ${prLinks}
          </div>
          ${r.displayTitle ? `<div class="pipeline-subtitle">${esc(r.displayTitle)}</div>` : ''}
          <div class="row-meta">
            ${r.headBranch ? `<span>🌿 <code>${esc(r.headBranch)}</code></span>` : ''}
            ${r.headSha ? `<span><code>${esc(r.headSha)}</code></span>` : ''}
            ${r.event ? `<span>${esc(r.event)}</span>` : ''}
            ${r.actor ? `<span>${r.actorAvatar ? `<img class="avatar" src="${esc(r.actorAvatar)}" alt="" loading="lazy" /> ` : ''}${esc(r.actor)}</span>` : ''}
            ${r.updatedAt ? `<span>${timeAgo(r.updatedAt)}</span>` : ''}
          </div>
        </div>
        <div class="row-actions">
          <a class="btn btn-sm" href="${esc(r.htmlUrl)}" target="_blank" rel="noopener">Logs GitHub ↗</a>
        </div>
      </div>`;
    })
    .join('');
}
