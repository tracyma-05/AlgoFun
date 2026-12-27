import { useEffect, useMemo, useState } from 'react';
import { Button } from '@mui/material';
import { Amount, Buttons, Hint, Problem, Toolbar } from '../components/controls.tsx';
import { SceneView, type Edit } from '../components/SceneView.tsx';
import { call, freshSeed } from '../engine/index.ts';
import type { Place, World } from '../engine/types.ts';
import { useFilm } from '../lib/film.ts';
import type { PageProps } from './props.ts';

const BORDER = 0.2;

const random = (count: number) => call('planeRandom', { count, seed: freshSeed() });

/** Geometry of points: they are placed with the mouse. They stay from one algorithm to the next, to compare them. */
export default function PlanePage({ id, page }: PageProps<'plane'>) {
  const film = useFilm();
  const [count, setCount] = useState(24);
  const [points, setPoints] = useState(() => random(count));
  const [problem, setProblem] = useState<string | null>(null);
  const world = useMemo<World>(() => [[-BORDER, -BORDER], [page.size[0] + BORDER, page.size[1] + BORDER]], [page]);
  useEffect(() => {
    const run = call('plane', { id, points });
    film.show(run, 'atStart', world);
    setProblem(run.problem);
  }, [film, id, points, world]);

  const onEdit = (edit: Edit) => {
    const inside = ([x, y]: Place): Place => [Math.min(Math.max(x, 0), page.size[0]), Math.min(Math.max(y, 0), page.size[1])];
    // Nodes of the dividing line are not points.
    if (edit.node !== null && edit.node >= points.length) return;
    if (edit.do === 'drag') setPoints(points.with(edit.node, inside(edit.to)));
    else if (edit.node !== null) {
      if (edit.second) setPoints(points.toSpliced(edit.node, 1));
    } else if (!edit.second && points.length < page.maxPoints) setPoints([...points, inside(edit.at)]);
  };

  return (
    <>
      <Toolbar>
        <Amount
          label="点数"
          value={count}
          min={3}
          max={page.maxPoints}
          step={1}
          width={120}
          onChange={(to) => {
            setCount(to);
            setPoints(random(to));
          }}
        />
        <Buttons>
          <Button variant="contained" onClick={() => (film.seek(0), film.play())}>运行</Button>
          <Button color="inherit" variant="outlined" onClick={() => setPoints(random(count))}>换一组点</Button>
          <Button color="inherit" variant="outlined" onClick={() => setPoints([])}>清空</Button>
        </Buttons>
        <Hint>单击添加，右击或长按删除，拖动移动</Hint>
        <Problem>{problem}</Problem>
      </Toolbar>
      <SceneView film={film} onEdit={onEdit} aside={`${points.length} 个点`} about="平面上的点。空格播放或暂停，左右方向键一步步看；单击添加点，右击删除，拖动移动" />
    </>
  );
}
