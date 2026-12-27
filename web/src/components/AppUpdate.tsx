import { useEffect } from 'react';
import { Button, Snackbar } from '@mui/material';
import { useRegisterSW } from 'virtual:pwa-register/react';

const CHECK_EVERY = 60 * 60 * 1000;

/** Offers a new version once it has been loaded. */
export function AppUpdate() {
  const { needRefresh: [isAvailable, setAvailable], updateServiceWorker } = useRegisterSW();
  // An installed app can stay open for days, so it looks for a new version when it comes back to the front.
  useEffect(() => {
    let last = Date.now();
    const check = () => {
      if (document.visibilityState !== 'visible' || Date.now() - last < CHECK_EVERY) return;
      last = Date.now();
      void navigator.serviceWorker?.getRegistration().then((registration) => registration?.update()).catch(() => undefined);
    };
    document.addEventListener('visibilitychange', check);
    return () => document.removeEventListener('visibilitychange', check);
  }, []);
  return (
    <Snackbar
      open={isAvailable}
      message="有新版本"
      action={
        <>
          <Button color="inherit" onClick={() => setAvailable(false)}>以后</Button>
          <Button color="inherit" onClick={() => void updateServiceWorker(true)}>更新</Button>
        </>
      }
      anchorOrigin={{ vertical: 'bottom', horizontal: 'center' }}
      sx={{ bottom: { xs: 88, md: 24 } }}
    />
  );
}
