import type { Page, PageOf } from '../engine/types.ts';

export interface PageProps<K extends Page['kind']> {
  id: string;
  page: PageOf<K>;
}
