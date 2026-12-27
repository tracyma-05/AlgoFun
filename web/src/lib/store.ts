import { useSyncExternalStore } from 'react';

/** Something that components follow without being rendered by a parent. */
export class Store {
  #version = 0;
  readonly #listeners = new Set<() => void>();

  readonly subscribe = (listener: () => void) => {
    this.#listeners.add(listener);
    return () => void this.#listeners.delete(listener);
  };

  readonly version = () => this.#version;

  protected changed() {
    this.#version++;
    this.#listeners.forEach((listener) => listener());
  }
}

/** Says that a picture has to be painted again, where nothing around it changes. */
export class Signal extends Store {
  emit() {
    this.changed();
  }
}

/** Renders the component again whenever the store changes. */
export function useStore<S extends Store>(store: S): S {
  useSyncExternalStore(store.subscribe, store.version);
  return store;
}
