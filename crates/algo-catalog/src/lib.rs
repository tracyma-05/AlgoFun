//! All algorithms in their categories, with what is worth knowing about each.

mod backtrack;
mod dynamic;
mod fractal;
mod game;
mod graph;
mod number;
mod search;
mod sort;
mod structure;
mod text;

#[derive(Debug, Clone, Copy)]
pub struct Entry {
    /// The part before the dot tells which kind of page shows it.
    pub id: &'static str,
    pub name: &'static str,
    pub english: &'static str,
    pub summary: &'static str,
    /// Running times and other properties.
    pub facts: &'static [(&'static str, &'static str)],
    pub how: &'static str,
    /// What to look for in the animation.
    pub watch: &'static str,
    pub uses: &'static str,
}

pub struct Group {
    pub name: &'static str,
    pub entries: &'static [Entry],
}

pub struct Category {
    pub id: &'static str,
    pub name: &'static str,
    pub summary: &'static str,
    pub groups: &'static [Group],
}

pub const CATEGORIES: &[Category] = &[
    sort::CATEGORY,
    search::CATEGORY,
    text::CATEGORY,
    dynamic::CATEGORY,
    backtrack::CATEGORY,
    number::CATEGORY,
    structure::CATEGORY,
    graph::CATEGORY,
    fractal::CATEGORY,
    game::CATEGORY,
];

impl Category {
    pub fn entries(&self) -> impl Iterator<Item = &'static Entry> + use<> {
        self.groups.iter().flat_map(|g| g.entries)
    }
}

impl Entry {
    /// Headings with their text, without the empty ones.
    pub fn sections(&self) -> impl Iterator<Item = (&'static str, &'static str)> {
        [("怎么做", self.how), ("看动画时留意", self.watch), ("适用场景", self.uses)].into_iter().filter(|(_, text)| !text.is_empty())
    }
}

pub fn count() -> usize {
    CATEGORIES.iter().map(|c| c.entries().count()).sum()
}

/// The category's place and the entry.
pub fn find(id: &str) -> Option<(usize, &'static Entry)> {
    CATEGORIES.iter().enumerate().find_map(|(i, c)| c.entries().find(|e| e.id == id).map(|e| (i, e)))
}

/// Entries whose name, English name or summary has all words of the query. Matches in a name come first.
pub fn search(query: &str) -> Vec<(usize, &'static Entry)> {
    let query = query.to_lowercase();
    let words: Vec<&str> = query.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let all = CATEGORIES.iter().enumerate().flat_map(|(i, c)| c.entries().map(move |e| (i, e)));
    let mut found: Vec<(bool, usize, &'static Entry)> = all
        .filter_map(|(i, e)| {
            let name = format!("{} {}", e.name, e.english).to_lowercase();
            let in_name = words.iter().all(|w| name.contains(w));
            let summary = e.summary.to_lowercase();
            (in_name || words.iter().all(|w| name.contains(w) || summary.contains(w))).then_some((!in_name, i, e))
        })
        .collect();
    found.sort_by_key(|(rest, _, _)| *rest);
    found.into_iter().map(|(_, i, e)| (i, e)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn the_catalog_and_the_algorithms_match() {
        let listed: Vec<&str> = CATEGORIES.iter().flat_map(Category::entries).map(|e| e.id).collect();
        let known: Vec<&str> = algo_classic::sort::ids()
            .chain(algo_classic::method::all().map(|m| m.id))
            .chain(algo_structure::ids())
            .chain(algo_graph::ALGORITHMS.iter().map(|a| a.id))
            .chain(algo_graph::plane::ALGORITHMS.iter().map(|a| a.id))
            .chain(algo_fractal::FRACTALS.iter().map(|f| f.id))
            .chain(["game.calendar", "game.mines", "game.lights", "game.sudoku", "game.guess", "game.gomoku", "game.xiangqi", "game.go", "game.maze", "game.life"])
            .collect();
        let (a, b): (BTreeSet<&str>, BTreeSet<&str>) = (listed.iter().copied().collect(), known.iter().copied().collect());
        assert_eq!(a.symmetric_difference(&b).collect::<Vec<_>>(), Vec::<&&str>::new());
        assert_eq!((listed.len(), known.len()), (a.len(), b.len()), "an id is used twice");
    }

    #[test]
    fn every_entry_is_described() {
        let mut names = BTreeSet::new();
        for category in CATEGORIES {
            assert!(!category.summary.is_empty() && category.groups.iter().all(|g| !g.entries.is_empty() && !g.name.is_empty()));
            for entry in category.entries() {
                assert!(names.insert(entry.name), "{} appears twice", entry.name);
                assert!(!entry.english.is_empty() && !entry.summary.is_empty() && !entry.facts.is_empty() && !entry.how.is_empty(), "{}", entry.id);
                assert!(entry.summary.chars().count() <= 40, "{} is too long for a list", entry.id);
            }
        }
    }

    #[test]
    fn searching_finds_names_first() {
        let names = |q: &str| search(q).into_iter().map(|(_, e)| e.id).collect::<Vec<_>>();
        assert_eq!(names("dijkstra"), ["graph.dijkstra"]);
        assert_eq!(names("KMP"), ["text.kmp"]);
        assert!(names("快速")[0].starts_with("sort.quick"));
        assert!(names("b 树").contains(&"structure.b-tree"));
        assert!(names("  ").is_empty() && names("zzz").is_empty());
        assert!(find("sort.bubble").is_some_and(|(i, _)| i == 0) && find("nothing").is_none());
    }
}
