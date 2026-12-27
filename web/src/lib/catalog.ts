import type { Category, Entry } from '../engine/types.ts';

export interface Found {
  category: Category;
  entry: Entry;
}

export class Catalog {
  readonly categories: readonly Category[];
  readonly all: readonly Found[];
  readonly #byId: ReadonlyMap<string, Found>;

  constructor(categories: readonly Category[]) {
    this.categories = categories;
    this.all = categories.flatMap((category) => category.groups.flatMap((group) => group.entries.map((entry) => ({ category, entry }))));
    this.#byId = new Map(this.all.map((found) => [found.entry.id, found]));
  }

  find(id: string) {
    return this.#byId.get(id);
  }

  category(id: string) {
    return this.categories.find((category) => category.id === id);
  }

  /** Everything that has all words of the query. Matches in a name come first. Without a query, everything. */
  search(query: string): readonly Found[] {
    const words = query.toLowerCase().split(/\s+/).filter(Boolean);
    if (!words.length) return this.all;
    const inName: Found[] = [];
    const inSummary: Found[] = [];
    for (const found of this.all) {
      const name = `${found.entry.name} ${found.entry.english}`.toLowerCase();
      const rest = found.entry.summary.toLowerCase();
      if (words.every((word) => name.includes(word))) inName.push(found);
      else if (words.every((word) => name.includes(word) || rest.includes(word))) inSummary.push(found);
    }
    return [...inName, ...inSummary];
  }
}

export const countOf = (category: Category) => category.groups.reduce((sum, group) => sum + group.entries.length, 0);

/** `sort.bubble` is shown at `/sort/bubble`. */
export const pathOf = (id: string) => `/${id.replace('.', '/')}`;
