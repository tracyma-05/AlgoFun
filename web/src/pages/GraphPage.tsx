import { useEffect, useRef, useState } from 'react';
import { Box, Button, TextField } from '@mui/material';
import { Buttons, Choice, Hint, Problem, Toolbar } from '../components/controls.tsx';
import { SceneView, type Edit } from '../components/SceneView.tsx';
import { call, freshSeed } from '../engine/index.ts';
import type { Place, World } from '../engine/types.ts';
import { useFilm, type Start } from '../lib/film.ts';
import { attempt } from '../lib/hooks.ts';
import type { PageProps } from './props.ts';

/** A vertex stays this far inside the field. */
const EDGE = 0.4;

const LAST = 2 ** 31;

/** The graph is typed as text; its vertices can be dragged. */
export default function GraphPage({ id, page }: PageProps<'graph'>) {
  const film = useFilm();
  const [text, setText] = useState(page.sample);
  const [ends, setEnds] = useState({ start: 0, target: LAST });
  const [vertices, setVertices] = useState(0);
  const [problem, setProblem] = useState<string | null>(null);
  const places = useRef<Place[]>([]);
  const field = useRef<World>([[0, 0], [1, 1]]);

  const run = (how: { text?: string; start?: number; target?: number; keepPlaces?: boolean; from?: Start }) => {
    const why = attempt(() => {
      const kept = how.keepPlaces === false ? [] : places.current;
      const graph = call('graph', { id, text: how.text ?? text, start: how.start ?? ends.start, target: how.target ?? ends.target, places: kept });
      places.current = [...graph.places];
      field.current = graph.field;
      setVertices(graph.vertices);
      setEnds({ start: graph.start, target: graph.target });
      film.show(graph, how.from ?? 'atStart', graph.field);
      setProblem(graph.problem);
    });
    if (why) setProblem(why);
  };
  const setGraph = (to: string) => {
    setText(to);
    run({ text: to, keepPlaces: false });
  };
  useEffect(() => {
    run({ text: page.sample, keepPlaces: false });
    // The page is made anew for each algorithm.
  }, [id]);

  const onEdit = (edit: Edit) => {
    if (edit.node === null) return;
    if (edit.do === 'drag') {
      const [min, max] = field.current;
      const to: Place = [Math.min(Math.max(edit.to[0], min[0] + EDGE), max[0] - EDGE), Math.min(Math.max(edit.to[1], min[1] + EDGE), max[1] - EDGE)];
      if (!film.opened || places.current[edit.node] === undefined) return;
      places.current[edit.node] = to;
      call('graphMove', { film: film.opened.film, vertex: edit.node, to });
      film.refresh();
    } else if (edit.second) {
      if (page.hasTarget) run({ target: edit.node });
    } else if (page.hasStart) run({ start: edit.node });
  };

  const options = Array.from({ length: vertices }, (_, v) => [v, String(v)] as const);
  const mouse = page.hasStart && page.hasTarget ? '拖动顶点移动，单击设为起点，右击或长按设为终点' : page.hasStart ? '拖动顶点移动，单击设为起点' : '拖动顶点可以移动它';
  return (
    <>
      <Toolbar>
        {page.hasStart && vertices > 0 && <Choice label="起点" value={ends.start} options={options} onChange={(start) => run({ start })} />}
        {page.hasTarget && vertices > 0 && <Choice label="终点" value={ends.target} options={options} onChange={(target) => run({ target })} />}
        <Buttons>
          <Button variant="contained" onClick={() => run({ from: 'playing' })}>运行</Button>
          <Button color="inherit" variant="outlined" onClick={() => setGraph(call('graphRandom', { id, seed: freshSeed() }))}>随机图</Button>
          <Button color="inherit" variant="outlined" onClick={() => setGraph(page.sample)}>恢复示例</Button>
        </Buttons>
        <Hint>{mouse}</Hint>
        <Problem>{problem}</Problem>
      </Toolbar>
      <Box sx={{ flex: { md: 1 }, minHeight: 0, display: 'flex', flexDirection: { xs: 'column-reverse', md: 'row' } }}>
        <Box sx={{ flex: 'none', width: { md: 184 }, p: 1.5, display: 'flex', flexDirection: 'column', gap: 1, borderRight: { md: 1 }, borderTop: { xs: 1, md: 0 }, borderColor: { xs: 'divider', md: 'divider' } }}>
          <Hint>
            <span id="graph-format">第一行：顶点数 边数<br />以后每行：起点 终点{page.weighted && ' 权重'}</span>
          </Hint>
          <TextField
            multiline
            value={text}
            onChange={(event) => {
              setText(event.target.value);
              run({ text: event.target.value });
            }}
            slotProps={{ htmlInput: { 'aria-label': '图的顶点和边', 'aria-describedby': 'graph-format', inputMode: 'text', spellCheck: false } }}
            sx={{
              flex: { md: 1 },
              minHeight: 0,
              '& .MuiInputBase-root': { height: { xs: 200, md: 1 }, alignItems: 'stretch' },
              '& textarea': { height: '100% !important', overflow: 'auto !important', fontVariantNumeric: 'tabular-nums' },
            }}
          />
        </Box>
        <Box sx={{ flex: 1, minWidth: 0, display: 'flex', flexDirection: 'column' }}>
          <SceneView film={film} onEdit={onEdit} about="图。空格播放或暂停，左右方向键一步步看；拖动顶点可以移动它" />
        </Box>
      </Box>
    </>
  );
}
