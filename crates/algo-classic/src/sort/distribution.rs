use super::{AUX, MAIN, Sorter, active};
use algo_steps::trace::{Mark, Panel};
use algo_steps::{Role, cells};

const OUTPUT: u8 = 2;

fn count(panel: u8, at: usize) -> Mark {
    Mark::at(panel, Role::Other, at)
}

fn written(panel: u8, at: usize) -> Mark {
    Mark::at(panel, Role::Best, at)
}

fn zeros(title: &'static str, n: usize) -> Panel {
    Panel::bars(title, std::iter::repeat_n(0, n))
}

pub fn counting_panels(values: &[i32]) -> Vec<Panel> {
    let most = values.iter().max().map_or(0, |m| *m as usize);
    vec![zeros("计数（下标是数值）", most + 1), zeros("输出数组", values.len())]
}

pub fn counting(s: &mut Sorter) {
    by_key(s, "统计 {}：计数变为 {}", |value| value as usize);
}

pub fn radix_panels(values: &[i32]) -> Vec<Panel> {
    vec![zeros("数位计数（0–9）", 10), zeros("输出数组", values.len())]
}

pub fn radix(s: &mut Sorter) {
    let most = (0..s.n).map(|i| s.at(i)).max().unwrap_or(0);
    let mut unit = 1;
    while most / unit > 0 {
        by_key(s, "{} 这一位的计数变为 {}", |value| (value / unit % 10) as usize);
        unit *= 10;
    }
}

/// One stable counting pass: counts, sums up, and writes back to front.
fn by_key(s: &mut Sorter, counted: &'static str, key: impl Fn(i32) -> usize) {
    let keys = s.r.cells(AUX).len();
    for k in 0..keys {
        s.r.set(AUX, k, 0);
    }
    for i in 0..s.n {
        s.r.set(OUTPUT, i, 0);
    }
    for i in 0..s.n {
        let (value, k) = (s.at(i), key(s.at(i)));
        let n = s.r.num(AUX, k) + 1;
        s.r.set(AUX, k, n);
        s.show(counted, cells![value, n], &[active(i), count(AUX, k)]);
    }
    for k in 1..keys {
        let sum = s.r.num(AUX, k) + s.r.num(AUX, k - 1);
        s.r.set(AUX, k, sum);
        s.show("前缀和：前 {} 类共有 {} 个", cells![k + 1, sum], &[count(AUX, k)]);
    }
    for i in (0..s.n).rev() {
        let (value, k) = (s.at(i), key(s.at(i)));
        let place = s.r.num(AUX, k) - 1;
        s.r.set(AUX, k, place);
        s.r.set(OUTPUT, place as usize, value);
        s.r.count_writes(1);
        s.show("{} 放到输出的 [{}]", cells![value, place], &[active(i), count(AUX, k), written(OUTPUT, place as usize)]);
    }
    for i in 0..s.n {
        let value = s.r.num(OUTPUT, i);
        s.r.set(MAIN, i, value);
        s.r.count_writes(1);
        s.show("复制回原数组 [{}]={}", cells![i, value], &[active(i), written(OUTPUT, i)]);
    }
}

fn bucket_count(n: usize) -> usize {
    n.isqrt().clamp(3, 10)
}

pub fn bucket_panels(values: &[i32]) -> Vec<Panel> {
    vec![zeros("每桶个数", bucket_count(values.len())), zeros("桶（依次相连）", values.len())]
}

pub fn bucket(s: &mut Sorter) {
    let buckets = bucket_count(s.n);
    let values = || (0..s.n).map(|i| s.at(i));
    let (Some(least), Some(most)) = (values().min(), values().max()) else { return };
    let of = |value: i32| (value - least) as usize * buckets / ((most - least) as usize + 1);
    for i in 0..s.n {
        let b = of(s.at(i));
        let n = s.r.num(AUX, b) + 1;
        s.r.set(AUX, b, n);
        s.show("{} 属于第 {} 桶，桶里有 {} 个", cells![s.at(i), b, n], &[active(i), count(AUX, b)]);
    }
    let sizes: Vec<usize> = (0..buckets).map(|b| s.r.num(AUX, b) as usize).collect();
    let starts: Vec<usize> = sizes.iter().scan(0, |sum, n| Some(std::mem::replace(sum, *sum + n))).collect();
    let mut next = starts.clone();
    for i in 0..s.n {
        let (value, b) = (s.at(i), of(s.at(i)));
        s.r.set(OUTPUT, next[b], value);
        s.r.count_writes(1);
        s.show("{} 放进第 {} 桶", cells![value, b], &[active(i), count(AUX, b), written(OUTPUT, next[b])]);
        next[b] += 1;
    }
    for (b, (start, size)) in starts.iter().zip(&sizes).enumerate() {
        for i in start + 1..start + size {
            let mut j = i;
            while j > *start {
                let (left, right) = (s.r.num(OUTPUT, j - 1), s.r.num(OUTPUT, j));
                s.r.count_compare();
                s.show("第 {} 桶内比较 {} 与 {}", cells![b, left, right], &[count(AUX, b), count(OUTPUT, j - 1), Mark::at(OUTPUT, Role::Active, j)]);
                if left <= right {
                    break;
                }
                s.r.swap(OUTPUT, j - 1, j);
                s.r.count_writes(2);
                s.show("第 {} 桶内交换 {} 与 {}", cells![b, left, right], &[count(AUX, b), count(OUTPUT, j), Mark::at(OUTPUT, Role::Active, j - 1)]);
                j -= 1;
            }
        }
    }
    for i in 0..s.n {
        let value = s.r.num(OUTPUT, i);
        s.r.set(MAIN, i, value);
        s.r.count_writes(1);
        s.settle(i, i + 1);
        s.show("按桶的顺序收回 [{}]={}", cells![i, value], &[written(OUTPUT, i)]);
    }
}
