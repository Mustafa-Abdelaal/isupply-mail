import { createInstance, type i18n } from 'i18next';
import { initReactI18next } from 'react-i18next';
import ar from './ar.json';
import en from './en.json';

export type Locale = 'en' | 'ar';

export function pickLocale(language: string): Locale {
  return language.toLowerCase().split('-')[0] === 'ar' ? 'ar' : 'en';
}

/** Builds the translator for a browser language and sets the document's language and direction. */
export function setupI18n(language: string): i18n {
  const locale = pickLocale(language);
  const instance = createInstance();
  void instance.use(initReactI18next).init({
    lng: locale,
    fallbackLng: 'en',
    resources: { en: { translation: en }, ar: { translation: ar } },
    interpolation: { escapeValue: false },
    initAsync: false,
  });
  document.documentElement.lang = locale;
  document.documentElement.dir = instance.dir(locale);
  document.title = instance.t('app.name');
  return instance;
}
