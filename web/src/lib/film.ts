import { useEffect, useState } from 'react';
import { call, close } from '../engine/index.ts';
import type { Opened, Step, World } from '../engine/types.ts';
import { Player } from './player.ts';
import { settings } from './settings.ts';

export type Start = 'atStart' | 'atEnd' | 'playing';

/** A run of an algorithm with its player. The run itself stays in the engine until the next one, or `clear`. */
export class Film extends Player {
  #opened: Opened | null = null;
  #step: { at: number; step: Step } | null = null;
  #world: World | undefined;
  #showsRest = false;

  /**
   * What has to be in the picture, for scenes: with room for every step, so that nothing jumps while they play. A run
   * that is shown at its end first gets a picture of just that.
   */
  get world() {
    return this.#showsRest ? this.#opened?.rest : this.#world;
  }

  get opened() {
    return this.#opened;
  }

  show(opened: Opened, start: Start, world = opened.world) {
    this.#release();
    this.#opened = opened;
    this.#world = world;
    this.#showsRest = start === 'atEnd';
    this.load(opened.len, start === 'atEnd');
    if (start === 'playing') this.play();
  }

  /** The step where the player is. */
  get step(): Step | null {
    if (!this.#opened) return null;
    if (this.#step?.at !== this.at) this.#step = { at: this.at, step: call('step', { film: this.#opened.film, at: this.at }) };
    return this.#step.step;
  }

  protected override changed() {
    this.#showsRest &&= this.isAtEnd;
    super.changed();
  }

  /** Something in the run was changed. */
  refresh() {
    this.#step = null;
    this.changed();
  }

  /** Only the picture is different: another part of it, or another scale. */
  repaint() {
    this.changed();
  }

  clear() {
    this.#release();
    this.load(1, false);
  }

  #release() {
    if (this.#opened) close(this.#opened.film);
    this.#opened = null;
    this.#step = null;
  }
}

export function useFilm() {
  const [film] = useState(() => new Film(settings.values.speed));
  useEffect(() => {
    const follow = () => film.setSpeed(settings.values.speed);
    follow();
    const unsubscribe = settings.subscribe(follow);
    return () => {
      unsubscribe();
      film.clear();
    };
  }, [film]);
  return film;
}
