import { useCallback, useEffect, useState } from 'react';
import { Button, TextField } from '@mui/material';
import { Buttons, Problem, Toolbar } from '../components/controls.tsx';
import { TraceView } from '../components/TraceView.tsx';
import { call } from '../engine/index.ts';
import { useFilm, type Start } from '../lib/film.ts';
import { attempt } from '../lib/hooks.ts';
import type { PageProps } from './props.ts';

/** Wide enough for the example, and for something a little longer. */
function widthFor(text: string) {
  const units = [...text].reduce((sum, c) => sum + (c < '\u0080' ? 1 : 2), 0);
  return Math.min(Math.max(units * 8.5 + 50, 104), 420);
}

/** Algorithms that take what the user types. */
export default function MethodPage({ id, page }: PageProps<'method'>) {
  const film = useFilm();
  const [values, setValues] = useState(() => page.inputs.map((input) => input.value));
  const [problem, setProblem] = useState<string | null>(null);
  const run = useCallback((given: readonly string[], start: Start) => setProblem(attempt(() => film.show(call('method', { id, values: given }), start))), [film, id]);
  useEffect(() => run(page.inputs.map((input) => input.value), 'atStart'), [run, page]);
  return (
    <>
      <Toolbar onSubmit={() => run(values, 'playing')}>
        {page.inputs.map((input, i) => (
          <TextField
            key={input.label}
            label={input.label}
            placeholder={input.hint}
            value={values[i]}
            onChange={(event) => setValues(values.with(i, event.target.value))}
            slotProps={{ htmlInput: { 'aria-label': `${input.label}（${input.hint}）`, autoCapitalize: 'off', autoCorrect: 'off', spellCheck: false } }}
            sx={{ width: widthFor(input.value), maxWidth: '100%' }}
          />
        ))}
        <Buttons>
          <Button type="submit" variant="contained">运行</Button>
          <Button
            color="inherit"
            variant="outlined"
            onClick={() => {
              const sample = page.inputs.map((input) => input.value);
              setValues(sample);
              run(sample, 'atStart');
            }}
          >
            恢复示例
          </Button>
        </Buttons>
        <Problem>{problem}</Problem>
      </Toolbar>
      <TraceView film={film} />
    </>
  );
}
