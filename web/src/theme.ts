import { createTheme } from '@mui/material/styles';
import { DARK, LIGHT, type Palette } from './lib/colors.ts';
import { FONT } from './pictures/pen.ts';

const scheme = (p: Palette, ground: string) => ({
  palette: {
    primary: { main: p.accent },
    background: { default: ground, paper: p.surface },
    text: { primary: p.text, secondary: p.muted },
    divider: p.border,
  },
});

// Same look as Next.Hub and Next.Photos.
export const theme = createTheme({
  cssVariables: { colorSchemeSelector: 'class' },
  colorSchemes: { light: scheme(LIGHT, '#f5f6fa'), dark: scheme(DARK, '#121318') },
  shape: { borderRadius: 10 },
  typography: {
    fontFamily: FONT,
    button: { textTransform: 'none', fontWeight: 600 },
  },
  components: {
    MuiButton: {
      defaultProps: { disableElevation: true, size: 'small' },
      variants: [{ props: { variant: 'outlined', color: 'inherit' }, style: ({ theme }) => ({ borderColor: theme.vars!.palette.divider, backgroundColor: theme.vars!.palette.background.paper }) }],
    },
    MuiTextField: { defaultProps: { size: 'small' } },
  },
});
