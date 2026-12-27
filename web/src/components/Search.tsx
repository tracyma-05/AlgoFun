import { useEffect, useRef, useState } from 'react';
import { useNavigate } from 'react-router';
import { Autocomplete, Box, InputAdornment, TextField, Typography } from '@mui/material';
import SearchRounded from '@mui/icons-material/SearchRounded';
import { pathOf, type Found } from '../lib/catalog.ts';
import { useCatalog } from '../lib/hooks.ts';

const isTyping = (target: EventTarget | null) => target instanceof HTMLElement && (target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName));

/** Finds an algorithm by its name or by what it does. The key / leads here. */
export function Search() {
  const catalog = useCatalog();
  const navigate = useNavigate();
  const input = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState('');
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      if (event.key !== '/' || event.ctrlKey || event.altKey || event.metaKey || isTyping(event.target)) return;
      event.preventDefault();
      input.current?.focus();
    };
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);
  return (
    <Autocomplete<Found>
      value={null}
      inputValue={query}
      onInputChange={(_, to, reason) => setQuery(reason === 'selectOption' ? '' : to)}
      onChange={(_, found) => {
        if (!found) return;
        void navigate(pathOf(found.entry.id));
        input.current?.blur();
      }}
      options={catalog.all}
      filterOptions={(_, { inputValue }) => [...catalog.search(inputValue)]}
      getOptionLabel={({ entry }) => entry.name}
      getOptionKey={({ entry }) => entry.id}
      isOptionEqualToValue={(a, b) => a.entry.id === b.entry.id}
      noOptionsText="没有找到，换个词试试"
      blurOnSelect
      autoHighlight
      forcePopupIcon={false}
      sx={{ width: 1, maxWidth: 420 }}
      renderOption={({ key, ...props }, { entry, category }) => (
        <Box component="li" key={key} {...props} sx={{ gap: 1.5 }}>
          <Box sx={{ flex: 1, minWidth: 0 }}>
            <Typography variant="body2">{entry.name}</Typography>
            <Typography variant="caption" color="textSecondary" noWrap component="div">{entry.summary}</Typography>
          </Box>
          <Typography variant="caption" color="textSecondary" sx={{ flex: 'none' }}>{category.name}</Typography>
        </Box>
      )}
      renderInput={(params) => (
        <TextField
          {...params}
          placeholder="搜索算法"
          slotProps={{
            ...params.slotProps,
            input: { ...params.slotProps.input, startAdornment: <InputAdornment position="start" sx={{ ml: 0.5 }}><SearchRounded fontSize="small" /></InputAdornment> },
            htmlInput: { ...params.slotProps.htmlInput, ref: join(params.slotProps.htmlInput.ref, input), 'aria-label': '搜索算法，按 / 到这里', enterKeyHint: 'search' },
          }}
        />
      )}
    />
  );
}

type AnyRef = React.Ref<HTMLInputElement> | undefined;

/** The field belongs to the list of matches and to us. */
function join(...refs: AnyRef[]) {
  return (element: HTMLInputElement | null) => {
    for (const ref of refs) {
      if (typeof ref === 'function') ref(element);
      else if (ref) ref.current = element;
    }
  };
}
