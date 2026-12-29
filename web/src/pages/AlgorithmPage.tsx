import { lazy, Suspense, useMemo, type ComponentType } from 'react';
import { Link, useParams } from 'react-router';
import { Box, Button, IconButton, Tooltip, Typography, useMediaQuery, type Theme } from '@mui/material';
import MenuBookRounded from '@mui/icons-material/MenuBookRounded';
import { Empty, Loading } from '../components/Feedback.tsx';
import { Guide } from '../components/Guide.tsx';
import { call } from '../engine/index.ts';
import type { Page } from '../engine/types.ts';
import type { Found } from '../lib/catalog.ts';
import { useCatalog, useTitle } from '../lib/hooks.ts';
import { settings } from '../lib/settings.ts';
import { useStore } from '../lib/store.ts';
import type { PageProps } from './props.ts';

const PAGES: { [K in Page['kind']]: ComponentType<PageProps<K>> } = {
  sort: lazy(() => import('./SortPage.tsx')),
  method: lazy(() => import('./MethodPage.tsx')),
  structure: lazy(() => import('./StructurePage.tsx')),
  graph: lazy(() => import('./GraphPage.tsx')),
  plane: lazy(() => import('./PlanePage.tsx')),
  fractal: lazy(() => import('./FractalPage.tsx')),
  maze: lazy(() => import('./MazePage.tsx')),
  mines: lazy(() => import('./MinesPage.tsx')),
  life: lazy(() => import('./LifePage.tsx')),
  calendar: lazy(() => import('./CalendarPage.tsx')),
  lights: lazy(() => import('./LightsPage.tsx')),
  sudoku: lazy(() => import('./SudokuPage.tsx')),
  guess: lazy(() => import('./GuessPage.tsx')),
  gomoku: lazy(() => import('./GomokuPage.tsx')),
  xiangqi: lazy(() => import('./XiangqiPage.tsx')),
  go: lazy(() => import('./GoPage.tsx')),
};

/** These keep their data from one algorithm to the next, to compare them. */
const KEEPS_DATA: ReadonlySet<Page['kind']> = new Set(['sort', 'plane']);

export function AlgorithmPage() {
  const { kind, name } = useParams();
  const found = useCatalog().find(`${kind}.${name}`);
  if (!found) return <Empty title="没有这个算法"><Button component={Link} to="/">看看有哪些</Button></Empty>;
  return <Algorithm found={found} />;
}

function Algorithm({ found: { category, entry } }: { found: Found }) {
  const { id } = entry;
  const page = useMemo(() => call('page', { id }), [id]);
  const Content = PAGES[page.kind] as ComponentType<{ id: string; page: Page }>;
  // Below this width the guide is under the picture and always there.
  const hasPanel = useMediaQuery((theme: Theme) => theme.breakpoints.up('lg'), { noSsr: true });
  const { guide } = useStore(settings).values;
  useTitle(entry.name);
  const toggle = guide ? '收起说明' : '显示说明';
  return (
    <Box sx={{ flex: 1, minWidth: 0, minHeight: 0, display: 'flex' }}>
      <Box sx={{ flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column', overflow: { md: 'auto' } }}>
        <Box sx={{ flex: 'none', display: 'flex', alignItems: 'center', gap: 1.5, px: 2, minHeight: 52, borderBottom: 1, borderColor: 'divider' }}>
          <Typography component="h1" variant="h6" noWrap>{entry.name}</Typography>
          <Typography variant="body2" color="textSecondary" noWrap sx={{ flex: 1 }}>{category.name} · {entry.english}</Typography>
          {hasPanel && (
            <Tooltip title={toggle}>
              <IconButton aria-label={toggle} aria-expanded={guide} color={guide ? 'primary' : 'default'} onClick={() => settings.set({ guide: !guide })}><MenuBookRounded /></IconButton>
            </Tooltip>
          )}
        </Box>
        <Suspense fallback={<Loading />}>
          {/* As high as the window: the guide is reached by scrolling. */}
          <Box sx={{ flex: { md: 'none', lg: 1 }, height: { md: 'calc(100% - 53px)', lg: 'auto' }, minHeight: { lg: 0 }, display: 'flex', flexDirection: 'column' }}>
            <Content key={KEEPS_DATA.has(page.kind) ? page.kind : id} id={id} page={page} />
          </Box>
        </Suspense>
        {!hasPanel && <Box component="aside" aria-label="说明" sx={{ p: 2, pb: 4, borderTop: 1, borderColor: 'divider', bgcolor: 'background.paper' }}><Guide entry={entry} /></Box>}
      </Box>
      {hasPanel && guide && (
        <Box component="aside" aria-label="说明" tabIndex={0} sx={{ flex: 'none', width: 316, overflow: 'auto', p: 2, borderLeft: 1, borderColor: 'divider', bgcolor: 'background.paper' }}><Guide entry={entry} /></Box>
      )}
    </Box>
  );
}
