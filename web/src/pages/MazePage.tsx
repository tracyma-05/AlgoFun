import { useEffect, useRef, useState } from 'react';
import { Button } from '@mui/material';
import { Amount, Choice, Segments, Toolbar } from '../components/controls.tsx';
import { TraceView } from '../components/TraceView.tsx';
import { call, close, freshSeed } from '../engine/index.ts';
import { useFilm, type Start } from '../lib/film.ts';
import type { PageProps } from './props.ts';

/** Makes a maze and finds the way through it. */
export default function MazePage({ page }: PageProps<'maze'>) {
  const film = useFilm();
  const maze = useRef<number | null>(null);
  const [making, setMaking] = useState({ shape: 0, size: 41, making: 0 });
  const [solving, setSolving] = useState({ solving: 0, fog: false });

  const forget = () => {
    if (maze.current !== null) close(maze.current);
    maze.current = null;
  };
  const make = (how: typeof making, start: Start) => {
    setMaking(how);
    forget();
    const run = call('maze', { ...how, seed: freshSeed() });
    maze.current = run.maze;
    film.show(run, start);
  };
  const solve = (how: typeof solving) => {
    setSolving(how);
    if (maze.current !== null) film.show(call('mazeSolve', { maze: maze.current, ...how }), 'playing');
  };
  useEffect(() => {
    make(making, 'atEnd');
    return forget;
  }, []);

  return (
    <>
      <Toolbar>
        <Choice label="形状" value={making.shape} options={page.shapes.map((name, i) => [i, name])} onChange={(shape) => make({ ...making, shape }, 'atEnd')} />
        <Amount label="大小" value={making.size} min={page.minSize} max={page.maxSize} step={2} width={110} onChange={(size) => size !== making.size && make({ ...making, size }, 'atEnd')} />
        <Choice label="生成" value={making.making} options={page.makings.map(([name, about], i) => [i, name, about])} onChange={(to) => make({ ...making, making: to }, 'playing')} width={120} />
        <Button variant="contained" onClick={() => make(making, 'playing')}>生成迷宫</Button>
        <Choice label="寻路" value={solving.solving} options={page.solvings.map((name, i) => [i, name])} onChange={(to) => solve({ ...solving, solving: to })} width={120} />
        <Segments label="视野" value={solving.fog ? 'fog' : 'clear'} options={[['clear', '看得见全图'], ['fog', '迷雾']]} onChange={(to) => solve({ ...solving, fog: to === 'fog' })} />
        <Button variant="contained" onClick={() => solve(solving)}>走出去</Button>
      </Toolbar>
      <TraceView film={film} isMaze />
    </>
  );
}
