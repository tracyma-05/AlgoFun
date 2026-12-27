//! Number theory.

use algo_steps::input::number;
use crate::method::{Input, Method, Outcome};
use algo_steps::trace::{Cell, Mark, Panel, Recorder};
use algo_steps::{Legend, Role, cells};

const SIEVE: Legend = &[(Role::Active, "正在划掉"), (Role::Pivot, "当前的数"), (Role::Other, "用到的质数"), (Role::Faint, "合数"), (Role::Done, "质数")];
const UPPER: Input = Input { label: "上限", value: "120", hint: "10–200" };

pub const METHODS: &[Method] = &[
    Method { id: "number.eratosthenes", inputs: &[UPPER], legend: SIEVE, run: eratosthenes },
    Method { id: "number.euler-sieve", inputs: &[UPPER], legend: SIEVE, run: euler },
    Method {
        id: "number.gcd",
        inputs: &[Input { label: "a", value: "252", hint: "1–1000000000" }, Input { label: "b", value: "105", hint: "1–1000000000" }],
        legend: &[(Role::Active, "正在计算"), (Role::Other, "移到下一行"), (Role::Path, "最大公约数")],
        run: gcd,
    },
    Method {
        id: "number.power",
        inputs: &[
            Input { label: "底数", value: "3", hint: "0–10000" },
            Input { label: "指数", value: "200", hint: "0–1000000000" },
            Input { label: "模数", value: "1009", hint: "2–10000" },
        ],
        legend: &[(Role::Active, "正在计算"), (Role::Best, "这一位是 1，乘进结果"), (Role::Faint, "这一位是 0，跳过"), (Role::Path, "结果")],
        run: power,
    },
];

const COLUMNS: usize = 20;

struct Sieve {
    r: Recorder,
    upper: usize,
    composite: Vec<bool>,
    primes: Vec<usize>,
}

impl Sieve {
    fn new(inputs: &[&str], extra: bool) -> Result<Self, String> {
        let upper = number(inputs[0], "上限", 10..=200)? as usize;
        let mut panel = Panel::array("从 1 开始的整数", (1..=upper).map(Cell::from).collect(), COLUMNS);
        panel.column_heads.clear();
        panel.row_heads.clear();
        let mut panels = vec![panel];
        if extra {
            // There are 46 primes up to 200.
            panels.push(Panel::grid("质数表", 3, COLUMNS));
        }
        let mut composite = vec![false; upper + 1];
        composite[1] = true;
        Ok(Self { r: Recorder::new(panels), upper, composite, primes: Vec::new() })
    }

    fn at(role: Role, value: usize) -> Mark {
        Mark::at(0, role, value - 1)
    }

    fn show(&mut self, note: &'static str, values: &[Cell], extra: &[Mark]) {
        let mut marks: Vec<Mark> = Vec::new();
        for value in (1..=self.upper).filter(|v| self.composite[*v]) {
            match marks.last_mut() {
                Some(last) if last.to as usize == value - 1 => last.to += 1,
                _ => marks.push(Self::at(Role::Faint, value)),
            }
        }
        marks.extend(self.primes.iter().map(|p| Self::at(Role::Done, *p)));
        marks.extend_from_slice(extra);
        self.r.step(note, values, &marks);
    }

    fn finish(mut self) -> Outcome {
        self.show("筛完了", &[], &[]);
        let (count, work) = (self.primes.len(), self.r.compares());
        Ok((self.r, format!("{} 以内有 {count} 个质数，共划了 {work} 次", self.upper)))
    }
}

fn eratosthenes(inputs: &[&str]) -> Outcome {
    let mut s = Sieve::new(inputs, false)?;
    for p in 2..=s.upper {
        if s.composite[p] {
            continue;
        }
        s.primes.push(p);
        if p * p > s.upper {
            s.show("{} 没有被划掉，是质数", cells![p], &[Sieve::at(Role::Pivot, p)]);
            continue;
        }
        s.show("{} 是质数，从 {}² 开始划掉它的倍数", cells![p, p], &[Sieve::at(Role::Pivot, p)]);
        for multiple in (p * p..=s.upper).step_by(p) {
            s.r.count_compare();
            let again = s.composite[multiple];
            s.composite[multiple] = true;
            let note = if again { "{} = {} × {}，之前已经划过" } else { "划掉 {} = {} × {}" };
            s.show(note, cells![multiple, p, multiple / p], &[Sieve::at(Role::Pivot, p), Sieve::at(Role::Active, multiple)]);
        }
    }
    s.finish()
}

fn euler(inputs: &[&str]) -> Outcome {
    let mut s = Sieve::new(inputs, true)?;
    for i in 2..=s.upper {
        if !s.composite[i] {
            s.r.set(1, s.primes.len(), i);
            s.primes.push(i);
            s.show("{} 没有被划掉，加入质数表", cells![i], &[Sieve::at(Role::Pivot, i), Mark::at(1, Role::Pivot, s.primes.len() - 1)]);
        }
        for k in 0..s.primes.len() {
            let p = s.primes[k];
            if i * p > s.upper {
                break;
            }
            s.r.count_compare();
            s.composite[i * p] = true;
            s.show("用最小质因数 {} 划掉 {} = {} × {}", cells![p, i * p, i, p], &[Sieve::at(Role::Pivot, i), Mark::at(1, Role::Other, k), Sieve::at(Role::Active, i * p)]);
            if i.is_multiple_of(p) {
                s.show("{} 能被 {} 整除，后面的留给更大的数来划", cells![i, p], &[Sieve::at(Role::Pivot, i), Mark::at(1, Role::Other, k)]);
                break;
            }
        }
    }
    s.finish()
}

fn gcd(inputs: &[&str]) -> Outcome {
    let a = number(inputs[0], "a", 1..=1_000_000_000)?;
    let b = number(inputs[1], "b", 1..=1_000_000_000)?;
    let mut rows = 1;
    let (mut x, mut y) = (a, b);
    while y != 0 {
        (x, y) = (y, x % y);
        rows += 1;
    }
    let (mut x, mut y) = (a, b);
    let mut r = Recorder::new(vec![Panel::grid("辗转相除", rows, 4).heads((1..=rows).map(|i| i.to_string()), ["a", "b", "商", "余数"].map(String::from))]);
    r.set(0, 0, x);
    r.set(0, 1, y);
    r.step("从 a={}、b={} 开始", cells![x, y], &[Mark::span(0, Role::Active, 0, 2)]);
    let mut row = 0;
    while y != 0 {
        let (quotient, rest) = (x / y, x % y);
        r.count_compare();
        r.set(0, row * 4 + 2, quotient);
        r.set(0, row * 4 + 3, rest);
        r.step("{} = {} × {} + {}", cells![x, y, quotient, rest], &[Mark::span(0, Role::Active, row * 4, row * 4 + 4)]);
        (x, y) = (y, rest);
        row += 1;
        r.set(0, row * 4, x);
        r.set(0, row * 4 + 1, y);
        let from = (row - 1) * 4;
        r.step("除数变成 a，余数变成 b", &[], &[Mark::at(0, Role::Other, from + 1), Mark::at(0, Role::Other, from + 3), Mark::span(0, Role::Active, row * 4, row * 4 + 2)]);
    }
    r.step("余数是 0，a 就是最大公约数 {}", cells![x], &[Mark::at(0, Role::Path, row * 4)]);
    let common = i64::from(a) / i64::from(x) * i64::from(b);
    Ok((r, format!("最大公约数 {x}，最小公倍数 {common}，除了 {row} 次")))
}

fn power(inputs: &[&str]) -> Outcome {
    let base = number(inputs[0], "底数", 0..=10_000)?;
    let exponent = number(inputs[1], "指数", 0..=1_000_000_000)?;
    let modulus = number(inputs[2], "模数", 2..=10_000)?;
    let bits = (exponent.checked_ilog2().unwrap_or(0) + 1) as usize;
    let heads = (0..bits).map(|i| format!("2^{i}"));
    let mut r = Recorder::new(vec![Panel::grid("指数的二进制位（低位在上）", bits, 3).heads(heads, ["位", "底数的幂", "结果"].map(String::from))]);
    let mut square = base % modulus;
    let mut result = 1;
    for bit in 0..bits {
        let row = bit * 3;
        let one = exponent >> bit & 1 == 1;
        r.set(0, row, i32::from(one));
        r.set(0, row + 1, square);
        r.step("第 {} 位是 {}，底数的幂是 {}", cells![bit, i32::from(one), square], &[Mark::span(0, Role::Active, row, row + 2)]);
        if one {
            let before = result;
            result = result * square % modulus;
            r.count_writes(1);
            r.set(0, row + 2, result);
            r.step("结果 {} × {} mod {} = {}", cells![before, square, modulus, result], &[Mark::span(0, Role::Best, row, row + 3)]);
        } else {
            r.set(0, row + 2, result);
            r.step("结果不变，还是 {}", cells![result], &[Mark::span(0, Role::Faint, row, row + 3)]);
        }
        square = square * square % modulus;
    }
    r.step("算完了", &[], &[Mark::at(0, Role::Path, bits * 3 - 1)]);
    Ok((r, format!("{base}^{exponent} mod {modulus} = {result}，只处理了 {bits} 位")))
}

#[cfg(test)]
mod tests {
    use crate::method::tests::run;

    #[test]
    fn known_answers() {
        for (upper, count) in [("10", 4), ("100", 25), ("200", 46)] {
            for id in ["number.eratosthenes", "number.euler-sieve"] {
                assert!(run(id, &[upper]).result.contains(&format!("有 {count} 个质数")), "{id} {upper}");
            }
        }
        // Each composite number is crossed out exactly once.
        assert!(run("number.euler-sieve", &["100"]).result.ends_with("共划了 74 次"));
        assert_eq!(run("number.gcd", &["252", "105"]).result, "最大公约数 21，最小公倍数 1260，除了 3 次");
        assert_eq!(run("number.gcd", &["1000000000", "999999999"]).result, "最大公约数 1，最小公倍数 999999999000000000，除了 2 次");
        assert!(run("number.power", &["3", "200", "1009"]).result.contains("= "));
        assert!(run("number.power", &["2", "10", "1000"]).result.contains("= 24，"));
        assert!(run("number.power", &["7", "0", "13"]).result.contains("= 1，"));
        assert!(run("number.power", &["10000", "1000000000", "9999"]).result.contains("= 1，"));
    }
}
