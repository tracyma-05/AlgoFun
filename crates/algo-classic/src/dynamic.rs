//! Dynamic programming: tables that are filled from smaller answers.

use algo_steps::input::{letters, number, numbers};
use crate::method::{Input, Method, Outcome};
use algo_steps::trace::{Cell, Mark, Panel, Recorder};
use algo_steps::{Legend, Role, cells};

const LEGEND: Legend = &[(Role::Active, "正在计算"), (Role::Other, "用到的子问题"), (Role::Best, "被选中的子问题"), (Role::Path, "回溯得到的答案")];

const WEIGHTS: Input = Input { label: "重量", value: "2 3 4 5", hint: "1–10 个 1–30 的整数" };
const VALUES: Input = Input { label: "价值", value: "3 4 5 6", hint: "与重量一一对应，1–999" };
const CAPACITY: Input = Input { label: "容量", value: "8", hint: "1–30" };
const FIRST: Input = Input { label: "文本 A", value: "ABCBDAB", hint: "1–16 个字符" };
const SECOND: Input = Input { label: "文本 B", value: "BDCABA", hint: "1–16 个字符" };

pub const METHODS: &[Method] = &[
    Method { id: "dp.knapsack", inputs: &[WEIGHTS, VALUES, CAPACITY], legend: LEGEND, run: |i| knapsack(i, false) },
    Method { id: "dp.knapsack-unbounded", inputs: &[WEIGHTS, Input { value: "3 5 6 8", ..VALUES }, CAPACITY], legend: LEGEND, run: |i| knapsack(i, true) },
    Method {
        id: "dp.coins",
        inputs: &[Input { label: "面值", value: "1 5 11", hint: "1–8 个 1–60 的整数" }, Input { label: "金额", value: "15", hint: "1–60" }],
        legend: LEGEND,
        run: coins,
    },
    Method { id: "dp.lcs", inputs: &[FIRST, SECOND], legend: LEGEND, run: longest_common },
    Method {
        id: "dp.edit-distance",
        inputs: &[Input { value: "kitten", ..FIRST }, Input { value: "sitting", ..SECOND }],
        legend: LEGEND,
        run: edit_distance,
    },
    Method { id: "dp.lis", inputs: &[Input { label: "数组", value: "10 9 2 5 3 7 101 18 20 4", hint: "1–24 个整数" }], legend: LEGEND, run: longest_rising },
    Method {
        id: "dp.max-subarray",
        inputs: &[Input { label: "数组", value: "-2 1 -3 4 -1 2 1 -5 4", hint: "1–24 个整数" }],
        legend: KADANE,
        run: max_subarray,
    },
    Method {
        id: "dp.matrix-chain",
        inputs: &[Input { label: "维度", value: "30 35 15 5 10 20 25", hint: "2–11 个 1–100 的整数；第 i 个矩阵是 p[i-1]×p[i]" }],
        legend: LEGEND,
        run: matrix_chain,
    },
    Method {
        id: "dp.floyd",
        inputs: &[
            Input { label: "顶点数", value: "4", hint: "2–10" },
            Input { label: "有向边", value: "0 1 3, 0 3 7, 1 0 8, 1 2 2, 2 0 5, 2 3 1, 3 0 2", hint: "每三个数是一条边：起点 终点 权重（-99–99）" },
        ],
        legend: LEGEND,
        run: floyd,
    },
];

fn at(role: Role, cell: usize) -> Mark {
    Mark::at(0, role, cell)
}

fn names(prefix: &str, range: std::ops::Range<usize>) -> Vec<String> {
    range.map(|i| format!("{prefix}{i}")).collect()
}

fn knapsack(inputs: &[&str], unbounded: bool) -> Outcome {
    let weights = numbers(inputs[0], "重量", 1..=10, 1..=30)?;
    let values = numbers(inputs[1], "价值", 1..=10, 1..=999)?;
    let capacity = number(inputs[2], "容量", 1..=30)? as usize;
    if weights.len() != values.len() {
        return Err(format!("价值：个数（{}）要与重量（{}）相同", values.len(), weights.len()));
    }
    let n = weights.len();
    let columns = capacity + 1;
    let rows = std::iter::once("无".to_string()).chain((0..n).map(|i| format!("重{} 值{}", weights[i], values[i])));
    let mut r = Recorder::new(vec![Panel::grid("前几种物品（行）、容量（列）下的最大价值", n + 1, columns).heads(rows, names("", 0..columns))]);
    let cell = |i: usize, w: usize| i * columns + w;
    for w in 0..columns {
        r.set(0, cell(0, w), 0);
    }
    r.step("没有物品时价值是 0", &[], &[Mark::span(0, Role::Active, 0, columns)]);
    for i in 1..=n {
        let (weight, value) = (weights[i - 1] as usize, values[i - 1]);
        for w in 0..columns {
            let skip = r.num(0, cell(i - 1, w));
            let above = cell(i - 1, w);
            if weight > w {
                r.set(0, cell(i, w), skip);
                r.step("容量 {} 放不下重 {} 的物品，沿用上一行 {}", cells![w, weight, skip], &[at(Role::Best, above), at(Role::Active, cell(i, w))]);
                continue;
            }
            // A thing that may be taken again builds on its own row.
            let rest = cell(if unbounded { i } else { i - 1 }, w - weight);
            let take = r.num(0, rest) + value;
            r.count_compare();
            r.set(0, cell(i, w), take.max(skip));
            let (from_skip, from_take) = if take > skip { (Role::Other, Role::Best) } else { (Role::Best, Role::Other) };
            r.step("不拿 {}，拿 {} + {}：取 {}", cells![skip, take - value, value, take.max(skip)], &[at(from_skip, above), at(from_take, rest), at(Role::Active, cell(i, w))]);
        }
    }
    let best = r.num(0, cell(n, capacity));
    let mut path = vec![at(Role::Path, cell(n, capacity))];
    let (mut i, mut w) = (n, capacity);
    let mut taken = vec![0; n];
    while i > 0 && w > 0 {
        if r.num(0, cell(i, w)) == r.num(0, cell(i - 1, w)) {
            i -= 1;
            path.push(at(Role::Path, cell(i, w)));
            r.step("与上一行相同：不拿这种物品", &[], &path);
        } else {
            taken[i - 1] += 1;
            let (weight, value) = (weights[i - 1], values[i - 1]);
            w -= weight as usize;
            if !unbounded {
                i -= 1;
            }
            path.push(at(Role::Path, cell(i, w)));
            r.step("比上一行大：拿重 {} 值 {} 的物品，剩余容量 {}", cells![weight, value, w], &path);
        }
    }
    let list = taken.iter().enumerate().filter(|(_, n)| **n > 0).map(|(i, n)| format!("重{} 值{} × {n}", weights[i], values[i])).collect::<Vec<_>>().join("，");
    Ok((r, if list.is_empty() { "什么都放不下，最大价值 0".to_string() } else { format!("最大价值 {best}：{list}") }))
}

fn coins(inputs: &[&str]) -> Outcome {
    let coins = numbers(inputs[0], "面值", 1..=8, 1..=60)?;
    let amount = number(inputs[1], "金额", 1..=60)? as usize;
    let mut panel = Panel::array("凑出每个金额的最少硬币数（下标是金额）", vec![Cell::Infinity; amount + 1], 16);
    panel.cells[0] = Cell::Num(0);
    let mut r = Recorder::new(vec![panel]);
    let mut last = vec![0; amount + 1];
    for a in 1..=amount {
        for coin in &coins {
            let coin = *coin as usize;
            if coin > a {
                continue;
            }
            let from = a - coin;
            r.count_compare();
            let Cell::Num(before) = r.get(0, from) else {
                r.step("金额 {} 用面值 {}：金额 {} 凑不出来", cells![a, coin, from], &[at(Role::Other, from), at(Role::Active, a)]);
                continue;
            };
            let better = !matches!(r.get(0, a), Cell::Num(n) if n <= before + 1);
            if better {
                r.set(0, a, before + 1);
                last[a] = coin;
            }
            let note = if better { "金额 {} 用面值 {}：{} + 1，更少" } else { "金额 {} 用面值 {}：{} + 1，没有更少" };
            r.step(note, cells![a, coin, before], &[at(if better { Role::Best } else { Role::Other }, from), at(Role::Active, a)]);
        }
    }
    let Cell::Num(count) = r.get(0, amount) else {
        r.step("金额 {} 凑不出来", cells![amount], &[at(Role::Active, amount)]);
        return Ok((r, format!("用这些面值凑不出 {amount}")));
    };
    let mut path = vec![at(Role::Path, amount)];
    let mut used = Vec::new();
    let mut a = amount;
    while a > 0 {
        let coin = last[a];
        used.push(coin.to_string());
        a -= coin;
        path.push(at(Role::Path, a));
        r.step("用了面值 {}，剩下 {}", cells![coin, a], &path);
    }
    Ok((r, format!("最少 {count} 枚：{amount} = {}", used.join(" + "))))
}

fn two_texts(inputs: &[&str], title: &'static str) -> Result<(Recorder, Vec<char>, Vec<char>, usize), String> {
    let a = letters(inputs[0], "文本 A", 1..=16)?;
    let b = letters(inputs[1], "文本 B", 1..=16)?;
    let head = |letters: &[char]| std::iter::once("∅".to_string()).chain(letters.iter().map(char::to_string)).collect::<Vec<_>>();
    let columns = b.len() + 1;
    let panel = Panel::grid(title, a.len() + 1, columns).heads(head(&a), head(&b));
    Ok((Recorder::new(vec![panel]), a, b, columns))
}

fn longest_common(inputs: &[&str]) -> Outcome {
    let (mut r, a, b, columns) = two_texts(inputs, "A 的前缀（行）与 B 的前缀（列）的最长公共子序列")?;
    let cell = |i: usize, j: usize| i * columns + j;
    for j in 0..columns {
        r.set(0, cell(0, j), 0);
    }
    for i in 1..=a.len() {
        r.set(0, cell(i, 0), 0);
    }
    r.step("与空文本的公共子序列长度是 0", &[], &[Mark::span(0, Role::Active, 0, columns)]);
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            r.count_compare();
            if a[i - 1] == b[j - 1] {
                let length = r.num(0, cell(i - 1, j - 1)) + 1;
                r.set(0, cell(i, j), length);
                r.step("“{}” 相同：左上角 + 1 = {}", cells![a[i - 1], length], &[at(Role::Best, cell(i - 1, j - 1)), at(Role::Active, cell(i, j))]);
            } else {
                let (up, left) = (r.num(0, cell(i - 1, j)), r.num(0, cell(i, j - 1)));
                r.set(0, cell(i, j), up.max(left));
                let (role_up, role_left) = if up >= left { (Role::Best, Role::Other) } else { (Role::Other, Role::Best) };
                r.step(
                    "“{}” 与 “{}” 不同：取上方和左方较大的 {}",
                    cells![a[i - 1], b[j - 1], up.max(left)],
                    &[at(role_up, cell(i - 1, j)), at(role_left, cell(i, j - 1)), at(Role::Active, cell(i, j))],
                );
            }
        }
    }
    let (mut i, mut j) = (a.len(), b.len());
    let mut path = Vec::new();
    let mut common = Vec::new();
    while i > 0 && j > 0 {
        path.push(at(Role::Path, cell(i, j)));
        if a[i - 1] == b[j - 1] {
            common.push(a[i - 1]);
            r.step("“{}” 属于公共子序列，走向左上", cells![a[i - 1]], &path);
            i -= 1;
            j -= 1;
        } else if r.num(0, cell(i - 1, j)) >= r.num(0, cell(i, j - 1)) {
            r.step("上方不小于左方，向上走", &[], &path);
            i -= 1;
        } else {
            r.step("左方更大，向左走", &[], &path);
            j -= 1;
        }
    }
    let text: String = common.iter().rev().collect();
    Ok((r, if text.is_empty() { "没有公共字符，长度 0".to_string() } else { format!("最长公共子序列是“{text}”，长度 {}", common.len()) }))
}

fn edit_distance(inputs: &[&str]) -> Outcome {
    let (mut r, a, b, columns) = two_texts(inputs, "把 A 的前缀（行）变成 B 的前缀（列）的最少步数")?;
    let cell = |i: usize, j: usize| i * columns + j;
    for j in 0..columns {
        r.set(0, cell(0, j), j);
    }
    for i in 1..=a.len() {
        r.set(0, cell(i, 0), i);
    }
    r.step("空文本：全部插入或全部删除", &[], &[Mark::span(0, Role::Active, 0, columns)]);
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            r.count_compare();
            let (corner, up, left) = (cell(i - 1, j - 1), cell(i - 1, j), cell(i, j - 1));
            if a[i - 1] == b[j - 1] {
                let same = r.num(0, corner);
                r.set(0, cell(i, j), same);
                r.step("“{}” 相同，不用改：{}", cells![a[i - 1], same], &[at(Role::Best, corner), at(Role::Active, cell(i, j))]);
                continue;
            }
            let costs = [corner, up, left].map(|c| r.num(0, c));
            let least = costs.iter().min().copied().unwrap_or(0);
            r.set(0, cell(i, j), least + 1);
            let chosen = costs.iter().position(|c| *c == least).unwrap_or(0);
            let role = |k: usize| if k == chosen { Role::Best } else { Role::Other };
            r.step(
                "替换 {}、删除 {}、插入 {}：最小的 + 1 = {}",
                cells![costs[0], costs[1], costs[2], least + 1],
                &[at(role(0), corner), at(role(1), up), at(role(2), left), at(Role::Active, cell(i, j))],
            );
        }
    }
    let distance = r.num(0, cell(a.len(), b.len()));
    let (mut i, mut j) = (a.len(), b.len());
    let mut path = vec![at(Role::Path, cell(i, j))];
    let mut edits = Vec::new();
    while i > 0 || j > 0 {
        let here = r.num(0, cell(i, j));
        let before = |i: Option<usize>, j: Option<usize>| i.zip(j).map(|(i, j)| r.num(0, cell(i, j)));
        let corner = before(i.checked_sub(1), j.checked_sub(1));
        let up = before(i.checked_sub(1), Some(j));
        let note;
        let mut shown = [Cell::Empty; 2];
        if i > 0 && j > 0 && a[i - 1] == b[j - 1] && corner == Some(here) {
            note = "“{}” 保留";
            shown[0] = Cell::Char(a[i - 1]);
            (i, j) = (i - 1, j - 1);
        } else if corner == Some(here - 1) {
            note = "把 “{}” 换成 “{}”";
            shown = [Cell::Char(a[i - 1]), Cell::Char(b[j - 1])];
            edits.push(format!("{}→{}", a[i - 1], b[j - 1]));
            (i, j) = (i - 1, j - 1);
        } else if up == Some(here - 1) {
            note = "删除 “{}”";
            shown[0] = Cell::Char(a[i - 1]);
            edits.push(format!("删 {}", a[i - 1]));
            i -= 1;
        } else {
            note = "插入 “{}”";
            shown[0] = Cell::Char(b[j - 1]);
            edits.push(format!("插 {}", b[j - 1]));
            j -= 1;
        }
        path.push(at(Role::Path, cell(i, j)));
        r.step(note, &shown, &path);
    }
    edits.reverse();
    Ok((r, if edits.is_empty() { "两个文本相同，编辑距离 0".to_string() } else { format!("编辑距离 {distance}：{}", edits.join("，")) }))
}

fn rows_of(title: &'static str, values: &[i32], names: &[&str]) -> Panel {
    let n = values.len();
    let mut panel = Panel::grid(title, names.len(), n).heads(names.iter().map(|s| s.to_string()), (0..n).map(|i| i.to_string()));
    for (cell, value) in panel.cells.iter_mut().zip(values) {
        *cell = Cell::Num(*value);
    }
    panel
}

fn longest_rising(inputs: &[&str]) -> Outcome {
    let values = numbers(inputs[0], "数组", 1..=24, -999..=999)?;
    let n = values.len();
    let mut r = Recorder::new(vec![rows_of("以每个数结尾的最长上升子序列", &values, &["数组", "长度"])]);
    let mut before: Vec<Option<usize>> = vec![None; n];
    for i in 0..n {
        r.set(0, n + i, 1);
        r.step("只有自己：长度 1", &[], &[at(Role::Active, i), at(Role::Active, n + i)]);
        for j in 0..i {
            r.count_compare();
            let length = r.num(0, n + j) + 1;
            let better = values[j] < values[i] && length > r.num(0, n + i);
            if better {
                r.set(0, n + i, length);
                before[i] = Some(j);
            }
            let note = if better {
                "{} < {}，接在它后面，长度 {}"
            } else if values[j] < values[i] {
                "{} < {}，但长度 {} 没有更长"
            } else {
                "{} 不小于 {}，不能接"
            };
            let role = if better { Role::Best } else { Role::Other };
            r.step(note, cells![values[j], values[i], length], &[at(role, j), at(role, n + j), at(Role::Active, i), at(Role::Active, n + i)]);
        }
    }
    let end = (0..n).rev().max_by_key(|i| r.num(0, n + i)).unwrap_or(0);
    let mut path = Vec::new();
    let mut chosen = Vec::new();
    let mut next = Some(end);
    while let Some(i) = next {
        path.extend([at(Role::Path, i), at(Role::Path, n + i)]);
        chosen.push(values[i].to_string());
        r.step("回溯：{} 在答案里", cells![values[i]], &path);
        next = before[i];
    }
    chosen.reverse();
    Ok((r, format!("最长上升子序列长度 {}：{}", chosen.len(), chosen.join(" < "))))
}

const KADANE: Legend = &[(Role::Active, "正在计算"), (Role::Range, "以当前位置结尾的最好一段"), (Role::Path, "目前的最大子数组")];

fn max_subarray(inputs: &[&str]) -> Outcome {
    let values = numbers(inputs[0], "数组", 1..=24, -999..=999)?;
    let n = values.len();
    let mut r = Recorder::new(vec![rows_of("以每个位置结尾的最大和", &values, &["数组", "最大和"])]);
    let mut from = 0;
    let mut best = (values[0], 0, 1);
    let mut sum = 0;
    for i in 0..n {
        r.count_compare();
        let fresh = i == 0 || sum <= 0;
        let before = sum;
        if fresh {
            from = i;
            sum = values[i];
        } else {
            sum += values[i];
        }
        r.set(0, n + i, sum);
        if sum > best.0 {
            best = (sum, from, i + 1);
        }
        let marks = [Mark::span(0, Role::Range, from, i + 1), Mark::span(0, Role::Path, n + best.1, n + best.2), at(Role::Active, i), at(Role::Active, n + i)];
        if i == 0 {
            r.step("从第一个数 {} 开始", cells![sum], &marks);
        } else if fresh {
            r.step("前面的和 {} 不是正数，从 {} 重新开始", cells![before, values[i]], &marks);
        } else {
            r.step("前面的和 {} 是正数，接上 {}，得到 {}", cells![before, values[i], sum], &marks);
        }
    }
    let (sum, from, to) = best;
    r.step("最大和是 {}", cells![sum], &[Mark::span(0, Role::Path, from, to)]);
    Ok((r, format!("最大和 {sum}，在下标 {from}–{}", to - 1)))
}

fn matrix_chain(inputs: &[&str]) -> Outcome {
    let sizes = numbers(inputs[0], "维度", 2..=11, 1..=100)?;
    let n = sizes.len() - 1;
    let heads = (0..n).map(|i| format!("A{} {}×{}", i + 1, sizes[i], sizes[i + 1]));
    let mut r = Recorder::new(vec![Panel::grid("从第几个矩阵（行）乘到第几个（列）的最少乘法次数", n, n).heads(heads, names("A", 1..n + 1))]);
    let cell = |i: usize, j: usize| i * n + j;
    let mut split = vec![0; n * n];
    for i in 0..n {
        r.set(0, cell(i, i), 0);
        r.step("单个矩阵不用乘", &[], &[at(Role::Active, cell(i, i))]);
    }
    for length in 2..=n {
        for i in 0..=n - length {
            let j = i + length - 1;
            for k in i..j {
                r.count_compare();
                let cost = r.num(0, cell(i, k)) + r.num(0, cell(k + 1, j)) + sizes[i] * sizes[k + 1] * sizes[j + 1];
                let better = !matches!(r.get(0, cell(i, j)), Cell::Num(n) if n <= cost);
                if better {
                    r.set(0, cell(i, j), cost);
                    split[cell(i, j)] = k;
                }
                let role = if better { Role::Best } else { Role::Other };
                let note = if better { "A{}…A{} 在 A{} 后断开：{} 次，更少" } else { "A{}…A{} 在 A{} 后断开：{} 次，没有更少" };
                r.step(note, cells![i + 1, j + 1, k + 1, cost], &[at(role, cell(i, k)), at(role, cell(k + 1, j)), at(Role::Active, cell(i, j))]);
            }
        }
    }
    let best = r.num(0, cell(0, n - 1));
    let mut path = Vec::new();
    let order = parenthesize(&split, n, 0, n - 1, &mut path);
    let path: Vec<Mark> = path.into_iter().map(|c| at(Role::Path, c)).collect();
    r.step("最少 {} 次乘法", cells![best], &path);
    Ok((r, format!("最少 {best} 次乘法：{order}")))
}

fn parenthesize(split: &[usize], n: usize, i: usize, j: usize, path: &mut Vec<usize>) -> String {
    path.push(i * n + j);
    if i == j {
        return format!("A{}", i + 1);
    }
    let k = split[i * n + j];
    format!("({}{})", parenthesize(split, n, i, k, path), parenthesize(split, n, k + 1, j, path))
}

fn floyd(inputs: &[&str]) -> Outcome {
    let n = number(inputs[0], "顶点数", 2..=10)? as usize;
    let edges = numbers(inputs[1], "有向边", 3..=300, -99..=99)?;
    if !edges.len().is_multiple_of(3) {
        return Err("有向边：每条边要三个数：起点 终点 权重".to_string());
    }
    let mut panel = Panel::grid("从行到列的最短距离", n, n).filled(Cell::Infinity).heads(names("", 0..n), names("", 0..n));
    for i in 0..n {
        panel.cells[i * n + i] = Cell::Num(0);
    }
    for edge in edges.chunks_exact(3) {
        let vertex = |v: i32| usize::try_from(v).ok().filter(|v| *v < n).ok_or(format!("有向边：顶点 {v} 不在 0–{} 之间", n - 1));
        let (from, to) = (vertex(edge[0])?, vertex(edge[1])?);
        let cell = &mut panel.cells[from * n + to];
        if from != to && !matches!(cell, Cell::Num(w) if *w <= edge[2]) {
            *cell = Cell::Num(edge[2]);
        }
    }
    let mut r = Recorder::new(vec![panel]);
    let cell = |i: usize, j: usize| i * n + j;
    for k in 0..n {
        let column: Vec<Mark> = (0..n).map(|i| at(Role::Other, cell(i, k))).chain([Mark::span(0, Role::Other, cell(k, 0), cell(k, n))]).collect();
        r.step("允许经过顶点 {}", cells![k], &column);
        for i in 0..n {
            for j in 0..n {
                let (Cell::Num(a), Cell::Num(b)) = (r.get(0, cell(i, k)), r.get(0, cell(k, j))) else { continue };
                if i == k || j == k {
                    continue;
                }
                r.count_compare();
                let through = a.saturating_add(b);
                let better = !matches!(r.get(0, cell(i, j)), Cell::Num(d) if d <= through);
                if better {
                    r.set(0, cell(i, j), through);
                }
                let role = if better { Role::Best } else { Role::Other };
                let note = if better { "{} → {} 经过 {}：{}，更短" } else { "{} → {} 经过 {}：{}，没有更短" };
                r.step(note, cells![i, j, k, through], &[at(role, cell(i, k)), at(role, cell(k, j)), at(Role::Active, cell(i, j))]);
            }
        }
    }
    let negative = (0..n).any(|i| r.num(0, cell(i, i)) < 0);
    let reachable = (0..n * n).filter(|c| r.get(0, *c) != Cell::Infinity).count() - n;
    let compares = r.compares();
    Ok((r, if negative { "图里有负权环，最短距离没有意义".to_string() } else { format!("{reachable} 对顶点可以到达，共比较 {compares} 次") }))
}

#[cfg(test)]
mod tests {
    use crate::method::tests::{end, run};
    use algo_steps::trace::Cell;

    #[test]
    fn known_answers() {
        let result = |id: &str, values: &[&str]| run(id, values).result;
        assert_eq!(result("dp.knapsack", &["2 3 4 5", "3 4 5 6", "8"]), "最大价值 10：重3 值4 × 1，重5 值6 × 1");
        assert_eq!(result("dp.knapsack-unbounded", &["2 3", "3 5", "8"]), "最大价值 13：重2 值3 × 1，重3 值5 × 2");
        assert_eq!(result("dp.knapsack", &["9", "5", "3"]), "什么都放不下，最大价值 0");
        assert_eq!(result("dp.coins", &["1 5 11", "15"]), "最少 3 枚：15 = 5 + 5 + 5");
        assert_eq!(result("dp.coins", &["4 6", "7"]), "用这些面值凑不出 7");
        assert!(result("dp.lcs", &["ABCBDAB", "BDCABA"]).ends_with("长度 4"));
        assert_eq!(result("dp.edit-distance", &["kitten", "sitting"]), "编辑距离 3：k→s，e→i，插 g");
        assert_eq!(result("dp.edit-distance", &["abc", "b"]), "编辑距离 2：删 a，删 c");
        assert_eq!(result("dp.lis", &["10 9 2 5 3 7 101 18"]), "最长上升子序列长度 4：2 < 5 < 7 < 101");
        assert_eq!(result("dp.max-subarray", &["-2 1 -3 4 -1 2 1 -5 4"]), "最大和 6，在下标 3–6");
        assert_eq!(result("dp.max-subarray", &["-3 -1 -2"]), "最大和 -1，在下标 1–1");
        assert_eq!(result("dp.matrix-chain", &["30 35 15 5 10 20 25"]), "最少 15125 次乘法：((A1(A2A3))((A4A5)A6))");
    }

    #[test]
    fn floyd_finds_the_shortest_distances() {
        let trace = run("dp.floyd", &["4", "0 1 3, 0 3 7, 1 0 8, 1 2 2, 2 0 5, 2 3 1, 3 0 2"]);
        let distances = [0, 3, 5, 6, 5, 0, 2, 3, 3, 6, 0, 1, 2, 5, 7, 0].map(Cell::Num);
        assert_eq!(end(&trace, 0), distances);
        assert_eq!(run("dp.floyd", &["2", "0 1 -3 1 0 1"]).result, "图里有负权环，最短距离没有意义");
    }

    #[test]
    fn a_knapsack_never_holds_more_than_it_can() {
        let mut rng = algo_steps::Rng::new(2);
        for _ in 0..60 {
            let n = 1 + rng.below(7);
            let items: Vec<(i32, i32)> = (0..n).map(|_| (1 + rng.below(12) as i32, 1 + rng.below(20) as i32)).collect();
            let capacity = 1 + rng.below(30) as i32;
            let best = (0..1u32 << n)
                .filter_map(|set| {
                    let chosen = items.iter().enumerate().filter(|(i, _)| set >> i & 1 == 1);
                    let (weight, value) = chosen.fold((0, 0), |(w, v), (_, item)| (w + item.0, v + item.1));
                    (weight <= capacity).then_some(value)
                })
                .max()
                .unwrap();
            let list = |pick: fn(&(i32, i32)) -> i32| items.iter().map(|i| pick(i).to_string()).collect::<Vec<_>>().join(" ");
            let result = run("dp.knapsack", &[&list(|i| i.0), &list(|i| i.1), &capacity.to_string()]).result;
            assert!(result.contains(&format!("最大价值 {best}")), "{result} but {best}");
        }
    }
}
