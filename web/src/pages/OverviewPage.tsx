import { Link } from 'react-router';
import { Box, Chip, Paper, Tooltip, Typography } from '@mui/material';
import { CATEGORY_ICONS } from '../components/icons.tsx';
import type { Category } from '../engine/types.ts';
import { countOf, pathOf } from '../lib/catalog.ts';
import { useCatalog, useTitle } from '../lib/hooks.ts';

function Card({ category }: { category: Category }) {
  return (
    <Paper component="section" variant="outlined" aria-labelledby={category.id} sx={{ p: 2, borderRadius: 1.4 }}>
      <Box sx={{ display: 'flex', flexWrap: 'wrap', alignItems: 'center', columnGap: 1, rowGap: 0.25, mb: 1.5 }}>
        <Box sx={{ display: 'flex', color: 'primary.main' }}>{CATEGORY_ICONS[category.id]}</Box>
        <Typography id={category.id} component="h2" variant="subtitle1" sx={{ fontWeight: 600 }}>{category.name}</Typography>
        <Typography variant="body2" color="textSecondary">{countOf(category)} 个</Typography>
        <Typography variant="body2" color="textSecondary" sx={{ flexBasis: { xs: '100%', md: 'auto' } }}>{category.summary}</Typography>
      </Box>
      {category.groups.map((group) => (
        <Box key={group.name} sx={{ display: 'flex', flexDirection: { xs: 'column', sm: 'row' }, columnGap: 1.5, rowGap: 0.5, '& + &': { mt: 1.25 } }}>
          <Typography component="h3" variant="body2" color="textSecondary" sx={{ flex: 'none', width: 104, pt: { sm: 0.75 } }}>{group.name}</Typography>
          <Box component="ul" sx={{ display: 'flex', flexWrap: 'wrap', gap: 1, m: 0, p: 0, listStyle: 'none' }}>
            {group.entries.map((entry) => (
              <li key={entry.id}>
                <Tooltip describeChild title={entry.summary}>
                  <Chip component={Link} to={pathOf(entry.id)} clickable variant="outlined" label={entry.name} sx={{ borderRadius: 0.8, '&:hover': { borderColor: 'primary.main' } }} />
                </Tooltip>
              </li>
            ))}
          </Box>
        </Box>
      ))}
    </Paper>
  );
}

/** All categories with their algorithms. */
export function OverviewPage() {
  const catalog = useCatalog();
  useTitle(null);
  return (
    <Box sx={{ width: 1, maxWidth: 1180, mx: 'auto', p: { xs: 2, md: 3 }, display: 'flex', flexDirection: 'column', gap: 2 }}>
      <Box>
        <Typography component="h1" variant="h5" sx={{ fontWeight: 600 }}>看得见的算法</Typography>
        <Typography variant="body2" color="textSecondary">{catalog.categories.length} 类，{catalog.all.length} 个。选一个，一步步看它怎么工作。</Typography>
      </Box>
      {catalog.categories.map((category) => <Card key={category.id} category={category} />)}
    </Box>
  );
}
