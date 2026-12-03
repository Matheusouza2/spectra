import { useState } from 'react';
import { useI18n } from '../i18n/I18nContext';
import { useToast } from './Toast';
import './CopyProperties.css';

const latexEscape = (value) => String(value).replace(/[\\{}$&#_%^~]/g, (char) => ({
  '\\': '\\textbackslash{}', '{': '\\{', '}': '\\}', '$': '\\$', '&': '\\&',
  '#': '\\#', '%': '\\%', '_': '\\_', '^': '\\textasciicircum{}', '~': '\\textasciitilde{}',
}[char]));

function readProperties(root, infoTitle) {
  if (!root) return [];
  const entries = [];
  root.querySelectorAll('.prop-card').forEach((card) => {
    const section = card.querySelector('.prop-card-title')?.textContent?.trim() || '';
    if (section === infoTitle) return;
    card.querySelectorAll('.prop-row').forEach((row) => {
      const label = row.querySelector('.prop-label')?.textContent?.trim();
      if (!label) return;
      const code = row.querySelector('.prop-code')?.textContent?.trim() || '';
      const valueNode = row.querySelector('.prop-val');
      const badge = valueNode?.querySelector('.val-badge');
      let value = valueNode?.textContent?.trim() || '—';
      if (badge?.classList.contains('val-true')) value = badge.textContent.replace(/^✓\s*/, '').trim();
      if (badge?.classList.contains('val-false')) value = badge.textContent.replace(/^✗\s*/, '').trim();
      if (badge?.classList.contains('val-unknown')) value = badge.textContent.replace(/^\?\s*/, '').trim();
      if (valueNode?.querySelector('.val-na')?.getAttribute('aria-busy')) value = '…';
      entries.push({ id: `${entries.length}`, section, code, label, value });
    });
  });
  return entries;
}

function toLatex(entries) {
  const lines = [
    '\\begin{tabular}{|l|l|}',
    '\\hline',
    '\\textbf{Property} & \\textbf{Value} \\\\',
    '\\hline',
  ];
  let section = null;
  entries.forEach((entry) => {
    if (entry.section !== section) {
      if (section !== null) lines.push('\\hline');
      section = entry.section;
      lines.push(`\\multicolumn{2}{|l|}{\\textbf{${latexEscape(section)}}} \\\\`);
      lines.push('\\hline');
    }
    const name = entry.code ? `\\texttt{${latexEscape(entry.code)}}: ${latexEscape(entry.label)}` : latexEscape(entry.label);
    lines.push(`${name} & ${latexEscape(entry.value)} \\\\`);
  });
  lines.push('\\hline', '\\end{tabular}');
  return lines.join('\n');
}

async function copyText(text) {
  if (navigator.clipboard?.writeText) return navigator.clipboard.writeText(text);
  const area = document.createElement('textarea');
  area.value = text;
  area.setAttribute('readonly', '');
  area.style.position = 'fixed';
  area.style.opacity = '0';
  document.body.appendChild(area);
  area.select();
  const copied = document.execCommand('copy');
  area.remove();
  if (!copied) throw new Error('Clipboard copy failed');
}

export default function CopyProperties({ rootRef }) {
  const { t } = useI18n();
  const { addToast } = useToast();
  const [entries, setEntries] = useState([]);
  const [selected, setSelected] = useState(() => new Set());

  const open = () => {
    const nextEntries = readProperties(rootRef.current, t('props.sections.info'));
    setEntries(nextEntries);
    setSelected(new Set(nextEntries.map((entry) => entry.id)));
  };
  const close = () => setEntries([]);
  const toggle = (id) => setSelected((current) => {
    const next = new Set(current);
    if (next.has(id)) next.delete(id);
    else next.add(id);
    return next;
  });
  const copy = async () => {
    const chosen = entries.filter((entry) => selected.has(entry.id));
    if (!chosen.length) return;
    try {
      await copyText(toLatex(chosen));
      addToast(t('props.copyProperties.success'), 'success');
      close();
    } catch {
      addToast(t('props.copyProperties.failed'), 'error');
    }
  };

  const sections = [...new Set(entries.map((entry) => entry.section))];
  return (
    <>
      <button type="button" className="copy-properties-trigger" onClick={open}>
        {t('props.copyProperties.open')}
      </button>
      {entries.length > 0 && (
        <div className="copy-properties-backdrop">
          <section className="copy-properties-dialog" role="dialog" aria-modal="true" aria-labelledby="copy-properties-title">
            <header className="copy-properties-header">
              <div>
                <span className="panel-kicker">{t('props.copyProperties.kicker')}</span>
                <h2 id="copy-properties-title">{t('props.copyProperties.title')}</h2>
              </div>
              <button type="button" className="copy-properties-close" onClick={close} aria-label={t('common.close')}>×</button>
            </header>
            <div className="copy-properties-actions">
              <button type="button" onClick={() => setSelected(new Set(entries.map((entry) => entry.id)))}>{t('props.copyProperties.selectAll')}</button>
              <button type="button" onClick={() => setSelected(new Set())}>{t('props.copyProperties.clearAll')}</button>
            </div>
            <div className="copy-properties-list">
              {sections.map((section) => (
                <fieldset key={section}>
                  <legend>{section}</legend>
                  {entries.filter((entry) => entry.section === section).map((entry) => (
                    <label key={entry.id} className="copy-properties-option">
                      <input type="checkbox" checked={selected.has(entry.id)} onChange={() => toggle(entry.id)} />
                      <span>{entry.code && <code>{entry.code}</code>} {entry.label}</span>
                      <span className="copy-properties-value">{entry.value}</span>
                    </label>
                  ))}
                </fieldset>
              ))}
            </div>
            <footer className="copy-properties-footer">
              <button type="button" className="copy-properties-cancel" onClick={close}>{t('props.copyProperties.cancel')}</button>
              <button type="button" className="copy-properties-submit" onClick={copy} disabled={selected.size === 0}>{t('props.copyProperties.copy')}</button>
            </footer>
          </section>
        </div>
      )}
    </>
  );
}
