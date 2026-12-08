import { cleanup, render, screen } from '@testing-library/react';
import { I18nextProvider } from 'react-i18next';
import { afterEach, describe, expect, it } from 'vitest';
import { App } from './App';
import { setupI18n } from './i18n';
import ar from './i18n/ar.json';
import en from './i18n/en.json';

function renderIn(language: string) {
  render(
    <I18nextProvider i18n={setupI18n(language)}>
      <App />
    </I18nextProvider>,
  );
}

afterEach(cleanup);

// T01-AC2
describe('app name', () => {
  it('t01_ac2 shows the English catalogue name, left to right', () => {
    renderIn('en-US');
    expect(screen.getByRole('heading').textContent).toBe(en.app.name);
    expect(document.documentElement.lang).toBe('en');
    expect(document.documentElement.dir).toBe('ltr');
  });

  it('t01_ac2 shows the Arabic catalogue name, right to left', () => {
    renderIn('ar-EG');
    expect(screen.getByRole('heading').textContent).toBe(ar.app.name);
    expect(ar.app.name).not.toBe(en.app.name);
    expect(document.documentElement.lang).toBe('ar');
    expect(document.documentElement.dir).toBe('rtl');
  });
});
