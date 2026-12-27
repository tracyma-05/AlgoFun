import { StrictMode, type ReactNode } from 'react';
import { createRoot } from 'react-dom/client';
import { Button, CssBaseline, Typography } from '@mui/material';
import { ThemeProvider } from '@mui/material/styles';
import { App } from './App.tsx';
import { Empty } from './components/Feedback.tsx';
import { call, startEngine } from './engine/index.ts';
import { Catalog } from './lib/catalog.ts';
import { CatalogContext } from './lib/hooks.ts';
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
  await startEngine();
  show(<CatalogContext value={new Catalog(call('catalog', {}))}><App /></CatalogContext>);
} catch (error) {
  show(
    <Empty title="算法没有载入">
      <Typography variant="body2" color="textSecondary">{error instanceof Error ? error.message : String(error)}</Typography>
      <Button variant="contained" onClick={() => window.location.reload()}>重试</Button>
    </Empty>,
  );
}
