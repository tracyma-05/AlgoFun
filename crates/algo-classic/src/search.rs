//! Searching an array. Everything but the linear search needs it in order, so it is sorted first.

use algo_steps::input::{number, numbers};
use crate::method::{Input, Method, Outcome};
use algo_steps::trace::{Cell, Mark, Panel, Recorder};
use algo_steps::{Legend, Role, cells};

const COLUMNS: usize = 16;

const LEGEND: Legend = &[(Role::Active, "正在检查"), (Role::Range, "还可能在的范围"), (Role::Other, "另一个探测点"), (Role::Fail, "已排除"), (Role::Done, "找到")];

const UNSORTED: Input = Input { label: "数组", value: "38 27 43 3 9 82 10 55 61 17 29 74", hint: "1–64 个整数，用空格或逗号分隔" };
const SORTED: Input = Input {
    label: "数组",
    value: "3 9 10 17 27 29 38 43 55 61 74 82 90 95 97 104 118 121 130 142",
    hint: "1–64 个整数，会先按升序排好",
};
const TARGET: Input = Input { label: "目标", value: "61", hint: "要查找的整数" };

pub const METHODS: &[Method] = &[
    Method { id: "search.linear", inputs: &[UNSORTED, TARGET], legend: LEGEND, run: linear },
    Method { id: "search.binary", inputs: &[SORTED, TARGET], legend: LEGEND, run: binary },
    Method {
        id: "search.lower-bound",
        inputs: &[
            Input { label: "数组", value: "1 2 2 4 4 4 4 7 7 9 9 9 12 15", hint: "1–64 个整数，会先按升序排好；可以重复" },
            Input { label: "目标", value: "4", hint: "找第一个不小于它的位置" },
        ],
        legend: LEGEND,
        run: lower_bound,
    },
    Method { id: "search.interpolation", inputs: &[SORTED, TARGET], legend: LEGEND, run: interpolation },
    Method { id: "search.jump", inputs: &[SORTED, TARGET], legend: LEGEND, run: jump },
    Method { id: "search.exponential", inputs: &[SORTED, TARGET], legend: LEGEND, run: exponential },
    Method { id: "search.fibonacci", inputs: &[SORTED, TARGET], legend: LEGEND, run: fibonacci },
    Method {
        id: "search.ternary",
        inputs: &[Input { label: "单峰数组", value: "2 5 9 14 20 27 33 41 38 30 22 15 7 1", hint: "3–64 个整数，先严格上升，再严格下降" }],
        legend: LEGEND,
        run: ternary,
    },
];

struct Search {
    r: Recorder,
    values: Vec<i32>,
    target: i32,
}

impl Search {
    fn new(inputs: &[&str], sort: bool) -> Result<Self, String> {
        let mut values = numbers(inputs[0], "数组", 1..=64, -9999..=9999)?;
        let target = number(inputs[1], "目标", -9999..=9999)?;
        if sort {
            values.sort_unstable();
        }
        Ok(Self { r: recorder(&values), values, target })
    }

    /// Everything outside `from..to` is ruled out.
    fn show(&mut self, note: &'static str, values: &[Cell], (from, to): (usize, usize), marks: &[Mark]) {
        let n = self.values.len();
        let mut all = vec![Mark::span(0, Role::Fail, 0, from.min(n)), Mark::span(0, Role::Range, from.min(n), to.clamp(from.min(n), n)), Mark::span(0, Role::Fail, to.min(n), n)];
        all.extend_from_slice(marks);
        self.r.step(note, values, &all);
    }

    fn check(&mut self, at: usize, range: (usize, usize)) -> std::cmp::Ordering {
        self.r.count_compare();
        let (value, target) = (self.values[at], self.target);
        self.show("检查 [{}]={}，目标 {}", cells![at, value, target], range, &[Mark::at(0, Role::Active, at)]);
        value.cmp(&target)
    }

    fn found(mut self, at: usize) -> Outcome {
        self.show("找到了：[{}]={}", cells![at, self.values[at]], (at, at + 1), &[Mark::at(0, Role::Done, at)]);
        let compares = self.r.compares();
        Ok((self.r, format!("目标 {} 在下标 {at}，共检查 {compares} 次", self.target)))
    }

    fn missing(mut self) -> Outcome {
        self.show("范围空了，数组里没有它", &[], (0, 0), &[]);
        let compares = self.r.compares();
        Ok((self.r, format!("数组里没有 {}，共检查 {compares} 次", self.target)))
    }

    fn finish(self, found: Option<usize>) -> Outcome {
        match found {
            Some(at) => self.found(at),
            None => self.missing(),
        }
    }

    /// Looks for the target in `from..to`.
    fn halve(&mut self, mut from: usize, mut to: usize) -> Option<usize> {
        while from < to {
            let middle = from + (to - from) / 2;
            match self.check(middle, (from, to)) {
                std::cmp::Ordering::Equal => return Some(middle),
                std::cmp::Ordering::Less => from = middle + 1,
                std::cmp::Ordering::Greater => to = middle,
            }
        }
        None
    }
}

fn recorder(values: &[i32]) -> Recorder {
    Recorder::new(vec![Panel::array("数组", values.iter().map(|v| Cell::Num(*v)).collect(), COLUMNS)])
}

fn linear(inputs: &[&str]) -> Outcome {
    let mut s = Search::new(inputs, false)?;
    let n = s.values.len();
    let found = (0..n).find(|i| s.check(*i, (*i, n)).is_eq());
    s.finish(found)
}

fn binary(inputs: &[&str]) -> Outcome {
    let mut s = Search::new(inputs, true)?;
    let found = s.halve(0, s.values.len());
    s.finish(found)
}

fn lower_bound(inputs: &[&str]) -> Outcome {
    let mut s = Search::new(inputs, true)?;
    let (mut from, mut to) = (0, s.values.len());
    while from < to {
        let middle = from + (to - from) / 2;
        if s.check(middle, (from, to)).is_lt() {
            from = middle + 1;
        } else {
            to = middle;
        }
    }
    let Some(value) = s.values.get(from).copied() else {
        s.show("所有数都比 {} 小", cells![s.target], (0, 0), &[]);
        return Ok((s.r, format!("没有不小于 {} 的数，插入位置是末尾 {from}", s.target)));
    };
    s.show("左边界是 [{}]={}", cells![from, value], (from, from + 1), &[Mark::at(0, Role::Done, from)]);
    Ok((s.r, format!("第一个不小于 {} 的数在下标 {from}，它是 {value}", s.target)))
}

fn interpolation(inputs: &[&str]) -> Outcome {
    let mut s = Search::new(inputs, true)?;
    let (mut from, mut to) = (0, s.values.len());
    let mut found = None;
    while from < to && s.values[from] <= s.target && s.target <= s.values[to - 1] {
        let (low, high) = (s.values[from], s.values[to - 1]);
        let guess = if high == low { from } else { from + ((s.target - low) as i64 * (to - 1 - from) as i64 / (high - low) as i64) as usize };
        s.show("按比例估计：{} 在 {} 和 {} 之间，先看 [{}]", cells![s.target, low, high, guess], (from, to), &[Mark::at(0, Role::Other, guess)]);
        match s.check(guess, (from, to)) {
            std::cmp::Ordering::Equal => {
                found = Some(guess);
                break;
            }
            std::cmp::Ordering::Less => from = guess + 1,
            std::cmp::Ordering::Greater => to = guess,
        }
    }
    s.finish(found)
}

fn jump(inputs: &[&str]) -> Outcome {
    let mut s = Search::new(inputs, true)?;
    let n = s.values.len();
    let block = n.isqrt();
    let mut from = 0;
    let mut end = block.min(n);
    while s.check(end - 1, (from, n)).is_lt() {
        from = end;
        if from == n {
            return s.missing();
        }
        end = (end + block).min(n);
    }
    let found = (from..end).find(|i| s.check(*i, (*i, end)).is_eq());
    s.finish(found)
}

fn exponential(inputs: &[&str]) -> Outcome {
    let mut s = Search::new(inputs, true)?;
    let n = s.values.len();
    let mut bound = 1;
    while bound < n && s.check(bound, (bound / 2, n)).is_lt() {
        bound *= 2;
    }
    let (from, to) = (bound / 2, (bound + 1).min(n));
    s.show("目标只可能在 [{}..{}]，改用二分", cells![from, to - 1], (from, to), &[]);
    let found = s.halve(from, to);
    s.finish(found)
}

fn fibonacci(inputs: &[&str]) -> Outcome {
    let mut s = Search::new(inputs, true)?;
    let n = s.values.len();
    // Three neighbors of the sequence, `large` = `middle` + `small`.
    let (mut small, mut middle, mut large) = (0, 1, 1);
    while large < n {
        (small, middle, large) = (middle, large, middle + large);
    }
    let mut from = 0;
    let mut found = None;
    while large > 1 && from < n {
        let at = (from + small - 1).min(n - 1);
        s.show("区间长 {} = {} + {}，看 [{}]", cells![large, small, middle, at], (from, from + large), &[Mark::at(0, Role::Other, at)]);
        match s.check(at, (from, from + large)) {
            std::cmp::Ordering::Equal => {
                found = Some(at);
                break;
            }
            std::cmp::Ordering::Less => {
                from = at + 1;
                (small, middle, large) = (middle - small, small, middle);
            }
            std::cmp::Ordering::Greater => (small, middle, large) = (2 * small - middle, middle - small, small),
        }
    }
    if found.is_none() && from < n && s.check(from, (from, from + 1)).is_eq() {
        found = Some(from);
    }
    s.finish(found)
}

fn ternary(inputs: &[&str]) -> Outcome {
    let values = numbers(inputs[0], "单峰数组", 3..=64, -9999..=9999)?;
    let top = (0..values.len()).max_by_key(|i| values[*i]).unwrap_or(0);
    if !values[..=top].is_sorted_by(|a, b| a < b) || !values[top..].is_sorted_by(|a, b| a > b) {
        return Err("单峰数组：要先严格上升，再严格下降".to_string());
    }
    let mut s = Search { r: recorder(&values), values, target: 0 };
    let (mut from, mut to) = (0, s.values.len());
    while to - from > 3 {
        let third = (to - from) / 3;
        let (a, b) = (from + third, to - 1 - third);
        s.r.count_compare();
        s.show("比较 [{}]={} 与 [{}]={}", cells![a, s.values[a], b, s.values[b]], (from, to), &[Mark::at(0, Role::Active, a), Mark::at(0, Role::Other, b)]);
        match s.values[a].cmp(&s.values[b]) {
            std::cmp::Ordering::Less => from = a + 1,
            std::cmp::Ordering::Greater => to = b,
            std::cmp::Ordering::Equal => (from, to) = (a, b + 1),
        }
    }
    let at = (from..to).max_by_key(|i| s.values[*i]).unwrap_or(from);
    s.show("只剩 {} 个，取较大的 {}", cells![to - from, s.values[at]], (from, to), &[Mark::at(0, Role::Done, at)]);
    let peak = s.values[at];
    Ok((s.r, format!("峰值是 {peak}，在下标 {at}")))
}

#[cfg(test)]
mod tests {
    use crate::method::tests::run;

    #[test]
    fn all_searches_agree_with_the_standard_library() {
        let mut rng = algo_steps::Rng::new(4);
        for n in 1..=64 {
            let mut values: Vec<i32> = (0..n).map(|_| rng.below(90) as i32).collect();
            values.sort_unstable();
            let text = values.iter().map(i32::to_string).collect::<Vec<_>>().join(" ");
            for target in [values[0], values[n - 1], values[n / 2], rng.below(90) as i32, 91, -1] {
                for id in ["linear", "binary", "interpolation", "jump", "exponential", "fibonacci"] {
                    let result = run(&format!("search.{id}"), &[&text, &target.to_string()]).result;
                    let found = result.split("下标 ").nth(1).map(|rest| rest.split('，').next().unwrap().parse::<usize>().unwrap());
                    assert_eq!(found.is_some(), values.contains(&target), "{id} {values:?} {target}: {result}");
                    assert!(found.is_none_or(|i| values[i] == target), "{id} {values:?} {target}: {result}");
                }
                let result = run("search.lower-bound", &[&text, &target.to_string()]).result;
                let place = values.partition_point(|v| *v < target);
                assert!(result.contains(&format!("下标 {place}，")) || (place == n && result.contains(&format!("末尾 {n}"))), "{result}");
            }
        }
    }

    #[test]
    fn the_peak_is_found_wherever_it_is() {
        for n in 3..=64 {
            for top in 0..n {
                let text = (0..n).map(|i| (200 - 2 * (i as i32 - top as i32).abs()).to_string()).collect::<Vec<_>>().join(",");
                assert_eq!(run("search.ternary", &[&text]).result, format!("峰值是 200，在下标 {top}"));
            }
        }
        assert!(crate::method::find("search.ternary").unwrap().run(&["1 1 1"]).is_err());
    }
}
