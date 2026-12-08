let timer = null;

export function showToast(message, variant = '') {
  const el = document.getElementById('toast');
  if (!el) return;
  el.textContent = message;
  el.className = `toast show ${variant}`.trim();
  clearTimeout(timer);
  timer = setTimeout(() => {
    el.className = 'toast';
  }, 4000);
}
