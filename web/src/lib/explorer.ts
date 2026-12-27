import { Background, Stopped } from '../engine/background.ts';
import type { Place, Shot } from '../engine/types.ts';
import type { Drawn } from '../engine/worker.ts';
import type { Pen } from '../pictures/pen.ts';
import { Signal, Store } from './store.ts';

/** Milliseconds after the last change, until the smooth picture is drawn. */
const SETTLE = 140;
/** A picture that is drawn while the view moves may take this many milliseconds. It gets coarser to keep to it. */
const QUICK = 60;
const COARSEST = 0.25;
const SMALLEST_ZOOM = 0.5;
/** A picture stretched more than this shows nothing useful. */
const LARGEST_STRETCH = 40;

interface Wanted {
  shot: Shot;
  key: string;
  isFine: boolean;
  /** CSS pixels per pixel of the picture. */
  scale: number;
}

interface Shown extends Wanted {
  image: ImageBitmap;
  /** CSS pixels per world unit without zoom. */
  unit: number;
}

/** A look at a fractal, which is drawn in the background. */
export class Explorer extends Store {
  readonly picture = new Signal();
  readonly #id: string;
  readonly #largestZoom: number;
  readonly #background = new Background();
  params: readonly number[];
  palette = 0;
  offset: Place = [0, 0];
  zoom = 1;
  problem: string | null = null;
  #isMoving = false;
  #settle: ReturnType<typeof setTimeout> | undefined;
  #job: Wanted | null = null;
  #shown: Shown | null = null;
  #size: Place = [0, 0];
  /** Milliseconds per pixel of the last quick picture; a guess until there is one. */
  #cost = 2e-4;

  constructor(id: string, params: readonly number[], largestZoom: number) {
    super();
    this.#id = id;
    this.params = params;
    this.#largestZoom = largestZoom;
  }

  /** The page went away. Another `paint` starts again. */
  dispose() {
    clearTimeout(this.#settle);
    this.#isMoving = false;
    this.#background.dispose();
    this.#shown?.image.close();
    this.#shown = null;
    this.#job = null;
  }

  #moved() {
    this.#isMoving = true;
    clearTimeout(this.#settle);
    this.#settle = setTimeout(() => {
      this.#isMoving = false;
      this.picture.emit();
    }, SETTLE);
    this.changed();
    this.picture.emit();
  }

  set(to: { params?: readonly number[]; palette?: number }) {
    this.params = to.params ?? this.params;
    this.palette = to.palette ?? this.palette;
    this.#moved();
  }

  home() {
    this.offset = [0, 0];
    this.zoom = 1;
    this.#moved();
  }

  /** Keeps the place under `at` where it is; without it, the middle. */
  zoomBy(factor: number, at?: Place) {
    if (!this.#shown) return;
    const { unit } = this.#shown;
    const zoom = Math.min(Math.max(this.zoom * factor, SMALLEST_ZOOM), this.#largestZoom);
    const change = 1 / this.zoom - 1 / zoom;
    if (at) this.offset = [this.offset[0] + ((at[0] - this.#size[0] / 2) / unit) * change, this.offset[1] + ((at[1] - this.#size[1] / 2) / unit) * change];
    this.zoom = zoom;
    this.#moved();
  }

  pan(x: number, y: number) {
    if (!this.#shown) return;
    const unit = this.#shown.unit * this.zoom;
    this.offset = [this.offset[0] - x / unit, this.offset[1] - y / unit];
    this.#moved();
  }

  #wanted(background: Shot['background'], ratio: number): Wanted {
    const [width, height] = this.#size;
    // The first picture is a quick one, too: there is nothing else to look at yet.
    const isFine = !this.#isMoving && this.#shown !== null;
    const affordable = Math.sqrt(QUICK / (this.#cost * width * height));
    const density = isFine ? ratio : Math.min(ratio, Math.max(affordable, COARSEST));
    const shot: Shot = {
      id: this.#id,
      params: this.params,
      offset: this.offset,
      zoom: this.zoom,
      width: Math.round(width * density),
      height: Math.round(height * density),
      background,
      palette: this.palette,
      samples: isFine ? 2 : 1,
    };
    return { shot, isFine, scale: 1 / density, key: JSON.stringify(shot) };
  }

  /**
   * One picture at a time. A fine one is given up as soon as something changes; a quick one is finished, so that there
   * is something to see while the view moves.
   */
  #draw(wanted: Wanted) {
    if (wanted.shot.width < 1 || wanted.shot.height < 1 || this.#shown?.key === wanted.key || this.#job?.key === wanted.key || this.#job?.isFine === false) return;
    this.#job = wanted;
    const started = performance.now();
    this.#background.run({ shot: wanted.shot }).then(
      (result) => {
        if ('drawn' in result) this.#show(wanted, result.drawn, performance.now() - started);
        else if ('error' in result) this.#fail(result.error);
      },
      (error: unknown) => {
        if (!(error instanceof Stopped)) this.#fail(String(error));
      },
    );
  }

  #show(wanted: Wanted, { image, fit }: Drawn, took: number) {
    const { shot } = wanted;
    this.#job = null;
    if (!wanted.isFine) this.#cost = took / (shot.width * shot.height);
    this.#shown?.image.close();
    this.#shown = { ...wanted, image, unit: fit * wanted.scale };
    if (this.problem) {
      this.problem = null;
      this.changed();
    }
    this.picture.emit();
  }

  #fail(why: string) {
    this.#job = null;
    this.problem = `画不出来：${why}`;
    this.changed();
  }

  paint(pen: Pen, background: Shot['background'], ratio: number) {
    this.#size = [pen.width, pen.height];
    this.#draw(this.#wanted(background, ratio));
    if (!this.#shown) return;
    // The last picture is moved and stretched to where it belongs.
    const { shot, image, unit, scale } = this.#shown;
    const stretch = this.zoom / shot.zoom;
    if (stretch > LARGEST_STRETCH) return;
    const [w, h] = [shot.width * scale * stretch, shot.height * scale * stretch];
    const [x, y] = [0, 1].map((i) => (shot.offset[i] - this.offset[i]) * unit * this.zoom);
    pen.context.drawImage(image, (pen.width - w) / 2 + x, (pen.height - h) / 2 + y, w, h);
  }
}
