import { useEffect, useMemo, useState } from 'react';
import { Box, Button } from '@mui/material';
import ChevronLeftRounded from '@mui/icons-material/ChevronLeftRounded';
import ChevronRightRounded from '@mui/icons-material/ChevronRightRounded';
import FlipRounded from '@mui/icons-material/FlipRounded';
import RotateRightRounded from '@mui/icons-material/RotateRightRounded';
import UndoRounded from '@mui/icons-material/UndoRounded';
import { Choice, Segments, Toolbar } from '../components/controls.tsx';
import { Note } from '../components/FilmParts.tsx';
import { placeIn, Stage, Tool, type Touches } from '../components/Stage.tsx';
import { daysIn, today } from '../lib/board.ts';
import { CalendarGame } from '../lib/calendar.ts';
import { usePalette } from '../lib/hooks.ts';
import { useStore } from '../lib/store.ts';

const WEEKDAYS = ['日', '一', '二', '三', '四', '五', '六'].map((name, i) => [i, name] as const);
const upTo = (n: number) => Array.from({ length: n }, (_, i) => [i + 1, String(i + 1)] as const);
const HINT = '把拼块拖到棋盘上，露出选中的日期。R 旋转，F 翻转；键盘：N 换一块，方向键移动，空格放下，退格撤销';

export default function CalendarPage() {
  const palette = usePalette();
  const [game] = useState(() => new CalendarGame());
  useEffect(() => {
    game.open();
    return () => game.dispose();
  }, [game]);
  const { withWeek, date, held, view, solutions, message } = useStore(game);

  const touches = useMemo<Touches>(
    () => ({
      onPointerDown(event) {
        if (event.button !== 0 || !event.isPrimary) return;
        event.currentTarget.setPointerCapture(event.pointerId);
        game.onDown(placeIn(event));
      },
      onPointerMove: (event) => event.isPrimary && game.onMove(placeIn(event)),
      onPointerUp: (event) => event.isPrimary && event.button === 0 && game.onUp(),
      onPointerCancel: () => game.onUp(),
      onContextMenu(event) {
        event.preventDefault();
        game.turn('rotate');
      },
    }),
    [game],
  );

  const [tone, text] = message ?? (['step', HINT] as const);
  return (
    <>
      <Toolbar>
        <Segments label="棋盘" value={withWeek ? 'week' : 'plain'} options={[['week', '月日星期'], ['plain', '月日']]} onChange={(to) => game.setKind(to === 'week')} />
        <Choice label="月" value={date.month} options={upTo(12)} onChange={(month) => game.setDate({ month })} width={76} />
        <Choice label="日" value={date.day} options={upTo(daysIn(date.month))} onChange={(day) => game.setDate({ day })} width={76} />
        {withWeek && <Choice label="星期" value={date.weekday} options={WEEKDAYS} onChange={(weekday) => game.setDate({ weekday })} width={76} />}
        <Button color="inherit" variant="outlined" onClick={() => game.setDate(today())}>今天</Button>
        <Box sx={{ display: 'flex' }}>
          <Tool label="旋转拿着的一块（R）" icon={<RotateRightRounded />} disabled={!held} onClick={() => game.turn('rotate')} />
          <Tool label="翻转拿着的一块（F）" icon={<FlipRounded />} disabled={!held} onClick={() => game.turn('flip')} />
          <Tool label="撤销一步（退格）" icon={<UndoRounded />} disabled={!view?.pieces.length} onClick={() => game.undo()} />
        </Box>
        <Button color="inherit" variant="outlined" onClick={() => game.clear()}>清空</Button>
        <Button variant="contained" onClick={() => game.solve()}>求解</Button>
        {solutions.length > 1 && (
          <Box sx={{ display: 'flex' }}>
            <Tool label="上一个解" icon={<ChevronLeftRounded />} onClick={() => game.turnTo(-1)} />
            <Tool label="下一个解" icon={<ChevronRightRounded />} onClick={() => game.turnTo(1)} />
          </Box>
        )}
      </Toolbar>
      <Stage about={game.about} follow={game.hand} onKey={game.onKey} touches={touches} height="min(84dvh, 640px)" paint={(pen) => game.paint(pen, palette)} />
      <Note tone={tone}>{text}</Note>
    </>
  );
}
