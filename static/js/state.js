export const state = {
  view: 'prs',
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
  prTab: 'all',
  prSearch: '',
  prRepo: '',
  prSort: 'updated',
  prTags: new Set(),
  prTagMode: 'AND',
  selectedPrs: new Set(),

  issueTab: 'ready',
  issueSearch: '',
  issueRepo: '',
  issueTags: new Set(),
  issueTagMode: 'AND',

  pipelineTab: 'all',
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
