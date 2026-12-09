export const VALID_VIEWS = ['prs', 'issues', 'agents', 'pipelines', 'quota', 'reports', 'feature'];

export function resolveInitialView() {
  const hash = window.location.hash.replace(/^#/, '').trim();
  if (VALID_VIEWS.includes(hash)) return hash;
  const saved = localStorage.getItem('active_view');
  if (saved && VALID_VIEWS.includes(saved)) return saved;
  return 'prs';
}

export const state = {
  view: resolveInitialView(),
  prs: [],
  issues: [],
  agents: [],
  agentsError: '',
  pipelines: [],
  quota: null,
  reportData: null,
  reportDate: '',
  reportLang: localStorage.getItem('report_lang') || 'fr',
  theme: localStorage.getItem('theme_pref') || 'auto',
  prTab: localStorage.getItem('pr_tab') || 'all',
  prSearch: '',
  prRepo: '',
  prSort: 'updated',
  prTags: new Set(),
  prTagMode: 'AND',
  selectedPrs: new Set(),

  issueTab: localStorage.getItem('issue_tab') || 'ready',
  issueSearch: '',
  issueRepo: '',
  issueTags: new Set(),
  issueTagMode: 'AND',

  pipelineTab: localStorage.getItem('pipeline_tab') || 'all',
  pipelineRepo: '',
  pipelineSearch: '',

  settings: {
    owner: localStorage.getItem('pr_owner') || 'JZacharie',
    mergeMethod: localStorage.getItem('pr_merge_method') || 'squash',
    agent: localStorage.getItem('amaraki_agent') || 'agent-issue-delivery',
    token: localStorage.getItem('pr_gh_token') || '',
  },
};

export function saveSettings(next) {
  state.settings = { ...state.settings, ...next };
  localStorage.setItem('pr_owner', state.settings.owner);
  localStorage.setItem('pr_merge_method', state.settings.mergeMethod);
  localStorage.setItem('amaraki_agent', state.settings.agent);
  if (state.settings.token) {
    localStorage.setItem('pr_gh_token', state.settings.token);
  } else {
    localStorage.removeItem('pr_gh_token');
  }
}

export function loadFeatureHistory() {
  try {
    return JSON.parse(localStorage.getItem('amaraki_feature_history') || '[]');
  } catch {
    return [];
  }
}

export function pushFeatureHistory(entry) {
  const list = loadFeatureHistory();
  list.unshift(entry);
  localStorage.setItem('amaraki_feature_history', JSON.stringify(list.slice(0, 20)));
}
