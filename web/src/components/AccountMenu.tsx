import { useContext, useState } from 'react';
import { IconButton, ListItemIcon, ListItemText, Menu, MenuItem, Tooltip } from '@mui/material';
import AccountCircleRounded from '@mui/icons-material/AccountCircleRounded';
import LogoutRounded from '@mui/icons-material/LogoutRounded';
import { signOut } from '../auth/session.ts';
import { AccountContext } from '../lib/hooks.ts';

export function AccountMenu() {
  const account = useContext(AccountContext);
  const [anchor, setAnchor] = useState<HTMLElement | null>(null);
  if (!account) return null;
  return (
    <>
      <Tooltip title={account.name}>
        <IconButton aria-label={`账号：${account.name}`} aria-haspopup="menu" aria-expanded={anchor !== null} onClick={(event) => setAnchor(event.currentTarget)}><AccountCircleRounded /></IconButton>
      </Tooltip>
      <Menu anchorEl={anchor} open={anchor !== null} onClose={() => setAnchor(null)}>
        <MenuItem disabled sx={{ maxWidth: 280 }}><ListItemText primary={account.name} slotProps={{ primary: { noWrap: true } }} /></MenuItem>
        <MenuItem onClick={() => { setAnchor(null); void signOut(); }}><ListItemIcon><LogoutRounded fontSize="small" /></ListItemIcon>退出登录</MenuItem>
      </Menu>
    </>
  );
}
