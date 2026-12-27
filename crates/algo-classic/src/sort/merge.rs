use super::{AUX, MAIN, Sorter, active, zone};
use algo_steps::trace::Mark;
use algo_steps::{Role, cells};

pub fn recursive(s: &mut Sorter) {
    divide(s, 0, s.n);
}

fn divide(s: &mut Sorter, from: usize, to: usize) {
    if to - from <= 1 {
        return;
    }
    let middle = (from + to) / 2;
    s.zones = vec![zone(Role::Low, from, middle), zone(Role::High, middle, to)];
    s.show("拆成 [{}..{}] 和 [{}..{}]", cells![from, middle - 1, middle, to - 1], &[]);
    divide(s, from, middle);
    divide(s, middle, to);
    merge(s, from, middle, to);
}

pub fn iterative(s: &mut Sorter) {
    let mut width = 1;
    while width < s.n {
        for from in (0..s.n - width).step_by(2 * width) {
            merge(s, from, from + width, (from + 2 * width).min(s.n));
        }
        width *= 2;
    }
}

/// Merges two ordered neighbors through the second panel.
pub fn merge(s: &mut Sorter, from: usize, middle: usize, to: usize) {
    for i in from..to {
        let value = s.at(i);
        s.r.set(AUX, i, value);
    }
    s.r.count_writes((to - from) as u32);
    let both = |panel| [Mark::span(panel, Role::Low, from, middle), Mark::span(panel, Role::High, middle, to)];
    s.zones = both(MAIN).into_iter().chain(both(AUX)).collect();
    s.show("把 [{}..{}] 复制到辅助数组，准备合并", cells![from, to - 1], &[]);
    let (mut i, mut j) = (from, middle);
    for k in from..to {
        let left = if i < middle && j < to {
            let (a, b) = (s.r.num(AUX, i), s.r.num(AUX, j));
            s.r.count_compare();
            s.show("比较左半的 {} 与右半的 {}", cells![a, b], &[Mark::at(AUX, Role::Active, i), Mark::at(AUX, Role::Other, j)]);
            a <= b
        } else {
            i < middle
        };
        let take = if left { &mut i } else { &mut j };
        let (source, value) = (*take, s.r.num(AUX, *take));
        *take += 1;
        s.r.set(MAIN, k, value);
        s.r.count_writes(1);
        s.show("{} 写回 [{}]", cells![value, k], &[Mark::at(AUX, Role::Active, source), active(k)]);
    }
    for i in from..to {
        s.r.set(AUX, i, 0);
    }
    s.zones.clear();
}
