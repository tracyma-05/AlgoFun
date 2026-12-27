import { Suspense, useEffect, useState } from 'react';
import { createBrowserRouter, Link, Outlet, RouterProvider, ScrollRestoration, useParams } from 'react-router';
import { AppBar, Box, Button, Drawer, IconButton, Toolbar, Tooltip, Typography, useMediaQuery, type Theme } from '@mui/material';
import { useColorScheme } from '@mui/material/styles';
import DarkModeRounded from '@mui/icons-material/DarkModeRounded';
import LightModeRounded from '@mui/icons-material/LightModeRounded';
import MenuRounded from '@mui/icons-material/MenuRounded';
import { AccountMenu } from './components/AccountMenu.tsx';
import { AppUpdate } from './components/AppUpdate.tsx';
import { Empty, Loading } from './components/Feedback.tsx';
import { Navigation } from './components/Navigation.tsx';
import { Search } from './components/Search.tsx';
import { useDark } from './lib/hooks.ts';
import { AlgorithmPage } from './pages/AlgorithmPage.tsx';
import { OverviewPage } from './pages/OverviewPage.tsx';

const NAVIGATION_WIDTH = 248;

function Shell() {
  const { kind, name } = useParams();
  const current = kind && name ? `${kind}.${name}` : undefined;
  const isWide = useMediaQuery((theme: Theme) => theme.breakpoints.up('md'), { noSsr: true });
  const [isMenuOpen, setMenuOpen] = useState(false);
  const { setMode } = useColorScheme();
  const dark = useDark();
  useEffect(() => setMenuOpen(false), [isWide, current]);
  const scheme = dark ? '切换到浅色' : '切换到深色';
  return (
    <Box sx={{ display: 'flex', flexDirection: 'column', minHeight: '100dvh', height: { md: '100dvh' } }}>
      <AppBar position="sticky" color="inherit" elevation={0} sx={{ borderBottom: 1, borderColor: 'divider', pt: 'env(safe-area-inset-top)' }}>
        <Toolbar variant="dense" sx={{ gap: { xs: 0.5, md: 2 }, minHeight: 56 }}>
          {!isWide && <IconButton edge="start" aria-label="打开算法列表" aria-expanded={isMenuOpen} onClick={() => setMenuOpen(true)}><MenuRounded /></IconButton>}
          <Box component={Link} to="/" aria-label="AlgoFun 首页" sx={{ flex: 'none', display: 'flex', alignItems: 'center', gap: 1, color: 'inherit', textDecoration: 'none', width: { md: NAVIGATION_WIDTH - 32 } }}>
            <Box component="img" src={`${import.meta.env.BASE_URL}favicon.svg`} alt="" sx={{ width: 28, height: 28 }} />
            <Typography component="span" variant="h6" sx={{ display: { xs: 'none', sm: 'block' } }}>AlgoFun</Typography>
          </Box>
          <Box sx={{ flex: 1, display: 'flex', justifyContent: { xs: 'center', md: 'flex-start' } }}><Search /></Box>
          <Tooltip title={scheme}>
            <IconButton aria-label={scheme} onClick={() => setMode(dark ? 'light' : 'dark')}>{dark ? <LightModeRounded /> : <DarkModeRounded />}</IconButton>
          </Tooltip>
          <AccountMenu />
        </Toolbar>
      </AppBar>
      <Box sx={{ flex: 1, minHeight: 0, display: 'flex' }}>
        {isWide ? (
          <Box sx={{ flex: 'none', width: NAVIGATION_WIDTH, overflowY: 'auto', borderRight: 1, borderColor: 'divider', bgcolor: 'background.paper' }}><Navigation current={current} /></Box>
        ) : (
          <Drawer open={isMenuOpen} onClose={() => setMenuOpen(false)} slotProps={{ paper: { sx: { width: 'min(300px, 84vw)', pt: 'env(safe-area-inset-top)' } } }}>
            <Navigation current={current} onOpen={() => setMenuOpen(false)} />
          </Drawer>
        )}
        <Box component="main" sx={{ flex: 1, minWidth: 0, display: 'flex', overflow: { md: 'auto' } }}>
          <Suspense fallback={<Loading />}><Outlet /></Suspense>
        </Box>
      </Box>
      <AppUpdate />
      <ScrollRestoration />
    </Box>
  );
}

// The algorithms may have stopped in the middle of something, so they are loaded anew.
const failed = <Empty title="页面出错了"><Button variant="contained" onClick={() => window.location.reload()}>重新载入</Button></Empty>;

const router = createBrowserRouter(
  [
    {
      element: <Shell />,
      errorElement: failed,
      children: [
        {
          // An error of a page leaves the rest usable.
          errorElement: failed,
          children: [
            { index: true, element: <OverviewPage /> },
            { path: ':kind/:name', element: <AlgorithmPage /> },
            { path: '*', element: <Empty title="没有这个页面"><Button component={Link} to="/">回到首页</Button></Empty> },
          ],
        },
      ],
    },
  ],
  { basename: import.meta.env.BASE_URL.replace(/\/$/, '') || '/' },
);

export const App = () => <RouterProvider router={router} />;
