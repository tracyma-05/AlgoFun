import { useEffect, useState } from 'react';
import { Button } from '@mui/material';
import { Amount, Choice, Toolbar } from '../components/controls.tsx';
import { TraceView } from '../components/TraceView.tsx';
import { call, freshSeed } from '../engine/index.ts';
import { useFilm } from '../lib/film.ts';
import type { PageProps } from './props.ts';

/** The data stays the same from one sorting algorithm to the next, so that they can be compared. */
export default function SortPage({ id, page }: PageProps<'sort'>) {
  const film = useFilm();
  const [data, setData] = useState(0);
  const [count, setCount] = useState(60);
  const [bound, setBound] = useState(100);
  const [seed, setSeed] = useState(freshSeed);
  useEffect(() => film.show(call('sort', { id, data, count, bound, seed }), 'atStart'), [film, id, data, count, bound, seed]);
  return (
    <>
      <Toolbar>
        <Choice<number> label="数据" value={data} options={page.data.map((name, i) => [i, name])} onChange={setData} />
        <Amount label="数量" value={count} min={5} max={page.maxCount} step={5} onChange={setCount} />
        <Amount label="最大值" value={bound} min={10} max={page.maxBound} step={10} width={110} onChange={setBound} />
        <Button color="inherit" variant="outlined" onClick={() => setSeed(freshSeed())}>换一组数据</Button>
      </Toolbar>
      <TraceView film={film} />
    </>
  );
}
