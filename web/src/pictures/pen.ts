export const FONT = '"PingFang SC","Microsoft YaHei","Segoe UI",Roboto,"Helvetica Neue",Arial,sans-serif';

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}

/** Draws on a canvas whose unit is a CSS pixel. */
export class Pen {
  readonly context: CanvasRenderingContext2D;
  readonly width: number;
  readonly height: number;
  #font = 0;

  constructor(context: CanvasRenderingContext2D, width: number, height: number) {
    this.context = context;
    this.width = width;
    this.height = height;
    context.textBaseline = 'middle';
  }

  /** Setting the font is slow, even to the same one. */
  #size(size: number) {
    if (size === this.#font) return;
    this.#font = size;
    this.context.font = `${size}px ${FONT}`;
  }

  measure(text: string, size: number) {
    this.#size(size);
    return this.context.measureText(text).width;
  }

  /** `y` is the middle of the line. Text wider than `room` gets smaller; what would be too small to read is left out. */
  text(text: string, x: number, y: number, size: number, color: string, align: CanvasTextAlign = 'center', room = Infinity) {
    if (!text) return;
    let fitting = size;
    if (room !== Infinity) {
      const width = this.measure(text, size);
      if (width > room) fitting = Math.floor(((size * room) / width) * 2) / 2;
      if (fitting < Math.max(size * 0.55, 5)) return;
    }
    this.#size(fitting);
    this.context.fillStyle = color;
    this.context.textAlign = align;
    this.context.fillText(text, x, y + fitting * 0.04);
  }

  fill({ x, y, w, h }: Rect, color: string, radius = 0) {
    const c = this.context;
    c.fillStyle = color;
    if (radius <= 0) return c.fillRect(x, y, w, h);
    c.beginPath();
    c.roundRect(x, y, w, h, radius);
    c.fill();
  }

  disc(x: number, y: number, radius: number, color: string) {
    const c = this.context;
    c.fillStyle = color;
    c.beginPath();
    c.arc(x, y, radius, 0, 2 * Math.PI);
    c.fill();
  }

  /** Lines of one look, each from one point to another. */
  lines(ends: readonly (readonly [x1: number, y1: number, x2: number, y2: number])[], color: string, width: number) {
    const c = this.context;
    c.strokeStyle = color;
    c.lineWidth = width;
    c.beginPath();
    for (const [x1, y1, x2, y2] of ends) {
      c.moveTo(x1, y1);
      c.lineTo(x2, y2);
    }
    c.stroke();
  }

  /** The line is inside the rectangle. */
  outline({ x, y, w, h }: Rect, color: string, width: number, radius = 0) {
    const c = this.context;
    c.strokeStyle = color;
    c.lineWidth = width;
    c.beginPath();
    c.roundRect(x + width / 2, y + width / 2, w - width, h - width, Math.max(radius - width / 2, 0));
    c.stroke();
  }
}

export const inset = ({ x, y, w, h }: Rect, by: number): Rect => ({ x: x + by, y: y + by, w: w - 2 * by, h: h - 2 * by });
