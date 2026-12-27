import { memo } from 'react';
import { Box, Typography } from '@mui/material';
import type { Entry } from '../engine/types.ts';

const Heading = ({ children }: { children: string }) => <Typography component="h3" variant="subtitle2" sx={{ mt: 2, mb: 0.5 }}>{children}</Typography>;

/** What is worth knowing about an algorithm. */
export const Guide = memo(({ entry }: { entry: Entry }) => (
  <>
    <Typography component="h2" variant="subtitle1" sx={{ fontWeight: 600 }}>{entry.name}</Typography>
    <Typography variant="body2" color="textSecondary" lang="en">{entry.english}</Typography>
    <Typography variant="body2" sx={{ mt: 1 }}>{entry.summary}</Typography>
    <Heading>复杂度与特点</Heading>
    <Box component="dl" sx={{ m: 0 }}>
      {entry.facts.map(([name, value]) => (
        <Box key={name} sx={{ display: 'flex', justifyContent: 'space-between', gap: 2, py: 0.75, borderBottom: 1, borderColor: 'divider' }}>
          <Typography component="dt" variant="body2" color="textSecondary" sx={{ flex: 'none', maxWidth: 130 }}>{name}</Typography>
          <Typography component="dd" variant="body2" sx={{ m: 0, minWidth: 0, textAlign: 'right' }}>{value}</Typography>
        </Box>
      ))}
    </Box>
    {entry.sections.map(([title, text]) => (
      <Box key={title}>
        <Heading>{title}</Heading>
        <Typography variant="body2" sx={{ lineHeight: 1.75 }}>{text}</Typography>
      </Box>
    ))}
  </>
));
