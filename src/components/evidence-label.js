const INVARIANT_LABELS = {
  P_INVARIANTS: 'P-Invariant',
  T_INVARIANTS: 'T-Invariant',
};

// Evidence property ids → the codes the Analysis table uses (and its `props.rows.<code>` names).
const PROPERTY_CODES = {
  B: 'B', DST: 'DSt', DTR: 'DTr', REV: 'REV', L: 'L', LS: 'LS', DCF: 'DCF',
  ORD: 'ORD', HOM: 'HOM', CON: 'CON', SC: 'SC', PUR: 'PUR', SCF: 'SCF',
  MG: 'MG', FC: 'FC', EFC: 'EFC', CPI: 'CPI', CTI: 'CTI', CSV: 'CSV', SB: 'SB',
  P_INVARIANTS: 'P-Inv', T_INVARIANTS: 'T-Inv',
};

/** Short code shown under the name, as in the Analysis table (B, DSt, P-Inv…). */
export function evidenceCode(evidence) {
  return PROPERTY_CODES[evidence.property] || evidence.property;
}

/**
 * Display name of an evidence item. With `t`, the name follows the UI language
 * (the same names as the Analysis table); without it, the backend's name is used.
 */
export function evidenceTitle(evidence, t) {
  const label = INVARIANT_LABELS[evidence.property];
  if (label && Number.isInteger(evidence.sequence)) {
    if (t) return t(`evidence.invariantTitle.${evidence.property}`, { n: evidence.sequence + 1 });
    return `${label} #${evidence.sequence + 1}`;
  }
  const code = PROPERTY_CODES[evidence.property];
  if (t && code) {
    const key = `props.rows.${code}.label`;
    const text = t(key);
    if (text !== key) return text;
  }
  return evidence.definition?.name || evidence.property;
}

/** The analysis method in the UI language; unknown methods are shown as sent. */
export function evidenceMethod(evidence, t) {
  const method = evidence.method || '';
  if (!method) return '';
  if (t) {
    const key = `evidence.methodName.${method}`;
    const text = t(key);
    if (text !== key) return text;
  }
  return method.replaceAll('_', ' ').toLowerCase();
}
