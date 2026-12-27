use super::{MAIN, Sorter, active, other, zone};
use algo_steps::trace::Mark;
use algo_steps::{Role, cells};

pub fn bubble(s: &mut Sorter) {
    for end in (1..s.n).rev() {
        for i in 0..end {
            if s.greater(i, i + 1) {
                s.swap(i, i + 1);
            }
        }
        s.settle(end, end + 1);
    }
}

pub fn bubble_early(s: &mut Sorter) {
    for end in (1..s.n).rev() {
        let mut swapped = false;
        for i in 0..end {
            if s.greater(i, i + 1) {
                s.swap(i, i + 1);
                swapped = true;
            }
        }
        s.settle(end, end + 1);
        if !swapped {
            break;
        }
    }
}

pub fn cocktail(s: &mut Sorter) {
    let (mut from, mut to) = (0, s.n);
    while to > from + 1 {
        let mut last = from;
        for i in from..to - 1 {
            if s.greater(i, i + 1) {
                s.swap(i, i + 1);
                last = i + 1;
            }
        }
        s.settle(last.max(from), to);
        to = last;
        let mut first = to;
        for i in (from + 1..to).rev() {
            if s.greater(i - 1, i) {
                s.swap(i - 1, i);
                first = i;
            }
        }
        s.settle(from, first.min(to));
        from = first;
    }
}

pub fn odd_even(s: &mut Sorter) {
    let mut sorted = false;
    while !sorted {
        sorted = true;
        for start in [1, 0] {
            for i in (start..s.n.saturating_sub(1)).step_by(2) {
                if s.greater(i, i + 1) {
                    s.swap(i, i + 1);
                    sorted = false;
                }
            }
        }
    }
}

pub fn comb(s: &mut Sorter) {
    let mut gap = s.n;
    let mut swapped = true;
    while gap > 1 || swapped {
        gap = (gap * 10 / 13).max(1);
        swapped = false;
        for i in 0..s.n.saturating_sub(gap) {
            s.zones = vec![zone(Role::Range, i, i + gap + 1)];
            if s.greater(i, i + gap) {
                s.swap(i, i + gap);
                swapped = true;
            }
        }
    }
}

pub fn gnome(s: &mut Sorter) {
    let mut at = 1;
    while at < s.n {
        if at == 0 || !s.greater(at - 1, at) {
            at += 1;
        } else {
            s.swap(at - 1, at);
            at -= 1;
        }
    }
}

pub fn quick(s: &mut Sorter) {
    one_way(s, 0, s.n, false);
}

pub fn quick_random(s: &mut Sorter) {
    one_way(s, 0, s.n, true);
}

fn frame(s: &mut Sorter, from: usize, to: usize, low: (usize, usize), high: (usize, usize)) {
    s.zones = vec![
        zone(Role::Range, from, to),
        zone(Role::Low, low.0, low.1),
        zone(Role::High, high.0, high.1),
        Mark::at(MAIN, Role::Pivot, from),
    ];
}

/// Whether there is nothing to divide; a single value is in its place.
fn is_small(s: &mut Sorter, from: usize, to: usize) -> bool {
    if to - from == 1 {
        s.settle(from, to);
    }
    to - from <= 1
}

fn random_pivot(s: &mut Sorter, from: usize, to: usize) {
    let pick = from + s.rng.below(to - from);
    s.zones = vec![zone(Role::Range, from, to), Mark::at(MAIN, Role::Pivot, pick)];
    s.show("随机选 [{}]={} 作枢轴，换到最左边", cells![pick, s.at(pick)], &[]);
    s.swap(from, pick);
}

/// Everything up to the returned place is less than the pivot, which stands there.
pub fn partition(s: &mut Sorter, from: usize, to: usize) -> usize {
    let mut low = from;
    for i in from + 1..to {
        frame(s, from, to, (from + 1, low + 1), (low + 1, i));
        if s.greater(from, i) {
            low += 1;
            s.swap(low, i);
        }
    }
    frame(s, from, to, (from + 1, low + 1), (low + 1, to));
    s.swap(from, low);
    s.settle(low, low + 1);
    low
}

fn one_way(s: &mut Sorter, from: usize, to: usize, random: bool) {
    if is_small(s, from, to) {
        return;
    }
    if random {
        random_pivot(s, from, to);
    }
    let pivot = partition(s, from, to);
    one_way(s, from, pivot, random);
    one_way(s, pivot + 1, to, random);
}

pub fn quick_two_way(s: &mut Sorter) {
    two_way(s, 0, s.n);
}

fn two_way(s: &mut Sorter, from: usize, to: usize) {
    if is_small(s, from, to) {
        return;
    }
    random_pivot(s, from, to);
    let (mut i, mut j) = (from + 1, to - 1);
    loop {
        frame(s, from, to, (from + 1, i), (j + 1, to));
        while i <= j && s.greater(from, i) {
            i += 1;
            frame(s, from, to, (from + 1, i), (j + 1, to));
        }
        while i <= j && s.greater(j, from) {
            j -= 1;
            frame(s, from, to, (from + 1, i), (j + 1, to));
        }
        if i >= j {
            break;
        }
        s.swap(i, j);
        i += 1;
        j -= 1;
    }
    s.swap(from, j);
    s.settle(j, j + 1);
    two_way(s, from, j);
    two_way(s, j + 1, to);
}

pub fn quick_three_way(s: &mut Sorter) {
    three_way(s, 0, s.n);
}

fn three_way(s: &mut Sorter, from: usize, to: usize) {
    if is_small(s, from, to) {
        return;
    }
    random_pivot(s, from, to);
    let pivot = s.at(from);
    // from..low is less, low..i is equal, high..to is greater.
    let (mut low, mut i, mut high) = (from, from + 1, to);
    while i < high {
        s.zones = vec![zone(Role::Range, from, to), zone(Role::Low, from, low), zone(Role::Pivot, low, i), zone(Role::High, high, to)];
        match s.compare_held(i, pivot) {
            std::cmp::Ordering::Less => {
                s.swap(low, i);
                low += 1;
                i += 1;
            }
            std::cmp::Ordering::Greater => {
                high -= 1;
                s.swap(i, high);
            }
            std::cmp::Ordering::Equal => i += 1,
        }
    }
    s.settle(low, high);
    s.zones = vec![zone(Role::Range, from, to)];
    s.show("等于 {} 的一段 [{}..{}] 已就位", cells![pivot, low, high - 1], &[active(low), other(high - 1)]);
    three_way(s, from, low);
    three_way(s, high, to);
}
