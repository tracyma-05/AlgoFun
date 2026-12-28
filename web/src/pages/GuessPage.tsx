import { useState } from 'react';
import { Button } from '@mui/material';
import UndoRounded from '@mui/icons-material/UndoRounded';
import { Buttons, Pad, PadButton, Segments, Toolbar } from '../components/controls.tsx';
import { Note, type Tone } from '../components/FilmParts.tsx';
import { Stage, Tool } from '../components/Stage.tsx';
import { call, freshSeed } from '../engine/index.ts';
import type { GuessAct, GuessView } from '../engine/types.ts';
import { roleColor, tint, type Palette } from '../lib/colors.ts';
import { useGame } from '../lib/game.ts';
import { attempt, usePalette } from '../lib/hooks.ts';
import type { Pen } from '../pictures/pen.ts';
import type { PageProps } from './props.ts';

const LENGTH = 4;
const MARGIN = 12;
const WIDTH = 560;
const LARGEST_ROW = 48;
const DIGITS = [...'0123456789'];
const HELP = '猜四个不同的数字：数字和位置都对是 A，只有数字对是 B。键盘：数字输入，回车猜，H 建议，N 新的一局';

const answerName = (right: number, moved: number) => `${right}A${moved}B`;

/** Bulls and cows: the player guesses, or the computer does. */
export default function GuessPage({ page }: PageProps<'guess'>) {
  const palette = usePalette();
  const [isComputer, setComputer] = useState(false);
  /** The digits of the next guess so far. */
  const [typed, setTyped] = useState('');
  const [problem, setProblem] = useState<string | null>(null);
  const { view, act, restart } = useGame<GuessAct, GuessView>(
    () => call('guess', { computer: isComputer, seed: freshSeed() }),
    (guess, act) => call('guessDo', { guess, act }),
    { do: 'look' },
  );

  const canType = !isComputer && view?.state === 'playing';
  const type = (to: string) => {
    setTyped(to);
    setProblem(null);
  };
  const start = (computer = isComputer) => {
    setComputer(computer);
    type('');
    restart();
  };
  const write = (digit: string) => canType && typed.length < LENGTH && !typed.includes(digit) && type(typed + digit);
  const erase = () => type(typed.slice(0, -1));
  const submit = () => {
    if (!canType) return;
    const why = attempt(() => act({ do: 'guess', code: typed }));
    setProblem(why);
    if (!why) setTyped('');
  };
  const advise = () => canType && type(act({ do: 'advise' })?.advice ?? '');
  const undo = () => act({ do: 'undo' });
  const onKey = (key: string) => {
    if (/^\d$/.test(key)) write(key);
    else if (key === 'Backspace') isComputer ? undo() : erase();
    else if (key === 'Enter') submit();
    else if (key.toLowerCase() === 'h') advise();
    else if (key.toLowerCase() === 'n') start();
    else return false;
    return true;
  };

  const turns = view?.turns ?? [];
  const about = `猜数字${turns.map((t) => `，${t.guess} 是 ${answerName(t.right, t.moved)}`).join('')}，正在输入 ${typed || '空'}`;
  return (
    <>
      <Toolbar>
        <Segments label="谁来猜" value={isComputer ? 'computer' : 'player'} options={[['player', '我来猜'], ['computer', '电脑猜']]} onChange={(to) => start(to === 'computer')} />
        <Buttons>
          {isComputer ? (
            <Tool label="撤销上一个回答（退格）" icon={<UndoRounded />} disabled={!turns.length} onClick={undo} />
          ) : (
            <Button color="inherit" variant="outlined" disabled={!canType} onClick={advise}>建议猜法</Button>
          )}
          <Button variant="contained" onClick={() => start()}>新的一局</Button>
        </Buttons>
      </Toolbar>
      <Stage
        about={about}
        onKey={onKey}
        height="min(60dvh, 440px)"
        paint={(pen) => {
          if (view) paint(pen, view, typed, page, palette);
        }}
      />
      {isComputer ? (
        <Pad label="你的回答">
          {view?.answers.map(([right, moved]) => <PadButton key={answerName(right, moved)} onClick={() => act({ do: 'answer', right, moved })}>{answerName(right, moved)}</PadButton>)}
        </Pad>
      ) : (
        <Pad label="输入">
          {DIGITS.map((digit) => <PadButton key={digit} isFaded={typed.includes(digit)} onClick={() => write(digit)}>{digit}</PadButton>)}
          <PadButton onClick={erase}>删除</PadButton>
          <Button variant="contained" onClick={submit} disabled={!canType}>猜</Button>
        </Pad>
      )}
      <Message view={view} isComputer={isComputer} problem={problem} />
    </>
  );
}

function Message({ view, isComputer, problem }: { view: GuessView | null; isComputer: boolean; problem: string | null }) {
  const count = view?.turns.length ?? 0;
  const [tone, text]: [Tone, string] =
    view?.state === 'won' ? ['done', isComputer ? `电脑用 ${count} 次猜到了 ${view.turns[count - 1].guess}` : `猜对了，用了 ${count} 次`]
    : view?.state === 'lost' ? ['problem', `${count} 次用完了，答案是 ${view.secret}`]
    : problem ? ['problem', problem]
    : isComputer ? ['step', `心里想四个不同的数字。电脑猜 ${view?.next ?? ''}：数字和位置都对是 A，只有数字对是 B。没有你的回答，就是前面有一次答错了，可以撤销`]
    : ['step', HELP];
  return <Note tone={tone} aside={view && `还有 ${view.left} 种可能`}>{text}</Note>;
}

/** One line per guess: its digits, the answer, and how much is left. */
function paint(pen: Pen, view: GuessView, typed: string, { maxTurns, codes }: { maxTurns: number; codes: number }, p: Palette) {
  const width = Math.min(pen.width - 2 * MARGIN, WIDTH);
  const row = Math.min(LARGEST_ROW, Math.max((pen.height - 2 * MARGIN) / maxTurns, 1), width / 9);
  const [left, top] = [(pen.width - width) / 2, (pen.height - row * maxTurns) / 2];
  const text = Math.max(row * 0.36, 11);
  const cells = left + 28;
  const answer = cells + LENGTH * row + row * 0.3;
  const bar = answer + row * 1.6;
  const barWidth = left + width - text * 6.5 - bar;
  for (let i = 0; i < maxTurns; i++) {
    const turn = view.turns.at(i);
    const isNext = i === view.turns.length && view.state === 'playing';
    const middle = top + row * (i + 0.5);
    pen.text(String(i + 1), left + 20, middle, text, p.muted, 'right');
    const shown = turn?.guess ?? (isNext ? (view.next ?? typed) : '');
    for (let place = 0; place < LENGTH; place++) {
      const cell = { x: cells + row * (place + 0.08), y: middle - row * 0.42, w: row * 0.84, h: row * 0.84 };
      pen.fill(cell, turn ? tint(p.surface, p.text, 0.12) : p.surface, row * 0.12);
      if (!turn) pen.outline(cell, isNext ? p.accent : p.border, 1.5, row * 0.12);
      pen.text(shown[place] ?? '', cell.x + cell.w / 2, middle, row * 0.48, p.text);
    }
    if (!turn) continue;
    pen.text(answerName(turn.right, turn.moved), answer, middle, text * 1.15, turn.right === LENGTH ? roleColor('path', p.dark) : p.text, 'left');
    if (barWidth > 20) {
      pen.fill({ x: bar, y: middle - 4, w: barWidth, h: 8 }, p.surfaceAlt, 4);
      pen.fill({ x: bar, y: middle - 4, w: Math.max((barWidth * Math.log1p(turn.left)) / Math.log1p(codes), 4), h: 8 }, roleColor('range', p.dark), 4);
    }
    pen.text(`剩 ${turn.left} 种`, left + width, middle, text, p.muted, 'right');
  }
}
