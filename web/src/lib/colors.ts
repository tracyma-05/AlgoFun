import type { Role } from '../engine/types.ts';

/**
 * The colors of highlights, for light and dark. They do not follow the theme color: what they mean must stay the
 * same. Kept equal to app/algofun/src/ui/roles.rs; test/colors.test.ts compares them.
 */
export const ROLES: Record<Role, readonly [light: string, dark: string]> = {
  plain: ['#8792a6', '#7c879c'],
  range: ['#4f8fe6', '#4c86d6'],
  active: ['#e8590c', '#ff8a3d'],
  other: ['#0a7f8b', '#2cc3cf'],
  pivot: ['#8b3fd9', '#b98af5'],
  low: ['#2f56d0', '#7c9bff'],
  high: ['#c2407f', '#f27db4'],
  best: ['#b27700', '#f2c230'],
  done: ['#2b9a4b', '#4cc46a'],
  path: ['#13804a', '#7be3a4'],
  fail: ['#d32f2f', '#ff6b63'],
  faint: ['#c9cfd9', '#454c59'],
  red: ['#d6293a', '#f0525f'],
  black: ['#2b2f38', '#0e1013'],
};

const LIGHT_TEXT: readonly [light: readonly Role[], dark: readonly Role[]] = [
  ['other', 'pivot', 'low', 'high', 'path', 'fail', 'red', 'black'],
  ['faint', 'black'],
];

export interface Palette {
  dark: boolean;
  /** Behind pictures. */
  surface: string;
  surfaceAlt: string;
  text: string;
  muted: string;
  faint: string;
  border: string;
  borderStrong: string;
  accent: string;
  accentSoft: string;
}

export const LIGHT: Palette = {
  dark: false,
  surface: '#ffffff',
  surfaceAlt: '#eef0f5',
  text: '#1a1c23',
  muted: '#5b6170',
  faint: '#8a90a0',
  border: '#dcdfe7',
  borderStrong: '#b9bfcc',
  accent: '#4f46e5',
  accentSoft: '#ecebfd',
};

export const DARK: Palette = {
  dark: true,
  surface: '#1c1d24',
  surfaceAlt: '#282a33',
  text: '#eceef4',
  muted: '#a3a9b8',
  faint: '#747b8b',
  border: '#343743',
  borderStrong: '#525766',
  accent: '#a5b4fc',
  accentSoft: '#2d2f4a',
};

export const roleColor = (role: Role, dark: boolean) => ROLES[role][dark ? 1 : 0];

/** For text on a ground of that color. */
export const onRole = (role: Role, dark: boolean) => (LIGHT_TEXT[dark ? 1 : 0].includes(role) ? '#ffffff' : '#14161a');

export function channels(color: string): [number, number, number] {
  const value = Number.parseInt(color.slice(1), 16);
  return [value >> 16, (value >> 8) & 255, value & 255];
}

/** `share` of the color over the ground. */
export function tint(ground: string, color: string, share: number) {
  const [a, b] = [channels(ground), channels(color)];
  return `#${a.map((v, i) => Math.round(v + (b[i] - v) * share).toString(16).padStart(2, '0')).join('')}`;
}
