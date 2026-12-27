import { StrictMode, type ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import { Button, CssBaseline, Typography } from '@mui/material';
import { ThemeProvider } from '@mui/material/styles';
import { startSession } from './auth/session.ts';
import { Empty } from './components/Feedback.tsx';
import { SignInPage } from './pages/SignInPage.tsx';
import { AccountContext, CatalogContext } from './lib/hooks.ts';
import { theme } from './theme.ts';

const root = createRoot(document.getElementById('root')!);

const show = (content: ReactNode) =>
  root.render(
    <StrictMode>
      <ThemeProvider theme={theme} defaultMode="system">
        <CssBaseline enableColorScheme />
        {content}
      </ThemeProvider>
    </StrictMode>,
  );

try {
  const { account, problem } = await startSession();
  if (account) {
    // Nothing of the algorithms is loaded before the sign-in.
    const [{ App }, { call, startEngine }, { Catalog }] = await Promise.all([import('./App.tsx'), import('./engine/index.ts'), import('./lib/catalog.ts')]);
    await startEngine();
    show(<AccountContext value={account}><CatalogContext value={new Catalog(call('catalog', {}))}><App /></CatalogContext></AccountContext>);
  } else {
    show(<SignInPage problem={problem} />);
  }
} catch (error) {
  show(
    <Empty title="算法没有载入">
      <Typography variant="body2" color="textSecondary">{error instanceof Error ? error.message : String(error)}</Typography>
      <Button variant="contained" onClick={() => window.location.reload()}>重试</Button>
    </Empty>,
  );
}
