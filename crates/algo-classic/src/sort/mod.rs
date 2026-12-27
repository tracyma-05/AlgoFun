//! Sorting. The array is panel 0; some algorithms show their working memory below it.

mod distribution;
mod exchange;
mod hybrid;
mod insertion;
mod merge;
mod selection;

use algo_steps::trace::{Cell, Mark, Panel, Recorder, Trace};
use algo_steps::{Legend, Rng, Role, cells};

pub const MAX_COUNT: usize = 300;
pub const MAX_BOUND: usize = 500;

const MAIN: u8 = 0;
const AUX: u8 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Data {
    Random,
    NearlyOrdered,
    Reversed,
    FewValues,
    Identical,
}

impl Data {
    pub const ALL: [(Data, &'static str); 5] =
        [(Data::Random, "随机"), (Data::NearlyOrdered, "近乎有序"), (Data::Reversed, "逆序"), (Data::FewValues, "大量重复"), (Data::Identical, "全部相等")];

    /// Values from 1 to `bound`.
    pub fn generate(self, count: usize, bound: usize, seed: u64) -> Vec<i32> {
        let mut rng = Rng::new(seed);
        let bound = bound.max(1);
        let mut values: Vec<i32> = (0..count)
            .map(|_| match self {
                Data::Identical => bound.div_ceil(2) as i32,
                Data::FewValues => ((rng.below(5) + 1) * bound).div_ceil(5) as i32,
                _ => rng.below(bound) as i32 + 1,
            })
            .collect();
        match self {
            Data::NearlyOrdered => {
                values.sort_unstable();
                for _ in 0..count / 20 + 1 {
                    let (a, b) = (rng.below(count), rng.below(count));
                    if count > 0 {
                        values.swap(a, b);
                    }
                }
            }
            Data::Reversed => values.sort_unstable_by(|a, b| b.cmp(a)),
            _ => {}
        }
        values
    }
}

struct Sort {
    id: &'static str,
    legend: Legend,
    /// Working memory that is shown, made from the values.
    extra: fn(&[i32]) -> Vec<Panel>,
    run: fn(&mut Sorter),
}

const COMPARING: Legend = &[(Role::Active, "正在比较或移动"), (Role::Other, "比较的另一方"), (Role::Done, "已就位")];
const RANGED: Legend = &[(Role::Active, "正在比较或移动"), (Role::Other, "比较的另一方"), (Role::Range, "当前区间"), (Role::Done, "已就位")];
const QUICK: Legend = &[
    (Role::Pivot, "枢轴"),
    (Role::Active, "正在比较或移动"),
    (Role::Other, "比较的另一方"),
    (Role::Low, "小于枢轴"),
    (Role::High, "大于枢轴"),
    (Role::Range, "当前子数组"),
    (Role::Done, "已就位"),
];
const SELECTING: Legend = &[(Role::Active, "正在扫描"), (Role::Best, "目前的最值"), (Role::Other, "交换的另一方"), (Role::Done, "已就位")];
const HEAPING: Legend = &[(Role::Active, "下沉的父节点"), (Role::Other, "比较的子节点"), (Role::Range, "堆"), (Role::Done, "已就位")];
const MERGING: Legend = &[(Role::Active, "正在比较或写回"), (Role::Other, "右半的候选"), (Role::Low, "左半"), (Role::High, "右半"), (Role::Done, "完成")];
const COUNTING: Legend = &[(Role::Active, "正在处理"), (Role::Other, "对应的计数"), (Role::Best, "刚写入"), (Role::Done, "完成")];

const fn none(_: &[i32]) -> Vec<Panel> {
    Vec::new()
}

fn buffer(values: &[i32]) -> Vec<Panel> {
    vec![Panel::bars("辅助数组", values.iter().map(|_| 0))]
}

const SORTS: &[Sort] = &[
    Sort { id: "sort.bubble", legend: COMPARING, extra: none, run: exchange::bubble },
    Sort { id: "sort.bubble-early", legend: COMPARING, extra: none, run: exchange::bubble_early },
    Sort { id: "sort.cocktail", legend: COMPARING, extra: none, run: exchange::cocktail },
    Sort { id: "sort.odd-even", legend: COMPARING, extra: none, run: exchange::odd_even },
    Sort { id: "sort.comb", legend: RANGED, extra: none, run: exchange::comb },
    Sort { id: "sort.gnome", legend: COMPARING, extra: none, run: exchange::gnome },
    Sort { id: "sort.quick", legend: QUICK, extra: none, run: exchange::quick },
    Sort { id: "sort.quick-random", legend: QUICK, extra: none, run: exchange::quick_random },
    Sort { id: "sort.quick-two-way", legend: QUICK, extra: none, run: exchange::quick_two_way },
    Sort { id: "sort.quick-three-way", legend: QUICK, extra: none, run: exchange::quick_three_way },
    Sort { id: "sort.insertion", legend: COMPARING, extra: none, run: insertion::by_swapping },
    Sort { id: "sort.insertion-shift", legend: COMPARING, extra: none, run: insertion::by_shifting },
    Sort { id: "sort.insertion-binary", legend: RANGED, extra: none, run: insertion::binary },
    Sort { id: "sort.shell", legend: RANGED, extra: none, run: insertion::shell },
    Sort { id: "sort.selection", legend: SELECTING, extra: none, run: selection::selection },
    Sort { id: "sort.selection-double", legend: SELECTING, extra: none, run: selection::double },
    Sort { id: "sort.heap", legend: HEAPING, extra: none, run: selection::heap },
    Sort { id: "sort.pancake", legend: SELECTING, extra: none, run: selection::pancake },
    Sort { id: "sort.cycle", legend: SELECTING, extra: none, run: selection::cycle },
    Sort { id: "sort.merge", legend: MERGING, extra: buffer, run: merge::recursive },
    Sort { id: "sort.merge-iterative", legend: MERGING, extra: buffer, run: merge::iterative },
    Sort { id: "sort.counting", legend: COUNTING, extra: distribution::counting_panels, run: distribution::counting },
    Sort { id: "sort.radix", legend: COUNTING, extra: distribution::radix_panels, run: distribution::radix },
    Sort { id: "sort.bucket", legend: COUNTING, extra: distribution::bucket_panels, run: distribution::bucket },
    Sort { id: "sort.intro", legend: QUICK, extra: none, run: hybrid::intro },
    Sort { id: "sort.tim", legend: MERGING, extra: buffer, run: hybrid::tim },
    Sort { id: "sort.bitonic", legend: RANGED, extra: none, run: hybrid::bitonic },
];

pub fn ids() -> impl Iterator<Item = &'static str> {
    SORTS.iter().map(|s| s.id)
}

/// `None` for an unknown algorithm. At most [`MAX_COUNT`] values are sorted.
pub fn run(id: &str, values: &[i32], seed: u64) -> Option<Trace> {
    let sort = SORTS.iter().find(|s| s.id == id)?;
    let values = &values[..values.len().min(MAX_COUNT)];
    let mut panels = vec![Panel::bars("数组", values.iter().copied())];
    panels.extend((sort.extra)(values));
    let mut sorter = Sorter { r: Recorder::new(panels), n: values.len(), done: Vec::new(), zones: Vec::new(), rng: Rng::new(seed) };
    (sort.run)(&mut sorter);
    sorter.zones.clear();
    sorter.settle(0, values.len());
    sorter.show("排序完成", &[], &[]);
    Some(sorter.r.finish(sort.legend, format!("{} 个数已按升序排好", values.len())))
}

struct Sorter {
    r: Recorder,
    n: usize,
    /// In order, without gaps between neighbors.
    done: Vec<(usize, usize)>,
    /// Shown with every step until the algorithm changes them.
    zones: Vec<Mark>,
    rng: Rng,
}

fn active(at: usize) -> Mark {
    Mark::at(MAIN, Role::Active, at)
}

fn other(at: usize) -> Mark {
    Mark::at(MAIN, Role::Other, at)
}

fn zone(role: Role, from: usize, to: usize) -> Mark {
    Mark::span(MAIN, role, from, to.max(from))
}

impl Sorter {
    fn at(&self, i: usize) -> i32 {
        self.r.num(MAIN, i)
    }

    fn show(&mut self, note: &'static str, values: &[Cell], marks: &[Mark]) {
        let mut all: Vec<Mark> = Vec::with_capacity(self.done.len() + self.zones.len() + marks.len());
        all.extend(self.done.iter().map(|(from, to)| zone(Role::Done, *from, *to)));
        all.extend_from_slice(&self.zones);
        all.extend_from_slice(marks);
        self.r.step(note, values, &all);
    }

    /// `from..to` has its final values.
    fn settle(&mut self, from: usize, to: usize) {
        if from >= to {
            return;
        }
        let (mut from, mut to) = (from, to);
        self.done.retain(|(a, b)| {
            let touches = *a <= to && from <= *b;
            if touches {
                (from, to) = (from.min(*a), to.max(*b));
            }
            !touches
        });
        let at = self.done.partition_point(|(a, _)| *a < from);
        self.done.insert(at, (from, to));
    }

    fn greater(&mut self, i: usize, j: usize) -> bool {
        self.r.count_compare();
        self.show("比较 [{}]={} 与 [{}]={}", cells![i, self.at(i), j, self.at(j)], &[other(j), active(i)]);
        self.at(i) > self.at(j)
    }

    /// Compares a cell with a value that is held outside the array.
    fn compare_held(&mut self, i: usize, held: i32) -> std::cmp::Ordering {
        self.r.count_compare();
        self.show("比较 [{}]={} 与手里的 {}", cells![i, self.at(i), held], &[active(i)]);
        self.at(i).cmp(&held)
    }

    fn swap(&mut self, i: usize, j: usize) {
        if i == j {
            return;
        }
        self.r.swap(MAIN, i, j);
        self.r.count_writes(2);
        self.show("交换 [{}] 和 [{}]", cells![i, j], &[other(j), active(i)]);
    }

    fn put(&mut self, i: usize, value: i32) {
        self.r.set(MAIN, i, value);
        self.r.count_writes(1);
        self.show("[{}] 写入 {}", cells![i, value], &[active(i)]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use algo_steps::trace::Playback;
    use std::sync::Arc;

    fn numbers(cells: &[Cell]) -> Vec<i32> {
        cells.iter().map(|c| if let Cell::Num(n) = c { *n } else { panic!("{c:?}") }).collect()
    }

    fn check(id: &str, values: &[i32]) {
        let mut sorted = values.to_vec();
        sorted.sort_unstable();
        let trace = Arc::new(run(id, values, 3).unwrap());
        let mut p = Playback::new(trace.clone());
        p.seek(usize::MAX);
        assert_eq!(numbers(p.cells(0)), sorted, "{id} {values:?}");
        p.seek(0);
        assert_eq!(numbers(p.cells(0)), values, "{id} backwards");
        for step in 0..trace.len() {
            for mark in trace.marks(step) {
                let cells = trace.panels[mark.panel as usize].cells.len();
                assert!(mark.from <= mark.to && mark.to as usize <= cells, "{id} {mark:?} of {cells}: {}", trace.note(step));
                assert!(trace.legend.iter().any(|(role, _)| *role == mark.role), "{id} does not explain {:?}", mark.role);
            }
        }
    }

    #[test]
    fn every_sort_sorts_every_kind_of_data() {
        for id in ids() {
            for (data, _) in Data::ALL {
                for count in (0..=20).chain([33, 64, 65, 120]) {
                    check(id, &data.generate(count, 60, count as u64 + 11));
                }
            }
        }
    }

    #[test]
    fn the_largest_input_is_recorded_completely() {
        for id in ids() {
            for (data, _) in Data::ALL {
                let trace = run(id, &data.generate(MAX_COUNT, MAX_BOUND, 5), 1).unwrap();
                assert!(trace.len() < algo_steps::trace::MAX_STEPS, "{id} {data:?}: {}", trace.len());
            }
        }
    }

    #[test]
    fn early_stops_save_work_on_ordered_data() {
        let ordered: Vec<i32> = (1..=50).collect();
        let compares = |id| {
            let trace = run(id, &ordered, 0).unwrap();
            trace.counts(trace.len() - 1).0
        };
        assert_eq!((compares("sort.bubble"), compares("sort.bubble-early"), compares("sort.insertion")), (1225, 49, 49));
    }

    #[test]
    fn three_ways_pass_over_equal_values_once() {
        let equal = Data::Identical.generate(100, 50, 0);
        let compares = |id| {
            let trace = run(id, &equal, 0).unwrap();
            trace.counts(trace.len() - 1).0
        };
        assert!(compares("sort.quick-three-way") <= 200 && compares("sort.quick") == 4950);
    }
}
