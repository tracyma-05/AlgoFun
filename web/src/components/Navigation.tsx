import { Fragment, memo, useEffect, useRef, useState } from 'react';
import { Link } from 'react-router';
import { Collapse, List, ListItemButton, ListItemIcon, ListItemText, ListSubheader } from '@mui/material';
import ExpandMoreRounded from '@mui/icons-material/ExpandMoreRounded';
import type { Category } from '../engine/types.ts';
import { countOf, pathOf } from '../lib/catalog.ts';
import { useCatalog } from '../lib/hooks.ts';
import { CATEGORY_ICONS } from './icons.tsx';

interface NavigationProps {
  /** The algorithm that is open. */
  current: string | undefined;
  onOpen?(): void;
}

/** All categories; the opened ones show their algorithms. */
export const Navigation = memo(({ current, onOpen }: NavigationProps) => {
  const catalog = useCatalog();
  const own = current ? catalog.find(current)?.category.id : undefined;
  const [opened, setOpened] = useState<string | undefined>(own);
  useEffect(() => setOpened(own), [own]);
  return (
    <List component="nav" aria-label="算法" dense disablePadding sx={{ py: 1 }}>
      {catalog.categories.map((category) => {
        const isOpen = opened === category.id;
        return (
          <Fragment key={category.id}>
            <ListItemButton aria-expanded={isOpen} onClick={() => setOpened(isOpen ? undefined : category.id)} sx={{ borderRadius: 0.8, mx: 1 }}>
              <ListItemIcon sx={{ minWidth: 34, color: category.id === own ? 'primary.main' : undefined, '& svg': { fontSize: 20 } }}>{CATEGORY_ICONS[category.id]}</ListItemIcon>
              <ListItemText primary={category.name} slotProps={{ primary: { sx: { fontWeight: category.id === own ? 600 : 500 } } }} />
              <ListItemText secondary={countOf(category)} sx={{ flex: 'none', mr: 0.5 }} />
              <ExpandMoreRounded fontSize="small" sx={{ color: 'text.secondary', transform: isOpen ? 'rotate(180deg)' : undefined, transition: 'transform .15s' }} />
            </ListItemButton>
            <Collapse in={isOpen} unmountOnExit timeout={150}><Entries category={category} current={current} onOpen={onOpen} /></Collapse>
          </Fragment>
        );
      })}
    </List>
  );
});

function Entries({ category, current, onOpen }: NavigationProps & { category: Category }) {
  const active = useRef<HTMLAnchorElement>(null);
  useEffect(() => {
    // New browsers answer with a promise, which must not be returned to React.
    active.current?.scrollIntoView({ block: 'nearest' });
  }, [current]);
  return category.groups.map((group) => (
    <List
      key={group.name}
      dense
      disablePadding
      subheader={category.groups.length > 1 ? <ListSubheader disableSticky sx={{ lineHeight: '28px', pl: 5.25, bgcolor: 'transparent', fontSize: 12 }}>{group.name}</ListSubheader> : undefined}
    >
      {group.entries.map((entry) => {
        const isCurrent = entry.id === current;
        return (
          <ListItemButton
            key={entry.id}
            ref={isCurrent ? active : undefined}
            component={Link}
            to={pathOf(entry.id)}
            selected={isCurrent}
            aria-current={isCurrent ? 'page' : undefined}
            onClick={onOpen}
            sx={{ borderRadius: 0.8, mx: 1, py: 0.25, pl: 5.25 }}
          >
            <ListItemText primary={entry.name} />
          </ListItemButton>
        );
      })}
    </List>
  ));
}
