// The preview page's theme choice beyond the library's persisted modes. Amber is
// an explicit built-in, not a ThemeMode (see amber.tokens.json), so the page
// records that one choice itself and restores it right after themeBootScript.
export const DEV_AMBER_KEY = 'sv-dev:amber';

export const devAmberBootScript = `(function () { try {
  if (window.localStorage.getItem('${DEV_AMBER_KEY}') === '1') {
    document.documentElement.setAttribute('data-theme', 'amber');
  }
} catch (e) {} })();`;
