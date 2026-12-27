use super::{MAIN, Sorter, active, other, zone};
use algo_steps::trace::Mark;
use algo_steps::{Role, cells};
use std::cmp::Ordering;

fn best(at: usize) -> Mark {
    Mark::at(MAIN, Role::Best, at)
}

pub fn selection(s: &mut Sorter) {
    for i in 0..s.n.saturating_sub(1) {
        let mut least = i;
        for j in i + 1..s.n {
            s.r.count_compare();
            s.show("[{}]={}，目前最小的是 {}", cells![j, s.at(j), s.at(least)], &[best(least), active(j)]);
            if s.at(j) < s.at(least) {
                least = j;
            }
        }
        s.swap(i, least);
        s.settle(i, i + 1);
    }
}

pub fn double(s: &mut Sorter) {
    let (mut from, mut to) = (0, s.n);
    while to > from + 1 {
        let (mut least, mut most) = (from, from);
        for j in from + 1..to {
            s.r.count_compare();
            s.show("[{}]={}，目前最小 {}，最大 {}", cells![j, s.at(j), s.at(least), s.at(most)], &[best(least), best(most), active(j)]);
            if s.at(j) < s.at(least) {
                least = j;
            } else {
                s.r.count_compare();
                if s.at(j) > s.at(most) {
                    most = j;
                }
            }
        }
        s.swap(from, least);
        // The largest value may just have been moved away.
        if most == from {
            most = least;
        }
        s.swap(to - 1, most);
        s.settle(from, from + 1);
        s.settle(to - 1, to);
        from += 1;
        to -= 1;
    }
}

pub fn heap(s: &mut Sorter) {
    heap_range(s, 0, s.n);
}

/// Sorts `from..to` with a heap whose root is at `from`.
pub fn heap_range(s: &mut Sorter, from: usize, to: usize) {
    let n = to - from;
    s.zones = vec![zone(Role::Range, from, to)];
    for i in (0..n / 2).rev() {
        sift_down(s, from, i, n);
    }
    for end in (1..n).rev() {
        s.swap(from, from + end);
        s.settle(from + end, from + end + 1);
        s.zones = vec![zone(Role::Range, from, from + end)];
        sift_down(s, from, 0, end);
    }
    s.settle(from, from + n.min(1));
    s.zones.clear();
}

fn sift_down(s: &mut Sorter, from: usize, mut i: usize, n: usize) {
    while 2 * i + 1 < n {
        let mut child = 2 * i + 1;
        if child + 1 < n && s.greater(from + child + 1, from + child) {
            child += 1;
        }
        if !s.greater(from + child, from + i) {
            return;
        }
        s.swap(from + i, from + child);
        i = child;
    }
}

pub fn pancake(s: &mut Sorter) {
    for end in (2..=s.n).rev() {
        let mut most = 0;
        for j in 1..end {
            s.r.count_compare();
            s.show("[{}]={}，目前最大的是 {}", cells![j, s.at(j), s.at(most)], &[best(most), active(j)]);
            if s.at(j) > s.at(most) {
                most = j;
            }
        }
        if most + 1 != end {
            flip(s, most + 1);
            flip(s, end);
        }
        s.settle(end - 1, end);
    }
}

/// Turns the first `n` values around.
fn flip(s: &mut Sorter, n: usize) {
    for i in 0..n / 2 {
        s.swap(i, n - 1 - i);
    }
}

pub fn cycle(s: &mut Sorter) {
    for start in 0..s.n.saturating_sub(1) {
        let mut held = s.at(start);
        let mut first = true;
        loop {
            let mut place = start;
            for j in start + 1..s.n {
                s.r.count_compare();
                s.show("为 {} 数出更小的数：[{}]={}", cells![held, j, s.at(j)], &[other(start), best(place), active(j)]);
                if s.at(j).cmp(&held) == Ordering::Less {
                    place += 1;
                }
            }
            if first && place == start {
                break;
            }
            while s.at(place) == held && place != start {
                place += 1;
            }
            let displaced = s.at(place);
            s.put(place, held);
            if place == start {
                break;
            }
            held = displaced;
            first = false;
        }
        s.settle(start, start + 1);
    }
}
