import { memo, type ReactNode } from 'react';
import { Box, IconButton, MenuItem, Select, Slider, Tooltip, Typography } from '@mui/material';
import CheckCircleRounded from '@mui/icons-material/CheckCircleRounded';
import FirstPageRounded from '@mui/icons-material/FirstPageRounded';
import LastPageRounded from '@mui/icons-material/LastPageRounded';
import NavigateBeforeRounded from '@mui/icons-material/NavigateBeforeRounded';
import NavigateNextRounded from '@mui/icons-material/NavigateNextRounded';
import PauseRounded from '@mui/icons-material/PauseRounded';
import PlayArrowRounded from '@mui/icons-material/PlayArrowRounded';
import WarningAmberRounded from '@mui/icons-material/WarningAmberRounded';
import type { Legend } from '../engine/types.ts';
import { roleColor } from '../lib/colors.ts';
import type { Film } from '../lib/film.ts';
import { useDark } from '../lib/hooks.ts';
import { settings, SPEEDS } from '../lib/settings.ts';
import { useStore } from '../lib/store.ts';

/** What the colors of a picture mean. */
const Colors = memo(({ legend }: { legend: Legend }) => {
  const dark = useDark();
  if (!legend.length) return null;
  return (
    <Box component="ul" aria-label="图例" sx={{ flex: 'none', display: 'flex', flexWrap: 'wrap', columnGap: 2, rowGap: 0.5, m: 0, px: 2, py: 1, listStyle: 'none', bgcolor: 'background.paper' }}>
      {legend.map(([role, text]) => (
        <Typography key={role} component="li" variant="caption" color="textSecondary" sx={{ display: 'flex', alignItems: 'center', gap: 0.75 }}>
          <Box sx={{ width: 11, height: 11, borderRadius: 0.4, bgcolor: roleColor(role, dark), border: 1, borderColor: role === 'black' && dark ? 'text.secondary' : 'transparent' }} />
          {text}
        </Typography>
      ))}
    </Box>
  );
});

const NO_LEGEND: Legend = [];

export const FilmLegend = ({ film }: { film: Film }) => <Colors legend={useStore(film).opened?.legend ?? NO_LEGEND} />;

export type Tone = 'step' | 'done' | 'problem';

/** A line about what the picture shows; `aside` is at the right end. */
export function Note({ tone = 'step', children, aside, quiet }: { tone?: Tone; children: ReactNode; aside?: ReactNode; quiet?: boolean }) {
  return (
    <Box sx={{ flex: 'none', display: 'flex', alignItems: 'center', gap: 1, minHeight: 40, px: 2, py: 0.75, borderTop: 1, borderColor: 'divider' }}>
      {tone === 'done' && <CheckCircleRounded color="success" fontSize="small" />}
      {tone === 'problem' && <WarningAmberRounded color="error" fontSize="small" />}
      {/* While it plays, a screen reader could not keep up. */}
      <Typography variant="body2" role="status" aria-live={quiet ? 'off' : 'polite'} color={tone === 'problem' ? 'error' : 'textPrimary'} sx={{ flex: 1, minWidth: 0 }}>{children}</Typography>
      {aside && <Typography variant="body2" color="textSecondary" sx={{ flex: 'none', fontVariantNumeric: 'tabular-nums' }}>{aside}</Typography>}
    </Box>
  );
}

/** What happens in the step that is shown; at the end, what came out. */
export function FilmNote({ film, aside }: { film: Film; aside?: string }) {
  const { step, opened, isAtEnd, isPlaying } = useStore(film);
  const isDone = isAtEnd && !!opened?.result;
  const counts =
    step && 'counts' in step && opened
      ? (['比较', '写入'] as const).flatMap((name, i) => (opened.totals[i] > 0 ? [`${name} ${step.counts[i]} 次`] : [])).join(' · ')
      : aside;
  return <Note tone={isDone ? 'done' : 'step'} aside={counts} quiet={isPlaying}>{isDone ? opened.result : step?.note}</Note>;
}

export function Transport({ film }: { film: Film }) {
  const { at, len, isAtEnd, isPlaying } = useStore(film);
  const { speed } = useStore(settings).values;
  const button = (label: string, icon: ReactNode, onClick: () => void, disabled: boolean) => (
    <Tooltip title={label}>
      <span><IconButton size="small" aria-label={label} disabled={disabled} onClick={onClick}>{icon}</IconButton></span>
    </Tooltip>
  );
  const isAtStart = at === 0;
  const play = isPlaying ? '暂停（空格）' : '播放（空格）';
  return (
    <Box
      role="group"
      aria-label="播放控制"
      sx={{ flex: 'none', display: 'flex', flexWrap: { xs: 'wrap', sm: 'nowrap' }, alignItems: 'center', columnGap: 0.5, px: 1.5, py: 0.75, borderTop: 1, borderColor: 'divider', bgcolor: 'background.default', position: { xs: 'sticky', md: 'static' }, bottom: 0, zIndex: 1, pb: { xs: 'calc(6px + env(safe-area-inset-bottom))', md: 0.75 } }}
    >
      {button('回到开头（Home）', <FirstPageRounded />, () => film.seek(0), isAtStart)}
      {button('上一步（←）', <NavigateBeforeRounded />, () => film.seek(at - 1), isAtStart)}
      <Tooltip title={play}>
        <IconButton aria-label={play} onClick={() => film.toggle()} sx={{ bgcolor: 'primary.main', color: 'primary.contrastText', '&:hover': { bgcolor: 'primary.dark' }, p: 0.75 }}>
          {isPlaying ? <PauseRounded /> : <PlayArrowRounded />}
        </IconButton>
      </Tooltip>
      {button('下一步（→）', <NavigateNextRounded />, () => film.seek(at + 1), isAtEnd)}
      {button('到结尾（End）', <LastPageRounded />, () => film.seek(len - 1), isAtEnd)}
      <Slider size="small" aria-label="步骤" value={at} min={0} max={Math.max(len - 1, 1)} onChange={(_, to) => film.seek(to as number)} sx={{ flex: { xs: '1 1 100%', sm: 1 }, order: { xs: -1, sm: 0 }, minWidth: 60, mx: { xs: 1, sm: 1.5 } }} />
      <Typography variant="body2" color="textSecondary" sx={{ flex: 'none', ml: { xs: 'auto', sm: 0 }, fontVariantNumeric: 'tabular-nums' }}>{at} / {len - 1}</Typography>
      <Select size="small" variant="standard" disableUnderline value={speed} onChange={(event) => settings.set({ speed: Number(event.target.value) })} inputProps={{ 'aria-label': '速度' }} sx={{ ml: 1.5, fontSize: 14 }}>
        {SPEEDS.map((value) => <MenuItem key={value} value={value}>{value}×</MenuItem>)}
      </Select>
    </Box>
  );
}
