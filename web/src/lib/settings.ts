import { Store } from './store.ts';

const KEY = 'algofun.settings';

export const SPEEDS = [0.1, 0.25, 0.5, 1, 2, 4, 8, 16] as const;

interface Values {
  speed: number;
  guide: boolean;
}

function read(): Values {
  const values: Values = { speed: 1, guide: true };
  try {
    const saved = JSON.parse(localStorage.getItem(KEY) ?? '{}') as Partial<Values>;
    if (SPEEDS.some((speed) => speed === saved.speed)) values.speed = saved.speed!;
    if (typeof saved.guide === 'boolean') values.guide = saved.guide;
  } catch {
    // Storage is off or holds something else: the defaults do.
  }
  return values;
}

class Settings extends Store {
  #values = read();

  get values(): Readonly<Values> {
    return this.#values;
  }

  set(values: Partial<Values>) {
    this.#values = { ...this.#values, ...values };
    try {
      localStorage.setItem(KEY, JSON.stringify(this.#values));
    } catch {
      // Not kept for the next visit, but good for this one.
    }
    this.changed();
  }
}

export const settings = new Settings();
