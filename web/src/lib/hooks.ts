import { createContext, useCallback, useContext, useEffect, useLayoutEffect, useRef, useState, useSyncExternalStore } from 'react';
import { useColorScheme } from '@mui/material/styles';
import type { Place } from '../engine/types.ts';
import { Refusal } from '../engine/engine.ts';
import { Pen } from '../pictures/pen.ts';
import type { Account } from '../auth/session.ts';
import type { Catalog } from './catalog.ts';
import { DARK, LIGHT } from './colors.ts';

export const AccountContext = createContext<Account | null>(null);

export const CatalogContext = createContext<Catalog | null>(null);

export function useCatalog() {
  const catalog = useContext(CatalogContext);
  if (!catalog) throw new Error('There is no catalog here');
  return catalog;
}

export function useDark() {
  const { mode, systemMode } = useColorScheme();
  return (mode === 'system' ? systemMode : mode) === 'dark';
}

/** The colors of pictures: a canvas cannot use the variables of the theme. */
export const usePalette = () => (useDark() ? DARK : LIGHT);

const still = () => window.matchMedia('(prefers-reduced-motion: reduce)');

export const useReducedMotion = () =>
  useSyncExternalStore(
    (listener) => {
      const query = still();
      query.addEventListener('change', listener);
      return () => query.removeEventListener('change', listener);
    },
    () => still().matches,
  );

export function useSize<T extends HTMLElement>() {
  const ref = useRef<T>(null);
  const [size, setSize] = useState<Place>([0, 0]);
  useLayoutEffect(() => {
    const element = ref.current;
    if (!element) return;
    const observer = new ResizeObserver(([entry]) => setSize([entry.contentRect.width, entry.contentRect.height]));
    observer.observe(element);
    return () => observer.disconnect();
  }, []);
  return [ref, size] as const;
}

/** Paints now and whenever `redraw` is called, once per frame at most. `paint` returns true while something moves. */
export function useCanvas(paint: (pen: Pen, now: number) => boolean | void) {
  const ref = useRef<HTMLCanvasElement>(null);
  const latest = useRef(paint);
  const frame = useRef<number | null>(null);

  const redraw = useCallback(() => {
    const draw = (now: number) => {
      frame.current = null;
      const canvas = ref.current;
      const context = canvas?.getContext('2d');
      if (!canvas || !context) return;
      const ratio = window.devicePixelRatio || 1;
      const [width, height] = [canvas.clientWidth, canvas.clientHeight];
      const [w, h] = [Math.round(width * ratio), Math.round(height * ratio)];
      if (canvas.width !== w || canvas.height !== h) [canvas.width, canvas.height] = [w, h];
      context.setTransform(ratio, 0, 0, ratio, 0, 0);
      context.clearRect(0, 0, width, height);
      if (latest.current(new Pen(context, width, height), now)) redraw();
    };
    frame.current ??= requestAnimationFrame(draw);
  }, []);

  useEffect(() => {
    latest.current = paint;
    redraw();
  });

  useEffect(() => {
    const observer = new ResizeObserver(redraw);
    if (ref.current) observer.observe(ref.current);
    return () => {
      observer.disconnect();
      if (frame.current !== null) cancelAnimationFrame(frame.current);
      frame.current = null;
    };
  }, [redraw]);

  return [ref, redraw] as const;
}

/** A game that lives as long as the page. */
export function useVersus<T extends { start(): void; dispose(): void }>(create: () => T) {
  const [game] = useState(create);
  useEffect(() => {
    game.start();
    return () => game.dispose();
  }, [game]);
  return game;
}

/** Runs something that the engine may refuse, and returns the reason if it does. */
export function attempt(action: () => void): string | null {
  try {
    action();
    return null;
  } catch (error) {
    if (error instanceof Refusal) return error.message;
    throw error;
  }
}

const APP = 'AlgoFun';

/** The title of the tab while the component is there. */
export function useTitle(title: string | null) {
  useEffect(() => {
    document.title = title ? `${title} · ${APP}` : `${APP} · 看得见的算法`;
  }, [title]);
}
