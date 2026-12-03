import test from 'node:test';
import assert from 'node:assert/strict';
import { evidenceTitle, evidenceCode, evidenceMethod } from './evidence-label.js';

test('identifies each P-invariant card by its sequence', () => {
  assert.equal(
    evidenceTitle({ property: 'P_INVARIANTS', sequence: 0, definition: { name: 'P-Invariants' } }),
    'P-Invariant #1',
  );
  assert.equal(
    evidenceTitle({ property: 'P_INVARIANTS', sequence: 2, definition: { name: 'P-Invariants' } }),
    'P-Invariant #3',
  );
});

test('follows the UI language when a translator is given', () => {
  const messages = {
    'props.rows.B.label': 'Limitada (Bounded)',
    'evidence.invariantTitle.T_INVARIANTS': 'T-invariante #{n}',
    'evidence.methodName.REACHABILITY_GRAPH': 'Grafo de alcançabilidade',
  };
  const t = (key, params) => (messages[key] ?? key).replace('{n}', params?.n);
  assert.equal(evidenceTitle({ property: 'B', definition: { name: 'Bounded' } }, t), 'Limitada (Bounded)');
  assert.equal(evidenceTitle({ property: 'T_INVARIANTS', sequence: 1 }, t), 'T-invariante #2');
  assert.equal(evidenceTitle({ property: 'XYZ', definition: { name: 'Other' } }, t), 'Other');
  assert.equal(evidenceCode({ property: 'DST' }), 'DSt');
  assert.equal(evidenceMethod({ method: 'REACHABILITY_GRAPH' }, t), 'Grafo de alcançabilidade');
  assert.equal(evidenceMethod({ method: 'INCIDENCE_ALGEBRA' }), 'incidence algebra');
});
