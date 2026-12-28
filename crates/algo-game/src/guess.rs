//! Bulls and cows: find four different digits. Each guess is answered with how many are in the right place (A) and
//! how many are in another one (B).

use algo_steps::Rng;
use std::fmt;
use std::sync::LazyLock;

pub const LENGTH: usize = 4;
pub const MAX_TURNS: usize = 10;

/// Four different digits, the first may be 0.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Code {
    digits: [u8; LENGTH],
    /// A bit per digit, and a bit per digit and place: comparing two codes is counting bits.
    set: u16,
    places: u64,
}

impl Code {
    fn new(digits: [u8; LENGTH]) -> Self {
        let set = digits.iter().fold(0, |bits, d| bits | 1 << d);
        let places = digits.iter().enumerate().fold(0, |bits, (i, d)| bits | 1 << (i * 10 + *d as usize));
        Self { digits, set, places }
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let digits: Vec<u8> = text.chars().map(|c| c.to_digit(10).map(|d| d as u8).ok_or(format!("“{c}”不是数字"))).collect::<Result<_, _>>()?;
        let digits: [u8; LENGTH] = digits.try_into().map_err(|_| format!("要填 {LENGTH} 个数字"))?;
        let code = Self::new(digits);
        if code.set.count_ones() as usize == LENGTH { Ok(code) } else { Err("数字不能重复".to_string()) }
    }

    pub fn digits(&self) -> [u8; LENGTH] {
        self.digits
    }

    fn answer(&self, guess: &Code) -> Answer {
        let right = (self.places & guess.places).count_ones() as u8;
        Answer { right, moved: (self.set & guess.set).count_ones() as u8 - right }
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.digits.iter().try_for_each(|d| write!(f, "{d}"))
    }
}

impl fmt::Debug for Code {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{self}")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Answer {
    /// In the right place.
    pub right: u8,
    /// Somewhere else.
    pub moved: u8,
}

impl Answer {
    const KINDS: usize = (LENGTH + 1) * (LENGTH + 1);

    fn index(self) -> usize {
        self.right as usize * (LENGTH + 1) + self.moved as usize
    }

    pub fn is_all(self) -> bool {
        self.right as usize == LENGTH
    }
}

impl fmt::Display for Answer {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}A{}B", self.right, self.moved)
    }
}

static ALL: LazyLock<Vec<Code>> = LazyLock::new(|| (0..10_000).filter_map(|n| Code::parse(&format!("{n:04}")).ok()).collect());

/// How many codes there are.
pub fn count() -> usize {
    ALL.len()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turn {
    pub guess: Code,
    pub answer: Answer,
    /// Codes that fit all answers up to this one.
    pub left: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Playing,
    Won,
    Lost,
}

pub struct Guessing {
    /// `None` when the player has one in mind and the computer guesses.
    secret: Option<Code>,
    /// What the computer guesses next.
    next: Option<Code>,
    first: Code,
    turns: Vec<Turn>,
    left: Vec<Code>,
}

impl Guessing {
    pub fn new(computer_guesses: bool, seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        // Two different draws: the first advice must not be the secret.
        let [secret, first] = [(); 2].map(|_| ALL[rng.below(ALL.len())]);
        Self { secret: (!computer_guesses).then_some(secret), next: computer_guesses.then_some(first), first, turns: Vec::new(), left: ALL.clone() }
    }

    pub fn turns(&self) -> &[Turn] {
        &self.turns
    }

    /// How many codes fit all answers.
    pub fn left(&self) -> usize {
        self.left.len()
    }

    pub fn next(&self) -> Option<Code> {
        self.next
    }

    pub fn state(&self) -> State {
        match self.turns.last() {
            Some(turn) if turn.answer.is_all() => State::Won,
            Some(_) if self.turns.len() == MAX_TURNS => State::Lost,
            _ => State::Playing,
        }
    }

    /// Only told when it is over.
    pub fn secret(&self) -> Option<Code> {
        self.secret.filter(|_| self.state() != State::Playing)
    }

    /// The player guesses.
    pub fn guess(&mut self, guess: Code) {
        if let (Some(secret), State::Playing) = (self.secret, self.state()) {
            self.take(guess, secret.answer(&guess));
        }
    }

    /// The answers to the computer's guess that do not contradict the earlier ones.
    pub fn answers(&self) -> Vec<Answer> {
        let Some(next) = self.next else { return Vec::new() };
        let mut answers: Vec<Answer> = self.left.iter().map(|code| code.answer(&next)).collect();
        answers.sort_unstable();
        answers.dedup();
        answers
    }

    /// The player answers the computer's guess. An answer that is not one of [`Self::answers`] changes nothing.
    pub fn answer(&mut self, answer: Answer) {
        if let Some(next) = self.next
            && self.answers().contains(&answer)
        {
            self.take(next, answer);
            self.next = (self.state() == State::Playing).then(|| self.best_guess());
        }
    }

    fn take(&mut self, guess: Code, answer: Answer) {
        self.left.retain(|code| code.answer(&guess) == answer);
        self.turns.push(Turn { guess, answer, left: self.left.len() });
    }

    /// Takes back the last answer to the computer.
    pub fn undo(&mut self) {
        if self.secret.is_none()
            && let Some(last) = self.turns.pop()
        {
            self.left = ALL.iter().filter(|code| self.turns.iter().all(|t| code.answer(&t.guess) == t.answer)).copied().collect();
            self.next = Some(last.guess);
        }
    }

    /// The guess whose answer tells the most: it splits what is left into the smallest groups. A guess that cannot be
    /// right itself may still tell more than all that can.
    pub fn best_guess(&self) -> Code {
        if self.turns.is_empty() {
            // All are the same as long as nothing is known.
            return self.first;
        }
        if let [code] | [code, _] = self.left[..] {
            return code;
        }
        let weights: Vec<f64> = (0..=self.left.len()).map(|n| if n == 0 { 0. } else { n as f64 * (n as f64).log2() }).collect();
        let mut best = (f64::INFINITY, self.left[0]);
        // As long as much is left, a part of the guesses is enough: many split it equally well, and all would take
        // long enough to be felt.
        let step = 1 + self.left.len() / 300;
        // Those that can be right come first and so win when others are only as good.
        for guess in self.left.iter().step_by(step).chain(ALL.iter().step_by(step)) {
            let mut groups = [0usize; Answer::KINDS];
            for code in &self.left {
                groups[code.answer(guess).index()] += 1;
            }
            let rest = groups.iter().map(|n| weights[*n]).sum();
            if rest < best.0 - 1e-9 {
                best = (rest, *guess);
            }
        }
        best.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(text: &str) -> Code {
        Code::parse(text).unwrap()
    }

    #[test]
    fn answers_count_places_and_digits() {
        let answer = |secret: &str, guess: &str| code(secret).answer(&code(guess)).to_string();
        assert_eq!(answer("1234", "1234"), "4A0B");
        assert_eq!(answer("1234", "4321"), "0A4B");
        assert_eq!(answer("0123", "0256"), "1A1B");
        assert_eq!(answer("0123", "4567"), "0A0B");
        assert_eq!(count(), 5040);
        assert!(["", "123", "12345", "1123", "12x4"].iter().all(|text| Code::parse(text).is_err()));
    }

    #[test]
    fn the_computer_finds_every_code_in_time() {
        for (i, secret) in ALL.iter().enumerate().step_by(97) {
            let mut game = Guessing::new(true, i as u64);
            while let Some(next) = game.next() {
                let answer = secret.answer(&next);
                assert!(game.answers().contains(&answer));
                game.answer(answer);
            }
            assert_eq!(game.state(), State::Won, "{secret}");
            assert!(game.turns().len() <= 7, "{} for {secret}", game.turns().len());
        }
    }

    #[test]
    fn following_the_advice_wins() {
        let mut game = Guessing::new(false, 3);
        assert!(game.secret().is_none());
        while game.state() == State::Playing {
            game.guess(game.best_guess());
        }
        assert_eq!((game.state(), game.left()), (State::Won, 1));
        assert_eq!(game.secret(), game.turns().last().map(|t| t.guess));
        let turns = game.turns().len();
        game.guess(code("0123"));
        assert_eq!(game.turns().len(), turns, "nothing changes after the end");
    }

    #[test]
    fn the_first_advice_does_not_give_the_secret_away() {
        let told = (0..500).map(|seed| Guessing::new(false, seed)).filter(|game| Some(game.best_guess()) == game.secret).count();
        assert!(told <= 3, "{told} of 500");
    }

    #[test]
    fn a_game_is_lost_after_the_last_guess() {
        let mut game = Guessing::new(false, 3);
        let secret = game.secret.unwrap();
        let wrong = *ALL.iter().find(|c| **c != secret).unwrap();
        (0..MAX_TURNS + 3).for_each(|_| game.guess(wrong));
        assert_eq!((game.turns().len(), game.state(), game.secret()), (MAX_TURNS, State::Lost, Some(secret)));
    }

    #[test]
    fn an_answer_can_be_taken_back() {
        let mut game = Guessing::new(true, 9);
        let first = game.next();
        game.answer(Answer { right: 1, moved: 1 });
        let (left, second) = (game.left(), game.next());
        game.answer(Answer { right: 0, moved: 2 });
        game.undo();
        assert_eq!((game.left(), game.next(), game.turns().len()), (left, second, 1));
        game.undo();
        assert_eq!((game.left(), game.next()), (count(), first));
        game.answer(Answer { right: 3, moved: 1 });
        assert!(game.turns().is_empty(), "impossible");
    }
}
