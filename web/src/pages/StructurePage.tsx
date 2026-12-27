import { useEffect, useRef, useState } from 'react';
import { Button, TextField, Tooltip } from '@mui/material';
import { Buttons, Picks, Problem, Toolbar } from '../components/controls.tsx';
import { SceneView } from '../components/SceneView.tsx';
import { call, close } from '../engine/index.ts';
import type { Calls, Command } from '../engine/types.ts';
import { useFilm, type Start } from '../lib/film.ts';
import { attempt } from '../lib/hooks.ts';
import type { PageProps } from './props.ts';

/** Commands with an argument, each played step by step. */
export default function StructurePage({ id, page }: PageProps<'structure'>) {
  const film = useFilm();
  const structure = useRef<number | null>(null);
  const [argument, setArgument] = useState('');
  const [problem, setProblem] = useState<string | null>(null);
  const [summary, setSummary] = useState('');
  /** The one that Enter runs. */
  const main = page.commands.find((command) => command.hint);

  const play = (action: (structure: number) => Calls['structureRun'][1], start: Start) => {
    const why = attempt(() => {
      if (structure.current === null) return;
      const run = action(structure.current);
      setSummary(run.summary);
      film.show(run, start);
    });
    setProblem(why);
    return why === null;
  };
  const playDemo = (demo: number, start: Start) => play((it) => call('structureDemo', { structure: it, demo }), start);
  const run = (command: Command) => {
    if (play((it) => call('structureRun', { structure: it, command: command.id, argument }), 'playing') && command.hint) setArgument('');
  };

  useEffect(() => {
    const it = call('structure', { id });
    structure.current = it;
    playDemo(0, 'atEnd');
    return () => {
      structure.current = null;
      close(it);
    };
    // The page is made anew for each structure.
  }, [id]);

  return (
    <>
      <Toolbar onSubmit={() => main && run(main)}>
        {main && (
          <TextField
            placeholder={main.hint}
            value={argument}
            onChange={(event) => setArgument(event.target.value)}
            slotProps={{ htmlInput: { 'aria-label': main.hint, autoCapitalize: 'off', autoCorrect: 'off', spellCheck: false } }}
            sx={{ width: 210 }}
          />
        )}
        <Buttons>
          {page.commands.map((command) => (
            <Tooltip key={command.id} describeChild title={command.hint}>
              {command === main
                ? <Button type="submit" variant="contained">{command.label}</Button>
                : <Button color="inherit" variant="outlined" onClick={() => run(command)}>{command.label}</Button>}
            </Tooltip>
          ))}
        </Buttons>
        <Buttons>
          <Picks label="示例" options={page.demos} onPick={(demo) => playDemo(demo, 'playing')} />
          <Button color="inherit" variant="outlined" onClick={() => play((it) => call('structureClear', { structure: it }), 'atEnd')}>清空</Button>
        </Buttons>
        <Problem>{problem}</Problem>
      </Toolbar>
      <SceneView film={film} aside={summary} about="数据结构的图。空格播放或暂停，左右方向键一步步看，加减号缩放，0 显示全部" />
    </>
  );
}
