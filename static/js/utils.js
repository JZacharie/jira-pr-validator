export function esc(value) {
  return String(value ?? '').replace(/[&<>"']/g, (ch) => ({
    '&': '&amp;',
    '<': '&lt;',
    '>': '&gt;',
    '"': '&quot;',
    "'": '&#39;',
  }[ch]));
}

export function timeAgo(iso) {
  const sec = Math.floor((Date.now() - new Date(iso).getTime()) / 1000);
  if (sec < 60) return "à l'instant";
  const min = Math.floor(sec / 60);
  if (min < 60) return `il y a ${min}m`;
  const hours = Math.floor(min / 60);
  if (hours < 24) return `il y a ${hours}h`;
  const days = Math.floor(hours / 24);
  if (days < 30) return `il y a ${days}j`;
  return new Date(iso).toLocaleDateString('fr-FR');
}

export function collectTagStats(items) {
  const map = new Map();
  let untagged = 0;
  for (const item of items) {
    const labels = item.labels || [];
    if (!labels.length) {
      untagged++;
      continue;
    }
    for (const label of labels) {
      if (!label.name) continue;
      const entry = map.get(label.name) || {
        name: label.name,
        color: label.color || '5E6C84',
        count: 0,
      };
      entry.count++;
      if (label.color) entry.color = label.color;
      map.set(label.name, entry);
    }
  }
  const tags = [...map.values()].sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
  return { tags, untagged, map };
}

export function matchesTags(item, selected, matchMode) {
  if (!selected.size) return true;
  const names = new Set((item.labels || []).map((l) => l.name));
  const hasTag = (tag) => (tag === '__none__' ? names.size === 0 : names.has(tag));
  if (matchMode === 'OR') {
    for (const tag of selected) {
      if (hasTag(tag)) return true;
    }
    return false;
  }
  for (const tag of selected) {
    if (!hasTag(tag)) return false;
  }
  return true;
}

export function renderLabelPill(mode, label, selectedSet) {
  const active = selectedSet.has(label.name) ? ' active' : '';
  const color = label.color || '5E6C84';
  return `<span class="lozenge label-pill${active}" data-tag-mode="${esc(mode)}" data-tag-name="${esc(label.name)}" title="Filtrer sur « ${esc(label.name)} »" style="background:#${esc(color)}22;color:var(--text);border:1px solid #${esc(color)}55;">${esc(label.name)}</span>`;
}

export function priorityLozenge(priority) {
  const map = { P0: 'lozenge-p0', P1: 'lozenge-p1', P2: 'lozenge-p2', P3: 'lozenge-p3' };
  const cls = map[priority] || 'lozenge-neutral';
  return `<span class="lozenge ${cls}">${esc(priority)}</span>`;
}

export function statusLozenge(status) {
  const cls =
    status === 'ready'
      ? 'lozenge-ok'
      : status === 'blocked'
        ? 'lozenge-err'
        : status === 'in-progress'
          ? 'lozenge-warn'
          : 'lozenge-neutral';
  return `<span class="lozenge ${cls}">${esc(status)}</span>`;
}
