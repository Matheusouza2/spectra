import React, { useState } from 'react';
import { useI18n } from '../i18n/I18nContext';

const scripts = import.meta.glob('../../examples/msl/*.mercury', {
  eager: true,
  query: '?raw',
  import: 'default',
});

const examples = Object.keys(scripts).sort().map((path) => {
  const file = path.split('/').pop();
  return { id: file.split('_')[0], script: scripts[path] };
});

export default function WelcomeExamples({ onOpen, loading }) {
  const { t } = useI18n();
  const [previewId, setPreviewId] = useState(null);

  return (
    <div>
      {loading && <p className="welcome-examples-status" role="status">{t('app.processing')}</p>}
      <ul className="welcome-examples" aria-busy={loading}>
        {examples.map(({ id, script }) => {
          const name = t(`app.examples.${id}`);
          const expanded = previewId === id;
          return (
            <li key={id}>
              <button
                type="button"
                className="welcome-example-open"
                disabled={loading}
                onClick={() => onOpen(script)}
              >
                {name}
              </button>
              <button
                type="button"
                className="welcome-example-preview"
                aria-expanded={expanded}
                aria-label={t(expanded ? 'app.hideExampleScriptFor' : 'app.exampleScriptFor', { name })}
                onClick={() => setPreviewId(expanded ? null : id)}
              >
                {t(expanded ? 'app.hideExampleScript' : 'app.exampleScript')}
              </button>
              {expanded && <pre tabIndex={0}><code>{script}</code></pre>}
            </li>
          );
        })}
      </ul>
    </div>
  );
}
