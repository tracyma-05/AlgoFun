import assert from 'node:assert/strict';
import { test } from 'node:test';
import { Player, rate } from '../src/lib/player.ts';

/** Frames that come when the test says so. */
function frames() {
  let next: { id: number; callback: FrameRequestCallback } | null = null;
  let last = 0;
  return {
    requestAnimationFrame: (callback: FrameRequestCallback) => {
      next = { id: ++last, callback };
      return last;
    },
    cancelAnimationFrame: (id: number) => {
      if (next?.id === id) next = null;
    },
    get isWaiting() {
      return next !== null;
    },
    show(now: number) {
      const frame = next;
      next = null;
      frame?.callback(now);
    },
  };
}

test('short runs can be read, long ones end in under a minute', () => {
  assert.ok(1 / rate(5, 1) > 0.7);
  assert.ok(50_000 / rate(50_001, 1) < 60);
  assert.equal(rate(100, 4), 4 * rate(100, 1));
  assert.ok(Number.isFinite(rate(1, 1)));
});

test('it plays to the end, stops there, and starts over when it is played again', () => {
  const clock = frames();
  const player = new Player(1, clock);
  player.load(4, false);
  player.play();
  assert.ok(player.isPlaying);
  for (let now = 0; now < 5000 && clock.isWaiting; now += 100) clock.show(now);
  assert.deepEqual([player.at, player.isAtEnd, player.isPlaying, clock.isWaiting], [3, true, false, false]);
  player.play();
  assert.deepEqual([player.at, player.isPlaying], [0, true]);
  player.load(4, true);
  assert.deepEqual([player.at, player.isPlaying, clock.isWaiting], [3, false, false], 'something new ends what was played');
});

test('a hidden tab does not skip what would have been played', () => {
  const clock = frames();
  const player = new Player(1, clock);
  player.load(1000, false);
  player.play();
  clock.show(0);
  clock.show(60_000);
  assert.ok(player.at < 10, `${player.at}`);
});

test('keys step within the run', () => {
  const player = new Player(1, frames());
  player.load(3, false);
  assert.ok(player.onKey('ArrowLeft'));
  assert.equal(player.at, 0);
  player.onKey('End');
  player.onKey('ArrowRight');
  assert.equal(player.at, 2);
  player.onKey('Home');
  assert.equal(player.at, 0);
  assert.equal(player.onKey('x'), false);
});

test('a run of one step cannot be played', () => {
  const clock = frames();
  const player = new Player(1, clock);
  player.load(0, false);
  player.play();
  assert.deepEqual([player.isPlaying, player.len, clock.isWaiting], [false, 1, false]);
});
