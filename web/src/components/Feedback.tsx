import type { ReactNode } from 'react';
import { Box, CircularProgress, Typography } from '@mui/material';

export const Loading = () => (
  <Box role="status" aria-label="正在载入" sx={{ display: 'grid', placeItems: 'center', minHeight: 240, flex: 1 }}><CircularProgress /></Box>
);

export const Empty = ({ title, children }: { title: string; children?: ReactNode }) => (
  <Box sx={{ display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 1.5, width: 1, py: 10, px: 2, textAlign: 'center' }}>
    <Typography component="h1" variant="h6">{title}</Typography>
    {children}
  </Box>
);
