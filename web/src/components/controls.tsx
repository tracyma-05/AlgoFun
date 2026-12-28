import { useId, useState, type ReactNode } from 'react';
import { Alert, Box, Button, Menu, MenuItem, Slider, TextField, ToggleButton, ToggleButtonGroup, Typography } from '@mui/material';
import ArrowDropDownRounded from '@mui/icons-material/ArrowDropDownRounded';

export function Toolbar({ children, onSubmit }: { children: ReactNode; onSubmit?(): void }) {
  return (
    <Box
      component={onSubmit ? 'form' : 'div'}
      noValidate={onSubmit ? true : undefined}
      onSubmit={onSubmit && ((event: React.FormEvent) => {
        event.preventDefault();
        onSubmit();
      })}
      sx={{ flex: 'none', display: 'flex', flexWrap: 'wrap', alignItems: 'center', columnGap: 2, rowGap: 1.25, px: 2, py: 1.25, borderBottom: 1, borderColor: 'divider' }}
    >
      {children}
    </Box>
  );
}

export const Buttons = ({ children }: { children: ReactNode }) => <Box sx={{ display: 'flex', flexWrap: 'wrap', gap: 1 }}>{children}</Box>;

/** The buttons below a board. */
export const Pad = ({ label, children }: { label: string; children: ReactNode }) => (
  <Box role="group" aria-label={label} sx={{ flex: 'none', display: 'flex', flexWrap: 'wrap', justifyContent: 'center', gap: 0.75, minHeight: 53, px: 2, py: 1, borderTop: 1, borderColor: 'divider' }}>{children}</Box>
);

export const PadButton = ({ children, onClick, isFaded, isOn }: { children: ReactNode; onClick(): void; isFaded?: boolean; isOn?: boolean }) => (
  <Button color={isOn ? 'primary' : 'inherit'} variant={isOn ? 'contained' : 'outlined'} aria-pressed={isOn} onClick={onClick} sx={{ minWidth: 40, px: 1, opacity: isFaded ? 0.45 : 1 }}>{children}</Button>
);

export const Hint = ({ children }: { children: ReactNode }) => <Typography variant="caption" color="textSecondary">{children}</Typography>;

export const Problem = ({ children }: { children: string | null }) => children && <Alert severity="error" sx={{ py: 0 }}>{children}</Alert>;

interface AmountProps {
  label: string;
  value: number;
  min: number;
  max: number;
  step: number;
  width?: number;
  onChange(value: number): void;
}

/** A number that is picked with a slider. */
export function Amount({ label, value, min, max, step, width = 130, onChange }: AmountProps) {
  const id = useId();
  const digits = (String(step).split('.')[1] ?? '').length;
  return (
    <Box sx={{ display: 'flex', alignItems: 'center', gap: 1.25 }}>
      <Typography id={id} variant="body2" color="textSecondary" sx={{ whiteSpace: 'nowrap' }}>{label}</Typography>
      <Slider size="small" aria-labelledby={id} value={value} min={min} max={max} step={step} onChange={(_, to) => onChange(to as number)} sx={{ width }} />
      <Typography variant="body2" aria-hidden sx={{ minWidth: `${Math.max(max.toFixed(digits).length, min.toFixed(digits).length)}ch`, fontVariantNumeric: 'tabular-nums' }}>
        {value.toFixed(digits)}
      </Typography>
    </Box>
  );
}

interface ChoiceProps<T extends string | number> {
  label: string;
  value: T;
  options: readonly (readonly [value: T, label: string, about?: string])[];
  onChange(value: T): void;
  width?: number;
}

export function Choice<T extends string | number>({ label, value, options, onChange, width }: ChoiceProps<T>) {
  return (
    <TextField
      select
      label={label}
      value={value}
      onChange={(event) => onChange(event.target.value as T)}
      slotProps={{ select: { renderValue: (shown) => options.find((o) => o[0] === shown)?.[1], MenuProps: { slotProps: { paper: { sx: { maxHeight: 360 } } } } } }}
      sx={{ minWidth: width ?? 90 }}
    >
      {options.map(([option, name, about]) => (
        <MenuItem key={option} value={option} sx={{ display: 'block' }}>
          {name}
          {about && <Typography variant="caption" color="textSecondary" sx={{ display: 'block' }}>{about}</Typography>}
        </MenuItem>
      ))}
    </TextField>
  );
}

/** One of a few, all of them visible. */
export function Segments<T extends string>({ label, value, options, onChange }: Omit<ChoiceProps<T>, 'width'>) {
  return (
    <ToggleButtonGroup exclusive size="small" aria-label={label} value={value} onChange={(_, to: T | null) => to !== null && onChange(to)}>
      {options.map(([option, name]) => <ToggleButton key={option} value={option} sx={{ py: 0.5, textTransform: 'none' }}>{name}</ToggleButton>)}
    </ToggleButtonGroup>
  );
}

/** A button that opens a list of things to do. */
export function Picks({ label, options, onPick }: { label: string; options: readonly string[]; onPick(index: number): void }) {
  const [anchor, setAnchor] = useState<HTMLElement | null>(null);
  const id = useId();
  return (
    <>
      <Button color="inherit" variant="outlined" endIcon={<ArrowDropDownRounded />} aria-haspopup="menu" aria-expanded={anchor !== null} aria-controls={anchor ? id : undefined} onClick={(event) => setAnchor(event.currentTarget)}>
        {label}
      </Button>
      <Menu id={id} open={anchor !== null} anchorEl={anchor} onClose={() => setAnchor(null)}>
        {options.map((option, i) => (
          <MenuItem
            key={option}
            onClick={() => {
              setAnchor(null);
              onPick(i);
            }}
          >
            {option}
          </MenuItem>
        ))}
      </Menu>
    </>
  );
}
