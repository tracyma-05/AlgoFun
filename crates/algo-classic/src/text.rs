//! Finding a pattern in a text, and palindromes.

use algo_steps::input::letters;
use crate::method::{Input, Method, Outcome};
use algo_steps::trace::{Cell, Mark, Panel, Recorder};
use algo_steps::{Legend, Role, cells};
use std::ops::Range;

const TEXT: Input = Input { label: "文本", value: "ABABDABACDABABCABAB", hint: "1–40 个字符" };
const PATTERN: Input = Input { label: "模式", value: "ABABCABAB", hint: "1–20 个字符，不长于文本" };

const LEGEND: Legend = &[(Role::Active, "正在比较"), (Role::Done, "已匹配"), (Role::Fail, "不匹配"), (Role::Other, "查表的位置"), (Role::Path, "找到的匹配")];

pub const METHODS: &[Method] = &[
    Method { id: "text.naive", inputs: &[TEXT, PATTERN], legend: LEGEND, run: naive },
    Method { id: "text.kmp", inputs: &[TEXT, PATTERN], legend: LEGEND, run: kmp },
    Method {
        id: "text.boyer-moore",
        inputs: &[Input { value: "HERE IS A SIMPLE EXAMPLE", ..TEXT }, Input { value: "EXAMPLE", ..PATTERN }],
        legend: LEGEND,
        run: boyer_moore,
    },
    Method { id: "text.rabin-karp", inputs: &[TEXT, Input { value: "ABAB", ..PATTERN }], legend: LEGEND, run: rabin_karp },
    Method { id: "text.z", inputs: &[Input { value: "AABXAABXCAABXAABXAY", ..TEXT }, Input { value: "AABXAAB", ..PATTERN }], legend: Z_LEGEND, run: z },
    Method {
        id: "text.manacher",
        inputs: &[Input { label: "文本", value: "BABCBABCBACCBA", hint: "1–24 个字符" }],
        legend: MANACHER_LEGEND,
        run: manacher,
    },
];

/// The text with the pattern below it, in panel 0.
struct Matching {
    r: Recorder,
    text: Vec<char>,
    pattern: Vec<char>,
    found: Vec<usize>,
    compares: u32,
}

impl Matching {
    fn new(inputs: &[&str], extra: impl FnOnce(&[char], &[char]) -> Vec<Panel>) -> Result<Self, String> {
        let text = letters(inputs[0], "文本", 1..=40)?;
        let pattern = letters(inputs[1], "模式", 1..=20)?;
        if pattern.len() > text.len() {
            return Err("模式：不能比文本长".to_string());
        }
        let n = text.len();
        let mut board = Panel::grid("文本与对齐的模式", 2, n).heads(["文本", "模式"].map(String::from), (0..n).map(|i| i.to_string()));
        for (cell, c) in board.cells.iter_mut().zip(&text) {
            *cell = Cell::Char(*c);
        }
        let mut panels = vec![board];
        panels.extend(extra(&text, &pattern));
        Ok(Self { r: Recorder::new(panels), text, pattern, found: Vec::new(), compares: 0 })
    }

    fn last_shift(&self) -> usize {
        self.text.len() - self.pattern.len()
    }

    /// Lays the pattern below the text at `shift`.
    fn align(&mut self, shift: usize) {
        let n = self.text.len();
        for i in 0..n {
            let cell = i.checked_sub(shift).and_then(|j| self.pattern.get(j)).map_or(Cell::Empty, |c| Cell::Char(*c));
            self.r.set(0, n + i, cell);
        }
    }

    fn both(&self, role: Role, from: usize, to: usize) -> [Mark; 2] {
        let n = self.text.len();
        [Mark::span(0, role, from, to), Mark::span(0, role, n + from, n + to)]
    }

    /// The matches so far, then `matched` below the pattern at `shift`, then `marks`.
    fn show(&mut self, note: &'static str, values: &[Cell], shift: usize, matched: Range<usize>, marks: &[Mark]) {
        let m = self.pattern.len();
        let mut all: Vec<Mark> = self.found.iter().map(|at| Mark::span(0, Role::Path, *at, at + m)).collect();
        if !matched.is_empty() {
            all.extend(self.both(Role::Done, shift + matched.start, shift + matched.end));
        }
        all.extend_from_slice(marks);
        self.r.step(note, values, &all);
    }

    /// Compares one letter of the pattern with the text above it.
    fn check(&mut self, shift: usize, j: usize, matched: Range<usize>, extra: &[Mark]) -> bool {
        self.compares += 1;
        self.r.count_compare();
        let (a, b) = (self.text[shift + j], self.pattern[j]);
        let same = a == b;
        let mut marks = self.both(if same { Role::Active } else { Role::Fail }, shift + j, shift + j + 1).to_vec();
        marks.extend_from_slice(extra);
        self.show(if same { "“{}” 与 “{}” 相同" } else { "“{}” 与 “{}” 不同" }, cells![a, b], shift, matched, &marks);
        same
    }

    fn matched(&mut self, shift: usize) {
        self.found.push(shift);
        let m = self.pattern.len();
        let marks = self.both(Role::Path, shift, shift + m);
        self.show("在下标 {} 找到模式", cells![shift], shift, 0..0, &marks);
    }

    fn finish(mut self) -> Outcome {
        self.align(self.text.len());
        self.show("搜索结束", &[], 0, 0..0, &[]);
        let places = self.found.iter().map(usize::to_string).collect::<Vec<_>>().join("、");
        let result = if self.found.is_empty() { "没有找到模式".to_string() } else { format!("找到 {} 处，起始下标：{places}", self.found.len()) };
        Ok((self.r, format!("{result}；共比较 {} 次", self.compares)))
    }
}

fn naive(inputs: &[&str]) -> Outcome {
    let mut s = Matching::new(inputs, |_, _| Vec::new())?;
    for shift in 0..=s.last_shift() {
        s.align(shift);
        let m = s.pattern.len();
        if (0..m).all(|j| s.check(shift, j, 0..j, &[])) {
            s.matched(shift);
        }
    }
    s.finish()
}

fn table(title: &'static str, letters: &[char], row: &'static str) -> Panel {
    let n = letters.len();
    let mut panel = Panel::grid(title, 2, n).heads(["字符".to_string(), row.to_string()], (0..n).map(|i| i.to_string()));
    for (cell, c) in panel.cells.iter_mut().zip(letters) {
        *cell = Cell::Char(*c);
    }
    panel
}

fn kmp(inputs: &[&str]) -> Outcome {
    let mut s = Matching::new(inputs, |_, pattern| vec![table("部分匹配表（最长相等前后缀）", pattern, "长度")])?;
    let m = s.pattern.len();
    let mut borders = vec![0; m];
    s.r.set(1, m, 0);
    s.show("先算模式自己的部分匹配表，第一个是 0", &[], 0, 0..0, &[Mark::at(1, Role::Active, m)]);
    for i in 1..m {
        let mut k = borders[i - 1];
        loop {
            s.r.count_compare();
            s.compares += 1;
            let same = s.pattern[i] == s.pattern[k];
            let role = if same { Role::Active } else { Role::Fail };
            s.show("模式的 “{}” 与前缀的 “{}”", cells![s.pattern[i], s.pattern[k]], 0, 0..0, &[Mark::at(1, role, i), Mark::at(1, role, k)]);
            if same {
                k += 1;
                break;
            }
            if k == 0 {
                break;
            }
            k = borders[k - 1];
        }
        borders[i] = k;
        s.r.set(1, m + i, k);
        s.show("前 {} 个字符的最长相等前后缀是 {}", cells![i + 1, k], 0, 0..0, &[Mark::at(1, Role::Active, m + i)]);
    }
    let (mut shift, mut j) = (0, 0);
    while shift + m <= s.text.len() {
        s.align(shift);
        while j < m && s.check(shift, j, 0..j, &[]) {
            j += 1;
        }
        if j == m {
            s.matched(shift);
        }
        if j == 0 {
            shift += 1;
            continue;
        }
        let keep = borders[j - 1];
        s.show("已匹配 {} 个，其中 {} 个不用重比，右移 {}", cells![j, keep, j - keep], shift, 0..j, &[Mark::at(1, Role::Other, m + j - 1)]);
        shift += j - keep;
        j = keep;
    }
    s.finish()
}

fn boyer_moore(inputs: &[&str]) -> Outcome {
    let distinct = |pattern: &[char]| {
        let mut seen: Vec<char> = Vec::new();
        for c in pattern {
            if !seen.contains(c) {
                seen.push(*c);
            }
        }
        seen
    };
    let mut s = Matching::new(inputs, |_, pattern| {
        let seen = distinct(pattern);
        let mut panel = Panel::grid("坏字符表（字符在模式中最后的位置）", 2, seen.len()).heads(["字符", "位置"].map(String::from), []);
        for (cell, c) in panel.cells.iter_mut().zip(&seen) {
            *cell = Cell::Char(*c);
        }
        vec![panel]
    })?;
    let seen = distinct(&s.pattern);
    let m = s.pattern.len();
    for (i, c) in seen.iter().enumerate() {
        let last = s.pattern.iter().rposition(|p| p == c).unwrap_or(0);
        s.r.set(1, seen.len() + i, last);
        s.show("“{}” 最后出现在模式的 [{}]", cells![*c, last], 0, 0..0, &[Mark::at(1, Role::Active, seen.len() + i)]);
    }
    let mut shift = 0;
    while shift <= s.last_shift() {
        s.align(shift);
        let miss = (0..m).rev().find(|j| !s.check(shift, *j, j + 1..m, &[]));
        let Some(j) = miss else {
            s.matched(shift);
            shift += 1;
            continue;
        };
        let bad = s.text[shift + j];
        match s.pattern.iter().rposition(|p| *p == bad) {
            Some(last) => {
                let step = j.saturating_sub(last).max(1);
                let entry = seen.iter().position(|c| *c == bad).unwrap_or(0);
                s.show("坏字符 “{}” 在模式的 [{}]，右移 {}", cells![bad, last, step], shift, j + 1..m, &[Mark::at(1, Role::Other, seen.len() + entry)]);
                shift += step;
            }
            None => {
                s.show("坏字符 “{}” 不在模式里，整个跳过，右移 {}", cells![bad, j + 1], shift, j + 1..m, &[]);
                shift += j + 1;
            }
        }
    }
    s.finish()
}

const BASE: u64 = 256;
/// Small, so that the numbers are readable and a collision can be seen.
const MODULUS: u64 = 101;

fn rabin_karp(inputs: &[&str]) -> Outcome {
    let mut s = Matching::new(inputs, |_, _| vec![Panel::grid("哈希值（模 101）", 1, 2).heads([], ["模式", "窗口"].map(String::from))])?;
    let m = s.pattern.len();
    let hash = |letters: &[char]| letters.iter().fold(0, |h, c| (h * BASE + *c as u64) % MODULUS);
    let wanted = hash(&s.pattern);
    let mut window = hash(&s.text[..m]);
    let lead = (1..m).fold(1, |p, _| p * BASE % MODULUS);
    s.r.set(1, 0, wanted as i32);
    s.show("模式的哈希是 {}", cells![wanted as i32], 0, 0..0, &[Mark::at(1, Role::Active, 0)]);
    for shift in 0..=s.last_shift() {
        if shift > 0 {
            let (gone, new) = (s.text[shift - 1] as u64 % MODULUS, s.text[shift + m - 1] as u64);
            window = ((window + MODULUS - gone * lead % MODULUS) * BASE + new) % MODULUS;
        }
        s.align(shift);
        s.r.set(1, 1, window as i32);
        let same = window == wanted;
        let mut marks = vec![Mark::at(1, if same { Role::Done } else { Role::Fail }, 1)];
        marks.extend(s.both(Role::Other, shift, shift + m));
        let note = if same { "窗口 [{}..] 的哈希 {} 相同，逐个字符确认" } else { "窗口 [{}..] 的哈希 {} 不同，跳过" };
        s.show(note, cells![shift, window as i32], shift, 0..0, &marks);
        if same {
            if (0..m).all(|j| s.check(shift, j, 0..j, &[])) {
                s.matched(shift);
            } else {
                s.show("哈希相同但内容不同：这是一次冲突", &[], shift, 0..0, &[]);
            }
        }
    }
    s.finish()
}

const Z_LEGEND: Legend = &[(Role::Active, "正在比较"), (Role::Fail, "不匹配"), (Role::Range, "Z 盒子（与前缀相同的一段）"), (Role::Other, "抄自这个 Z 值"), (Role::Path, "找到的匹配")];
/// Between pattern and text; it is in neither, because control characters are dropped on input.
const SEPARATOR: char = '\u{1}';

fn z(inputs: &[&str]) -> Outcome {
    let text = letters(inputs[0], "文本", 1..=40)?;
    let pattern = letters(inputs[1], "模式", 1..=20)?;
    if pattern.len() > text.len() {
        return Err("模式：不能比文本长".to_string());
    }
    let m = pattern.len();
    let joined: Vec<char> = pattern.iter().copied().chain([SEPARATOR]).chain(text).collect();
    let n = joined.len();
    let mut panel = table("模式 + 分隔符 + 文本", &joined, "Z 值");
    panel.cells[m] = Cell::Char('¦');
    let mut r = Recorder::new(vec![panel]);
    let mut lengths = vec![0; n];
    let mut found: Vec<usize> = Vec::new();
    let (mut from, mut to) = (0, 0);
    for i in 1..n {
        let show = |r: &mut Recorder, found: &[usize], (from, to): (usize, usize), note: &'static str, values: &[Cell], marks: &[Mark]| {
            let mut all: Vec<Mark> = vec![Mark::span(0, Role::Range, from, to)];
            all.extend(found.iter().map(|at| Mark::span(0, Role::Path, *at, at + m)));
            all.extend_from_slice(marks);
            r.step(note, values, &all);
        };
        let mut length = 0;
        if i < to {
            length = lengths[i - from].min(to - i);
            let marks = [Mark::at(0, Role::Other, n + i - from), Mark::at(0, Role::Active, i)];
            show(&mut r, &found, (from, to), "[{}] 在盒子里，先抄 Z[{}]，不超过盒子：{}", cells![i, i - from, length], &marks);
        }
        while i + length < n {
            r.count_compare();
            let same = joined[length] == joined[i + length];
            let role = if same { Role::Active } else { Role::Fail };
            show(&mut r, &found, (from, to), "比较 [{}] 与 [{}]", cells![length, i + length], &[Mark::at(0, role, length), Mark::at(0, role, i + length)]);
            if !same {
                break;
            }
            length += 1;
        }
        lengths[i] = length;
        r.set(0, n + i, length);
        if i + length > to {
            (from, to) = (i, i + length);
        }
        if length == m {
            found.push(i);
        }
        show(&mut r, &found, (from, to), "Z[{}] = {}", cells![i, length], &[Mark::at(0, Role::Active, n + i)]);
    }
    let places = found.iter().map(|i| (i - m - 1).to_string()).collect::<Vec<_>>().join("、");
    let compares = r.compares();
    let result = if found.is_empty() { "没有找到模式".to_string() } else { format!("找到 {} 处，在文本的下标：{places}", found.len()) };
    Ok((r, format!("{result}；共比较 {compares} 次")))
}

const MANACHER_LEGEND: Legend =
    &[(Role::Pivot, "当前中心"), (Role::Active, "正在比较"), (Role::Fail, "不匹配"), (Role::Range, "右端最远的回文"), (Role::Other, "对称的中心"), (Role::Path, "最长回文")];

fn manacher(inputs: &[&str]) -> Outcome {
    let text = letters(inputs[0], "文本", 1..=24)?;
    let mut spaced = vec!['·'];
    for c in &text {
        spaced.extend([*c, '·']);
    }
    let n = spaced.len();
    // A letter can be a dot too; at odd places only letters stand, so they are compared by place.
    let same = |a: usize, b: usize| a.is_multiple_of(2) || spaced[a] == spaced[b];
    let mut r = Recorder::new(vec![table("插入间隔后的文本", &spaced, "半径")]);
    let mut radius = vec![0; n];
    let (mut center, mut right) = (0, 0);
    for i in 0..n {
        let range = Mark::span(0, Role::Range, 2 * center - right.min(2 * center), right + 1);
        let mut k = 0;
        if i < right {
            let mirror = 2 * center - i;
            k = radius[mirror].min(right - i);
            r.step("与 [{}] 对称，半径至少是 {}", cells![mirror, k], &[range, Mark::at(0, Role::Other, n + mirror), Mark::at(0, Role::Pivot, i)]);
        }
        while i > k && i + k + 1 < n {
            let (a, b) = (i - k - 1, i + k + 1);
            r.count_compare();
            let equal = same(a, b);
            let role = if equal { Role::Active } else { Role::Fail };
            r.step("以 [{}] 为中心，比较 [{}] 与 [{}]", cells![i, a, b], &[range, Mark::at(0, Role::Pivot, i), Mark::at(0, role, a), Mark::at(0, role, b)]);
            if !equal {
                break;
            }
            k += 1;
        }
        radius[i] = k;
        r.set(0, n + i, k);
        if i + k > right {
            (center, right) = (i, i + k);
        }
        let range = Mark::span(0, Role::Range, 2 * center - right, right + 1);
        r.step("[{}] 的半径是 {}", cells![i, k], &[range, Mark::at(0, Role::Pivot, i), Mark::at(0, Role::Pivot, n + i)]);
    }
    let best = (0..n).rev().max_by_key(|i| radius[*i]).unwrap_or(0);
    let length = radius[best];
    let start = (best - length) / 2;
    r.step("最长回文的长度是 {}", cells![length], &[Mark::span(0, Role::Path, best - length, best + length + 1)]);
    let longest: String = text[start..start + length].iter().collect();
    Ok((r, format!("最长回文子串是“{longest}”，长度 {length}，从下标 {start} 开始")))
}

#[cfg(test)]
mod tests {
    use crate::method::tests::run;

    fn random_text(rng: &mut algo_steps::Rng, n: usize) -> String {
        (0..n).map(|_| (b'a' + rng.below(2) as u8) as char).collect()
    }

    #[test]
    fn every_method_finds_all_matches() {
        let mut rng = algo_steps::Rng::new(8);
        for _ in 0..200 {
            let (n, m) = (1 + rng.below(40), 1 + rng.below(4));
            let (text, pattern) = (random_text(&mut rng, n.max(m)), random_text(&mut rng, m));
            let places: Vec<String> = (0..=text.len() - m).filter(|i| text[*i..].starts_with(&pattern)).map(|i| i.to_string()).collect();
            for id in ["naive", "kmp", "boyer-moore", "rabin-karp", "z"] {
                let result = run(&format!("text.{id}"), &[&text, &pattern]).result;
                let found = result.split('：').nth(1).map_or(String::new(), |rest| rest.split('；').next().unwrap().to_string());
                assert_eq!(found, places.join("、"), "{id} {text} {pattern}");
            }
        }
    }

    #[test]
    fn the_longest_palindrome_is_found() {
        let mut rng = algo_steps::Rng::new(9);
        for _ in 0..200 {
            let n = 1 + rng.below(24);
            let text = random_text(&mut rng, n);
            let is_palindrome = |s: &str| s.bytes().eq(s.bytes().rev());
            let longest = (0..n).flat_map(|i| (i + 1..=n).map(move |j| (i, j))).filter(|(i, j)| is_palindrome(&text[*i..*j])).map(|(i, j)| j - i).max().unwrap();
            let result = run("text.manacher", &[&text]).result;
            assert!(result.contains(&format!("长度 {longest}，")), "{text}: {result}");
        }
        assert!(run("text.manacher", &["a·b"]).result.contains("长度 1，"));
        assert!(run("text.manacher", &["·a·"]).result.contains("长度 3，"));
    }
}
