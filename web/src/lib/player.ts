import { Store } from './store.ts';

/** Steps per second. Short runs are slow enough to read every note; long ones take under a minute. */
export function rate(len: number, speed: number) {
  const steps = Math.max(len, 2) - 1;
  const seconds = Math.min(steps / 1.4, 9 + 3 * Math.log(steps));
  return (steps / seconds) * speed;
}

/** After a pause longer than this, a hidden tab for example, playing goes on from where it was. */
const LONGEST_FRAME = 250;

type Frames = Pick<typeof globalThis, 'requestAnimationFrame' | 'cancelAnimationFrame'>;

/** Where a run is, and how it moves on. */
export class Player extends Store {
  #at = 0;
  #len = 1;
  #speed: number;
  #frame: number | null = null;
  readonly #frames: Frames;

  constructor(speed: number, frames: Frames = globalThis) {
    super();
    this.#speed = speed;
    this.#frames = frames;
  }

  get at() {
    return this.#at;
  }

  /** At least 1. */
  get len() {
    return this.#len;
  }

  get isAtEnd() {
    return this.#at + 1 >= this.#len;
  }

  get isPlaying() {
    return this.#frame !== null;
  }

  /** Milliseconds from one step to the next. */
  get pace() {
    return 1000 / rate(this.#len, this.#speed);
  }

  /** For something new to play. */
  load(len: number, atEnd: boolean) {
    this.#stop();
    this.#len = Math.max(len, 1);
    this.#at = atEnd ? this.#len - 1 : 0;
    this.changed();
  }

  seek(to: number) {
    this.#stop();
    this.#at = Math.max(0, Math.min(to, this.#len - 1));
    this.changed();
  }

  play() {
    if (this.isAtEnd) this.#at = 0;
    this.#stop();
    if (this.isAtEnd) return this.changed();
    let last: number | null = null;
    let place = this.#at;
    const go = (now: number) => {
      const passed = last === null ? 0 : Math.min(now - last, LONGEST_FRAME);
      last = now;
      place += (passed / 1000) * rate(this.#len, this.#speed);
      const at = Math.min(Math.floor(place), this.#len - 1);
      this.#frame = at + 1 >= this.#len ? null : this.#frames.requestAnimationFrame(go);
      if (at === this.#at) return;
      this.#at = at;
      this.changed();
    };
    this.#frame = this.#frames.requestAnimationFrame(go);
    this.changed();
  }

  toggle() {
    if (this.isPlaying) this.seek(this.#at);
    else this.play();
  }

  setSpeed(speed: number) {
    this.#speed = speed;
    this.changed();
  }

  #stop() {
    if (this.#frame !== null) this.#frames.cancelAnimationFrame(this.#frame);
    this.#frame = null;
  }

  /** The keys of a picture that is played. Returns whether it was one of them. */
  onKey(key: string) {
    if (key === ' ') this.toggle();
    else if (key === 'ArrowLeft') this.seek(this.#at - 1);
    else if (key === 'ArrowRight') this.seek(this.#at + 1);
    else if (key === 'Home') this.seek(0);
    else if (key === 'End') this.seek(this.#len - 1);
    else return false;
    return true;
  }
}
