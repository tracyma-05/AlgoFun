import { useEffect, useRef, useState } from 'react';
import { close } from '../engine/index.ts';

/**
 * A game that lives in the engine. `open` starts one and `play` runs an action in it; both may change between
 * renders. A new game replaces the one before, and the last one is closed with the page.
 */
export function useGame<Act, View>(open: () => number, play: (game: number, act: Act) => View, look: Act) {
  const game = useRef<number | null>(null);
  const [view, setView] = useState<View | null>(null);
  const latest = useRef({ open, play, look });
  useEffect(() => void (latest.current = { open, play, look }));

  const [round, setRound] = useState(0);
  useEffect(() => {
    const { open, play, look } = latest.current;
    const it = open();
    game.current = it;
    setView(play(it, look));
    return () => {
      game.current = null;
      close(it);
    };
  }, [round]);

  /** Shows what came of the action and returns it. */
  const act = (action: Act) => {
    if (game.current === null) return null;
    const next = latest.current.play(game.current, action);
    setView(next);
    return next;
  };
  return { view, act, restart: () => setRound((r) => r + 1), round };
}
