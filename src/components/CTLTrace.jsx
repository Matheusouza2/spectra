import React from 'react';
import { tokenValueToString } from '../services/token-value';
import { useI18n } from '../i18n/I18nContext';

/**
 * A CTL witness / counterexample drawn as a chain of markings.
 * Each node lists the places that hold tokens (by name); each edge carries the
 * fired transition. The last node is the target (witness) or the violation.
 *
 * Node labels: `M<n>` is always the marking's id in the reachability graph (as
 * in the Graphs tab). Paths that do not come from that graph are numbered by
 * step instead, so the same `M` number never names two different markings.
 *
 * An infinite path (`infinite` + `cycleStart`) is a lasso: from `cycleStart`
 * the path is a cycle that repeats forever; when `cycleStart` is the last node
 * that node is a deadlock where the path stays.
 */
export default function CTLTrace({ steps, nodes, placeNames, kind, infinite, cycleStart }) {
  const { t } = useI18n();
  if (!steps || steps.length === 0) return null;

  const graphId = (step, i) => step.node ?? nodes?.[i];
  const label = (step, i) => {
    const id = graphId(step, i);
    return id === undefined || id === null ? t('ctl.traceStep', { n: i }) : `M${id}`;
  };
  const lasso = infinite && Number.isInteger(cycleStart) && cycleStart < steps.length;
  const stutters = lasso && cycleStart === steps.length - 1;
  const loopLabel = lasso ? label(steps[cycleStart], cycleStart) : '';
  const endTag = (i) => {
    if (lasso) return stutters ? t('ctl.traceStays') : t('ctl.traceBackTo', { node: loopLabel });
    if (kind === 'circuit') return t('ctl.traceCircuitEnd');
    return kind === 'witness' ? t('ctl.traceTarget') : t('ctl.traceViolation');
  };

  return (
    <ol className={`ctl-trace-graph ${kind}`} aria-label={t(kind === 'counterexample' ? 'ctl.counterexample' : 'ctl.witness')}>
      {steps.map((step, i) => {
        const held = (step.marking || [])
          .map((token, p) => ({ name: placeNames?.[p] || `p${p}`, text: tokenValueToString(token) }))
          .filter((cell) => cell.text !== '0');
        const last = i === steps.length - 1;
        return (
          <li key={i} className="ctl-trace-step">
            {i > 0 && (
              <span className="ctl-trace-edge" aria-hidden={false}>
                <span className="ctl-trace-edge-name">{step.transition_name || `t${step.transition}`}</span>
                <span className="ctl-trace-edge-line" aria-hidden="true" />
              </span>
            )}
            <div className={`ctl-trace-node ${i === 0 ? 'start' : ''} ${last ? 'end' : ''} ${lasso && last ? 'loop' : ''} ${lasso && i === cycleStart && !last ? 'loop-entry' : ''}`}>
              <span className="ctl-trace-node-id">
                {label(step, i)}
                {i === 0 && <em>{t('ctl.traceStart')}</em>}
                {lasso && i === cycleStart && !last && <em>{t('ctl.traceCycleStart')}</em>}
                {last && (i > 0 || lasso) && <em>{endTag(i)}</em>}
              </span>
              {held.length === 0 ? (
                <span className="ctl-trace-empty">{t('ctl.traceEmpty')}</span>
              ) : (
                <ul className="ctl-trace-places">
                  {held.map((cell) => (
                    <li key={cell.name}>
                      <span>{cell.name}</span>
                      <b>{cell.text}</b>
                    </li>
                  ))}
                </ul>
              )}
            </div>
          </li>
        );
      })}
      {infinite && (
        <li className="ctl-trace-loop">
          {!lasso ? t('ctl.traceLoop') : stutters ? t('ctl.traceLoopDeadlock', { node: loopLabel }) : t('ctl.traceLoopFrom', { node: loopLabel })}
        </li>
      )}
    </ol>
  );
}
