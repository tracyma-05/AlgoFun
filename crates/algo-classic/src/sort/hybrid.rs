use super::{MAIN, Sorter, exchange, insertion, merge, selection, zone};
use algo_steps::{Role, cells};

const SMALL: usize = 12;

pub fn intro(s: &mut Sorter) {
    let depth = 2 * s.n.checked_ilog2().unwrap_or(0) as usize;
    intro_range(s, 0, s.n, depth);
}

fn intro_range(s: &mut Sorter, from: usize, to: usize, depth: usize) {
    if to - from <= SMALL {
        s.zones = vec![zone(Role::Range, from, to)];
        if to - from > 1 {
            s.show("只剩 {} 个，改用插入排序", cells![to - from], &[]);
        }
        for i in from + 1..to {
            insertion::insert(s, i, 1, from);
        }
        s.settle(from, to);
        return;
    }
    if depth == 0 {
        s.zones = vec![zone(Role::Range, from, to)];
        s.show("划分得太深，[{}..{}] 改用堆排序", cells![from, to - 1], &[]);
        selection::heap_range(s, from, to);
        return;
    }
    let pivot = exchange::partition(s, from, to);
    intro_range(s, from, pivot, depth - 1);
    intro_range(s, pivot + 1, to, depth - 1);
}

/// Python and Java use 64 and 32; smaller here so that there is something to merge.
const MIN_MERGE: usize = 16;

fn min_run(mut n: usize) -> usize {
    let mut odd = 0;
    while n >= MIN_MERGE {
        odd |= n & 1;
        n >>= 1;
    }
    n + odd
}

pub fn tim(s: &mut Sorter) {
    let least = min_run(s.n);
    // Start and length of the runs that wait to be merged.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut from = 0;
    while from < s.n {
        let run = natural_run(s, from);
        let end = (from + run.max(least)).min(s.n);
        s.zones = vec![zone(Role::Low, from, end)];
        if end > from + run {
            s.show("这一段只有 {} 个，用插入排序补到 {} 个", cells![run, end - from], &[]);
        }
        for i in from + run..end {
            insertion::insert(s, i, 1, from);
        }
        runs.push((from, end - from));
        from = end;
        while runs.len() > 1 {
            let n = runs.len();
            let len = |back: usize| runs[n - back].1;
            let unbalanced = n > 2 && len(3) <= len(2) + len(1);
            if !unbalanced && len(2) > len(1) {
                break;
            }
            let at = if unbalanced && len(3) < len(1) { n - 3 } else { n - 2 };
            merge_runs(s, &mut runs, at);
        }
    }
    while runs.len() > 1 {
        let at = runs.len() - 2;
        merge_runs(s, &mut runs, at);
    }
}

fn merge_runs(s: &mut Sorter, runs: &mut Vec<(usize, usize)>, at: usize) {
    let (from, length) = runs[at];
    let (middle, second) = runs.remove(at + 1);
    merge::merge(s, from, middle, middle + second);
    runs[at] = (from, length + second);
}

/// How many values from here on are in order. A falling run is turned around.
fn natural_run(s: &mut Sorter, from: usize) -> usize {
    s.zones.clear();
    let mut end = from + 1;
    if end == s.n {
        return 1;
    }
    let falling = s.greater(from, end);
    end += 1;
    while end < s.n && s.greater(end - 1, end) == falling {
        end += 1;
    }
    if falling {
        s.zones = vec![zone(Role::Low, from, end)];
        s.show("[{}..{}] 是下降的，翻转它", cells![from, end - 1], &[]);
        for i in 0..(end - from) / 2 {
            s.swap(from + i, end - 1 - i);
        }
    }
    end - from
}

pub fn bitonic(s: &mut Sorter) {
    bitonic_range(s, 0, s.n, true);
}

fn bitonic_range(s: &mut Sorter, from: usize, n: usize, rising: bool) {
    if n > 1 {
        let half = n / 2;
        bitonic_range(s, from, half, !rising);
        bitonic_range(s, from + half, n - half, rising);
        bitonic_merge(s, from, n, rising);
    }
}

fn bitonic_merge(s: &mut Sorter, from: usize, n: usize, rising: bool) {
    if n <= 1 {
        return;
    }
    // The largest power of two below n makes it work for every length.
    let half = n.next_power_of_two() / 2;
    for i in from..from + n - half {
        s.zones = vec![zone(Role::Range, from, from + n)];
        if s.greater(i, i + half) == rising && s.at(i) != s.at(i + half) {
            s.r.swap(MAIN, i, i + half);
            s.r.count_writes(2);
            s.show("交换 [{}] 和 [{}]", cells![i, i + half], &[super::other(i + half), super::active(i)]);
        }
    }
    bitonic_merge(s, from, half, rising);
    bitonic_merge(s, from + half, n - half, rising);
}
