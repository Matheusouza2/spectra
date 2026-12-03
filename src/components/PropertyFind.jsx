import React, { useCallback, useEffect, useRef, useState } from 'react';
import { useI18n } from '../i18n/I18nContext';

const normalize = (text) =>
  String(text ?? '')
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .toLowerCase();

const isVisible = (el) => Boolean(el && el.getClientRects().length);

/**
 * Ctrl+F (Cmd+F) search over the property table. Matching is done on the DOM rows
 * (`.prop-row`), so it covers every row regardless of which component renders it:
 * it matches code, label and description. Hits are highlighted; Enter / Shift+Enter
 * jump between them; the "Filter" toggle hides everything that does not match.
 */
const PropertyFind = ({ rootRef, refreshKey }) => {
  const { t } = useI18n();
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState(false);
  const [total, setTotal] = useState(0);
  const [index, setIndex] = useState(0);
  const inputRef = useRef(null);
  const scrollPending = useRef(false);

  // Ctrl+F opens the bar, but only while the Analysis tab is the one on screen.
  useEffect(() => {
    const onKeyDown = (event) => {
      const root = rootRef.current;
      if (!root || !isVisible(root)) return;
      if ((event.ctrlKey || event.metaKey) && !event.altKey && event.key.toLowerCase() === 'f') {
        event.preventDefault();
        setOpen(true);
        requestAnimationFrame(() => {
          inputRef.current?.focus();
          inputRef.current?.select();
        });
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [rootRef]);

  const clear = useCallback(() => {
    const root = rootRef.current;
    if (!root) return;
    root.removeAttribute('data-find-filter');
    root.querySelectorAll('[data-find]').forEach((el) => el.removeAttribute('data-find'));
  }, [rootRef]);

  const close = useCallback(() => {
    setOpen(false);
    setQuery('');
    clear();
    setTotal(0);
    setIndex(0);
  }, [clear]);

  // Apply the query to the rendered rows.
  useEffect(() => {
    const root = rootRef.current;
    if (!root) return;
    const q = normalize(query.trim());
    if (!open || !q) {
      clear();
      setTotal(0);
      return;
    }
    root.toggleAttribute('data-find-filter', filter);
    const hits = [];
    root.querySelectorAll('.prop-row').forEach((row) => {
      const code = row.querySelector('.prop-code')?.textContent;
      const label = row.querySelector('.prop-label')?.textContent;
      const text = normalize(`${code ?? ''} ${label ?? ''} ${row.getAttribute('title') ?? ''}`);
      if (text.includes(q)) {
        row.setAttribute('data-find', 'hit');
        hits.push(row);
      } else {
        row.setAttribute('data-find', 'miss');
      }
    });
    root.querySelectorAll('details.prop-card').forEach((card) => {
      const has = Boolean(card.querySelector('[data-find="hit"]'));
      card.setAttribute('data-find', has ? 'hit' : 'miss');
      if (has) card.open = true; // reveal matches inside collapsed sections
    });
    const current = Math.min(index, Math.max(hits.length - 1, 0));
    if (hits[current]) {
      hits[current].setAttribute('data-find', 'current');
      if (scrollPending.current) {
        hits[current].scrollIntoView({ block: 'center', behavior: 'smooth' });
        scrollPending.current = false;
      }
    }
    setTotal(hits.length);
    if (current !== index) setIndex(current);
  }, [open, query, filter, index, refreshKey, rootRef, clear]);

  // Clean up the DOM marks if the component unmounts.
  useEffect(() => clear, [clear]);

  const go = (delta) => {
    if (!total) return;
    scrollPending.current = true;
    setIndex((i) => (i + delta + total) % total);
  };

  if (!open) return null;

  const onKeyDown = (event) => {
    if (event.key === 'Escape') {
      event.preventDefault();
      close();
    } else if (event.key === 'Enter') {
      event.preventDefault();
      go(event.shiftKey ? -1 : 1);
    }
  };

  const hasQuery = query.trim().length > 0;
  return (
    <div className="prop-find" role="search">
      <input
        ref={inputRef}
        type="search"
        className="prop-find-input"
        value={query}
        placeholder={t('props.find.placeholder')}
        aria-label={t('props.find.placeholder')}
        onChange={(e) => {
          scrollPending.current = true;
          setIndex(0);
          setQuery(e.target.value);
        }}
        onKeyDown={onKeyDown}
      />
      <span className="prop-find-count" aria-live="polite">
        {hasQuery ? (total ? t('props.find.count', { current: index + 1, total }) : t('props.find.none')) : ''}
      </span>
      <button type="button" className="prop-find-btn" onClick={() => go(-1)} disabled={!total} aria-label={t('props.find.prev')} title={t('props.find.prev')}>▲</button>
      <button type="button" className="prop-find-btn" onClick={() => go(1)} disabled={!total} aria-label={t('props.find.next')} title={t('props.find.next')}>▼</button>
      <label className="prop-find-filter">
        <input type="checkbox" checked={filter} onChange={(e) => setFilter(e.target.checked)} />
        {t('props.find.filter')}
      </label>
      <button type="button" className="prop-find-btn" onClick={close} aria-label={t('props.find.close')} title={t('props.find.close')}>✕</button>
    </div>
  );
};

export default PropertyFind;
