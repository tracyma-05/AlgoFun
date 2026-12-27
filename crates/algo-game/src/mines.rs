//! Minesweeper.

use algo_steps::Rng;

pub const MIN_SIDE: usize = 5;
pub const MAX_SIDE: usize = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Cover {
    #[default]
    Closed,
    Flagged,
    Open,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Field {
    pub mine: bool,
    /// Mines on the fields around.
    pub near: u8,
    pub cover: Cover,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Playing,
    Won,
    /// The mine that was opened.
    Lost(usize),
}

pub struct Mines {
    pub rows: usize,
    pub columns: usize,
    pub mines: usize,
    fields: Vec<Field>,
    state: State,
    /// Mines are laid with the first field that is opened, so that it is never one of them.
    laid: bool,
    rng: Rng,
}

impl Mines {
    pub fn new(rows: usize, columns: usize, mines: usize, seed: u64) -> Self {
        let (rows, columns) = (rows.clamp(MIN_SIDE, MAX_SIDE), columns.clamp(MIN_SIDE, MAX_SIDE));
        let mines = mines.clamp(1, rows * columns - 9);
        Self { rows, columns, mines, fields: vec![Field::default(); rows * columns], state: State::Playing, laid: false, rng: Rng::new(seed) }
    }

    pub fn fields(&self) -> &[Field] {
        &self.fields
    }

    pub fn state(&self) -> State {
        self.state
    }

    pub fn has_started(&self) -> bool {
        self.laid
    }

    pub fn flags(&self) -> usize {
        self.fields.iter().filter(|f| f.cover == Cover::Flagged).count()
    }

    fn around(&self, at: usize) -> impl Iterator<Item = usize> + use<> {
        let (rows, columns) = (self.rows, self.columns);
        let (row, column) = (at / columns, at % columns);
        let rows = row.saturating_sub(1)..=(row + 1).min(rows - 1);
        rows.flat_map(move |r| (column.saturating_sub(1)..=(column + 1).min(columns - 1)).map(move |c| r * columns + c)).filter(move |i| *i != at)
    }

    fn lay(&mut self, first: usize) {
        self.laid = true;
        let near: Vec<usize> = self.around(first).chain([first]).collect();
        let mut free: Vec<usize> = (0..self.fields.len()).filter(|i| !near.contains(i)).collect();
        self.rng.shuffle(&mut free);
        for mine in free.into_iter().take(self.mines) {
            self.fields[mine].mine = true;
            for i in self.around(mine) {
                self.fields[i].near += 1;
            }
        }
    }

    /// Opens a field, and everything around it as long as there is no mine near.
    pub fn open(&mut self, at: usize) {
        if self.state != State::Playing || self.fields[at].cover != Cover::Closed {
            return;
        }
        if !self.laid {
            self.lay(at);
        }
        if self.fields[at].mine {
            self.state = State::Lost(at);
            return;
        }
        let mut open = vec![at];
        while let Some(i) = open.pop() {
            if self.fields[i].cover != Cover::Closed {
                continue;
            }
            self.fields[i].cover = Cover::Open;
            if self.fields[i].near == 0 {
                open.extend(self.around(i));
            }
        }
        if self.fields.iter().all(|f| f.mine || f.cover == Cover::Open) {
            self.state = State::Won;
        }
    }

    pub fn toggle_flag(&mut self, at: usize) {
        if self.state != State::Playing {
            return;
        }
        let cover = &mut self.fields[at].cover;
        *cover = match cover {
            Cover::Closed => Cover::Flagged,
            Cover::Flagged => Cover::Closed,
            Cover::Open => Cover::Open,
        };
    }

    /// Opens the closed fields around an open one that has as many flags as mines near it.
    pub fn open_around(&mut self, at: usize) {
        let field = self.fields[at];
        let flags = self.around(at).filter(|i| self.fields[*i].cover == Cover::Flagged).count();
        if field.cover == Cover::Open && field.near > 0 && flags == field.near as usize {
            self.around(at).for_each(|i| self.open(i));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_field_and_those_around_it_are_safe() {
        for seed in 0..100 {
            let mut game = Mines::new(9, 9, 72, seed);
            game.open(40);
            assert_eq!((game.fields.iter().filter(|f| f.mine).count(), game.fields[40].near), (72, 0));
            assert_eq!(game.state(), State::Won);
        }
    }

    #[test]
    fn numbers_count_the_mines_around() {
        let mut game = Mines::new(12, 20, 40, 3);
        game.open(0);
        for i in 0..240 {
            assert_eq!(game.fields[i].near as usize, game.around(i).filter(|j| game.fields[*j].mine).count());
        }
    }

    #[test]
    fn a_game_can_be_won_and_lost() {
        let mut game = Mines::new(10, 10, 12, 5);
        game.open(55);
        let mine = game.fields.iter().position(|f| f.mine).unwrap();
        game.toggle_flag(mine);
        game.open(mine);
        assert_eq!((game.state(), game.flags()), (State::Playing, 1), "a flag protects");
        for i in 0..100 {
            if !game.fields[i].mine {
                game.open(i);
            }
        }
        assert_eq!(game.state(), State::Won);
        let mut game = Mines::new(10, 10, 12, 5);
        game.open(55);
        game.open(mine);
        assert_eq!(game.state(), State::Lost(mine));
        game.toggle_flag(0);
        assert_eq!(game.flags(), 0, "nothing changes after the end");
    }

    #[test]
    fn opening_around_needs_all_flags() {
        let mut game = Mines::new(10, 10, 12, 5);
        game.open(55);
        let edge = (0..100).find(|i| game.fields[*i].cover == Cover::Open && game.fields[*i].near > 0).unwrap();
        let closed = |g: &Mines| g.fields.iter().filter(|f| f.cover == Cover::Closed).count();
        let before = closed(&game);
        game.open_around(edge);
        assert_eq!(closed(&game), before);
        let mines: Vec<usize> = game.around(edge).filter(|i| game.fields[*i].mine).collect();
        mines.into_iter().for_each(|i| game.toggle_flag(i));
        game.open_around(edge);
        assert!(game.around(edge).all(|i| game.fields[i].cover != Cover::Closed) && game.state() != State::Lost(edge));
    }
}
