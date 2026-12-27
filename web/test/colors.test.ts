import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';
import type { Role } from '../src/engine/types.ts';
import { channels, DARK, LIGHT, onRole, roleColor, ROLES, tint } from '../src/lib/colors.ts';

const names = Object.keys(ROLES) as Role[];

function contrast(a: string, b: string) {
  const [x, y] = [a, b].map((color) => {
    const [r, g, bl] = channels(color).map((c) => (c / 255 <= 0.04045 ? c / 255 / 12.92 : ((c / 255 + 0.055) / 1.055) ** 2.4));
    return 0.2126 * r + 0.7152 * g + 0.0722 * bl + 0.05;
  });
  return Math.max(x, y) / Math.min(x, y);
}

test('the colors are those of the desktop app', () => {
  const source = readFileSync(new URL('../../app/algofun/src/ui/roles.rs', import.meta.url), 'utf8');
  const desktop = [...source.matchAll(/Role::(\w+) => \(0x([0-9a-f]{6}), 0x([0-9a-f]{6})\)/gi)].map(([, name, light, dark]) => [name.toLowerCase(), [`#${light}`, `#${dark}`].map((color) => color.toLowerCase())] as const);
  assert.equal(desktop.length, names.length);
  assert.deepEqual(Object.fromEntries(desktop), ROLES);
});

test('highlights stand out from the ground, and their text from them', () => {
  for (const p of [LIGHT, DARK]) {
    for (const role of names) {
      const color = roleColor(role, p.dark);
      if (role !== 'faint' && !(role === 'black' && p.dark)) assert.ok(contrast(color, p.surface) >= 3, `${role} on ${p.surface}`);
      if (role !== 'plain') assert.ok(contrast(color, onRole(role, p.dark)) >= 3, `text on ${role}, dark: ${p.dark}`);
    }
    assert.ok(contrast(p.text, p.surface) >= 7 && contrast(p.muted, p.surface) >= 4.5 && contrast(p.accent, p.surface) >= 4.5);
  }
});

test('a tint lies between ground and color', () => {
  assert.deepEqual([tint('#000000', '#ffffff', 0.5), tint('#102030', '#ffffff', 0), tint('#102030', '#aabbcc', 1)], ['#808080', '#102030', '#aabbcc']);
});
