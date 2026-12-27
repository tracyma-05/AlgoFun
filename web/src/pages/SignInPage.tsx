import { useState } from 'react';
import { Alert, Box, Button, Typography } from '@mui/material';
import { signIn } from '../auth/session.ts';
import { AppUpdate } from '../components/AppUpdate.tsx';

export function SignInPage({ problem }: { problem?: string }) {
  const [isLeaving, setLeaving] = useState(false);
  const [message, setMessage] = useState(problem);
  const start = async () => {
    setLeaving(true);
    setMessage(undefined);
    try {
      await signIn();
    } catch {
      setMessage('连不上登录服务，请检查网络后再试');
      setLeaving(false);
    }
  };
  return (
    <Box component="main" sx={{ minHeight: '100dvh', display: 'flex', flexDirection: 'column', alignItems: 'center', justifyContent: 'center', gap: 2, p: 3, textAlign: 'center' }}>
      <Box component="img" src={`${import.meta.env.BASE_URL}favicon.svg`} alt="" sx={{ width: 72, height: 72 }} />
      <Typography component="h1" variant="h5">AlgoFun</Typography>
      <Typography color="textSecondary">看得见的算法，登录后查看</Typography>
      {message && <Alert severity="error" sx={{ textAlign: 'left' }}>{message}</Alert>}
      <Button variant="contained" size="large" loading={isLeaving} onClick={() => void start()}>登录</Button>
      {/* Only for whoever has the page installed already: it would load everything for a visitor. */}
      {navigator.serviceWorker?.controller && <AppUpdate />}
    </Box>
  );
}
