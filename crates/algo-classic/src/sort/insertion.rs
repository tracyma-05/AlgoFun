use super::{Sorter, active, other, zone};
use algo_steps::{Role, cells};
use std::cmp::Ordering;

pub fn by_swapping(s: &mut Sorter) {
    for i in 1..s.n {
        s.settle(0, i);
        let mut j = i;
        while j > 0 && s.greater(j - 1, j) {
            s.swap(j - 1, j);
            j -= 1;
        }
    }
}

pub fn by_shifting(s: &mut Sorter) {
    for i in 1..s.n {
        s.settle(0, i);
        insert(s, i, 1, 0);
    }
}

/// Puts `[at]` into the ordered values before it that are `gap` apart, not going below `from`.
pub fn insert(s: &mut Sorter, at: usize, gap: usize, from: usize) {
    let held = s.at(at);
    s.show("取出 [{}]={}", cells![at, held], &[active(at)]);
    let mut j = at;
    while j >= from + gap && s.compare_held(j - gap, held) == Ordering::Greater {
        let value = s.at(j - gap);
        s.r.set(super::MAIN, j, value);
        s.r.count_writes(1);
        s.show("{} 右移到 [{}]", cells![value, j], &[other(j - gap), active(j)]);
        j -= gap;
    }
    if j != at {
        s.put(j, held);
    }
}

pub fn binary(s: &mut Sorter) {
    for i in 1..s.n {
        s.settle(0, i);
        let held = s.at(i);
        let (mut low, mut high) = (0, i);
        while low < high {
            let middle = (low + high) / 2;
            s.zones = vec![zone(Role::Range, low, high), other(i)];
            if s.compare_held(middle, held) == Ordering::Greater {
                high = middle;
            } else {
                low = middle + 1;
            }
        }
        s.zones.clear();
        for j in (low..i).rev() {
            let value = s.at(j);
            s.r.set(super::MAIN, j + 1, value);
            s.r.count_writes(1);
            s.show("{} 右移到 [{}]", cells![value, j + 1], &[other(j), active(j + 1)]);
        }
        if low != i {
            s.put(low, held);
        }
    }
}

pub fn shell(s: &mut Sorter) {
    let mut gap = s.n / 2;
    while gap > 0 {
        for i in gap..s.n {
            s.zones = vec![zone(Role::Range, i - gap, i + 1)];
            insert(s, i, gap, 0);
        }
        gap /= 2;
    }
}
