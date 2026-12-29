import type { ReactNode } from 'react';
import { Button } from '@mui/material';
import UndoRounded from '@mui/icons-material/UndoRounded';
import { useStore, type Store } from '../lib/store.ts';
import type { Versus } from '../lib/versus.ts';
import { Buttons, Choice, Segments, Toolbar } from './controls.tsx';
import { Tool } from './Stage.tsx';

interface VersusBarProps {
  game: Store & Pick<Versus<number, unknown, { at: number }>, 'isSecond' | 'level' | 'canUndo' | 'start' | 'setLevel' | 'undo'>;
  levels: readonly string[];
  /** What the first player is called. */
  first: string;
  isThoughtShown: boolean;
  onThought(isShown: boolean): void;
  /** Before the other controls. */
  before?: ReactNode;
  /** Before the other buttons. */
  buttons?: ReactNode;
}

/** The controls of a game against the computer. */
export function VersusBar({ game, levels, first, isThoughtShown, onThought, before, buttons }: VersusBarProps) {
  const { isSecond, level, canUndo } = useStore(game);
  return (
    <Toolbar>
      {before}
      <Segments label="谁先下" value={isSecond ? 'computer' : 'player'} options={[['player', `我先下（${first}）`], ['computer', '电脑先下']]} onChange={(to) => game.start(to === 'computer')} />
      <Choice label="难度" value={level} options={levels.map((name, i) => [i, name] as const)} onChange={(to) => game.setLevel(to)} />
      <Buttons>
        {buttons}
        <Button color="inherit" variant="outlined" onClick={() => onThought(!isThoughtShown)}>{isThoughtShown ? '隐藏思考' : '显示思考'}</Button>
        <Tool label="悔棋（U）" icon={<UndoRounded />} disabled={!canUndo} onClick={() => game.undo()} />
        <Button variant="contained" onClick={() => game.start()}>新的一局</Button>
      </Buttons>
    </Toolbar>
  );
}
