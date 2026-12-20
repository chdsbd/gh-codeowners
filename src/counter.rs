//! Counts the files each rule owns.

use std::collections::HashMap;

use crate::codeowners::CodeownersRule;
use crate::pattern::{Matcher, segment_match};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub pattern: String,
    pub lineno: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuleCount {
    pub lineno: usize,
    pub owned: usize,
    // Whether the rule matches any file, even if a later rule owns them all.
    pub matches_any: bool,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Counts {
    pub files: usize,
    // Files no rule matches.
    pub unowned: usize,
    pub rules: Vec<RuleCount>,
}

/// The rules to count for a parsed CODEOWNERS file.
pub fn rule_list(rules: &[CodeownersRule]) -> Vec<Rule> {
    rules
        .iter()
        .map(|r| Rule {
            pattern: r.pattern.clone(),
            lineno: r.lineno,
        })
        .collect()
}

fn literal_prefix(pattern: &str) -> Vec<u8> {
    let trimmed = pattern.strip_prefix('/').unwrap_or(pattern);
    let trimmed = trimmed.strip_suffix('/').unwrap_or(trimmed);
    // Without a leading or middle slash, a pattern matches at any depth.
    if !pattern.starts_with('/') && !trimmed.contains('/') {
        return Vec::new();
    }
    let literal: Vec<&str> = trimmed
        .split('/')
        .take_while(|segment| !segment.contains(['*', '?', '\\']))
        .collect();
    literal.join("/").into_bytes()
}

/// A rule without wildcards.
struct Plain {
    index: usize,
    dir_only: bool,
}

/// Rules by the name they match.
type Names = HashMap<Vec<u8>, Vec<Plain>>;

/// A rule with wildcards, with a glob for each path segment. `**` matches any
/// number of segments, or at least one at the end.
struct Glob {
    index: usize,
    segments: Vec<Vec<u8>>,
    dir_only: bool,
    files_only: bool,
}

impl Glob {
    /// Whether the last segment matches `name`.
    fn matches_name(&self, name: &[u8], is_dir: bool) -> bool {
        let wrong_kind = if is_dir {
            self.files_only
        } else {
            self.dir_only
        };
        !wrong_kind
            && self
                .segments
                .last()
                .is_some_and(|glob| segment_match(glob, name))
    }
}

/// A rule that needs testing against whole paths.
struct Other {
    index: usize,
    matcher: Matcher,
    // Leading path segments without wildcards. Empty for rules that can match
    // anywhere.
    prefix: Vec<u8>,
}

/// The rules for paths inside a directory.
#[derive(Default)]
struct Inside {
    // Rules for one path directly inside it.
    names: Names,
    // Rules whose wildcards start there.
    globs: Vec<Glob>,
}

/// Compiled rules, arranged so that each path is tested against few of them.
/// Most rules are plain paths, which are looked up.
pub struct Rules {
    linenos: Vec<usize>,
    // Rules for paths, by their leading directories without wildcards, with a
    // trailing slash unless it's the root.
    dirs: HashMap<Vec<u8>, Inside>,
    // Rules matching a name at any depth.
    names: Names,
    name_globs: Vec<Glob>,
    // The rest.
    others: Vec<Other>,
}

impl Rules {
    pub fn new(rules: &[Rule]) -> Self {
        let mut dirs: HashMap<_, Inside> = HashMap::new();
        let mut names = Names::new();
        let mut name_globs = Vec::new();
        let mut others = Vec::new();
        for (index, rule) in rules.iter().enumerate() {
            match Matcher::new(&rule.pattern) {
                Matcher::Never => {}
                Matcher::Exact { mut path, dir_only } => {
                    let name = path.split_off(dir_len(&path));
                    let names = &mut dirs.entry(path).or_default().names;
                    let rules = names.entry(name).or_default();
                    rules.push(Plain { index, dir_only });
                }
                Matcher::Name { name, dir_only } => {
                    let rules = names.entry(name).or_default();
                    rules.push(Plain { index, dir_only });
                }
                Matcher::Glob {
                    dir,
                    segments,
                    dir_only,
                    files_only,
                } => {
                    let globs = match dir {
                        Some(dir) => &mut dirs.entry(dir).or_default().globs,
                        None => &mut name_globs,
                    };
                    globs.push(Glob {
                        index,
                        segments,
                        dir_only,
                        files_only,
                    });
                }
                matcher => others.push(Other {
                    index,
                    matcher,
                    prefix: literal_prefix(&rule.pattern),
                }),
            }
        }
        Rules {
            linenos: rules.iter().map(|r| r.lineno).collect(),
            dirs,
            names,
            name_globs,
            others,
        }
    }
}

/// The length of the directory part of `path`, with its trailing slash.
fn dir_len(path: &[u8]) -> usize {
    path.iter().rposition(|&c| c == b'/').map_or(0, |i| i + 1)
}

/// Whether a rule with literal prefix `prefix` could match a file in `dir`:
/// one must contain the other.
fn could_match_in(prefix: &[u8], dir: &[u8]) -> bool {
    let (short, long) = if prefix.len() < dir.len() {
        (prefix, dir)
    } else {
        (dir, prefix)
    };
    short.is_empty()
        || (long.starts_with(short) && (long.len() == short.len() || long[short.len()] == b'/'))
}

/// A path rule whose segments before `segment` match the current directory.
#[derive(Clone, Copy)]
struct Partial<'a> {
    glob: &'a Glob,
    segment: usize,
}

/// A directory containing the current file.
struct Dir<'a> {
    // The length of its path, with a trailing slash. 0 for the root.
    len: usize,
    // The last rule matching it or a directory containing it.
    owner: Option<usize>,
    // The plain rules for paths directly inside it.
    names: Option<&'a Names>,
    // Where its rules start in `Counter::partials` and `Counter::others`.
    // They end where the next directory's start.
    partials: usize,
    others: usize,
}

struct Counter<'a> {
    rules: &'a Rules,
    // Whether each rule matches any path.
    matched: Vec<bool>,
    // The directories containing the current file, from the root.
    dirs: Vec<Dir<'a>>,
    partials: Vec<Partial<'a>>,
    // The other rules that could match inside each directory.
    others: Vec<&'a Other>,
}

impl<'a> Counter<'a> {
    fn new(rules: &'a Rules) -> Self {
        let mut counter = Counter {
            rules,
            matched: vec![false; rules.linenos.len()],
            dirs: Vec::new(),
            partials: Vec::new(),
            others: rules.others.iter().collect(),
        };
        counter.push_dir(b"", None, 0, 0);
        counter
    }

    fn push_dir(&mut self, path: &[u8], owner: Option<usize>, partials: usize, others: usize) {
        let inside = self.rules.dirs.get(path);
        for glob in inside.into_iter().flat_map(|inside| &inside.globs) {
            self.push_partial(partials, glob, 0);
        }
        self.dirs.push(Dir {
            len: path.len(),
            owner,
            names: inside.map(|inside| &inside.names),
            partials,
            others,
        });
    }

    /// Add a partial match to the directory whose partial matches start at
    /// `start`, where each rule's are next to each other.
    fn push_partial(&mut self, start: usize, glob: &'a Glob, segment: usize) {
        for segment in segment..glob.segments.len() {
            let exists = self.partials[start..]
                .iter()
                .rev()
                .take_while(|partial| partial.glob.index == glob.index)
                .any(|partial| partial.segment == segment);
            if exists {
                return;
            }
            self.partials.push(Partial { glob, segment });
            // `**` can match no segments, so the next one can match too.
            if glob.segments[segment] != b"**" {
                return;
            }
        }
    }

    /// The last rule that matches `path`, which is directly inside the
    /// innermost directory, or a directory containing it. Records which rules
    /// match `path`.
    fn owner(&mut self, path: &[u8]) -> Option<usize> {
        let dir = &self.dirs[self.dirs.len() - 1];
        let name = &path[dir.len..];
        let (name, is_dir) = match name.strip_suffix(b"/") {
            Some(name) => (name, true),
            None => (name, false),
        };
        let mut owner = dir.owner;
        for names in [dir.names, Some(&self.rules.names)].into_iter().flatten() {
            if names.is_empty() {
                continue;
            }
            for rule in names.get(name).into_iter().flatten() {
                if is_dir || !rule.dir_only {
                    self.matched[rule.index] = true;
                    owner = owner.max(Some(rule.index));
                }
            }
        }
        // Skip rules that wouldn't change the result.
        let mut test = |index: usize, matches: &dyn Fn() -> bool| {
            if (Some(index) > owner || !self.matched[index]) && matches() {
                self.matched[index] = true;
                owner = owner.max(Some(index));
            }
        };
        for partial in self.partials[dir.partials..].iter().rev() {
            let glob = partial.glob;
            if partial.segment + 1 == glob.segments.len() {
                test(glob.index, &|| glob.matches_name(name, is_dir));
            }
        }
        for glob in self.rules.name_globs.iter().rev() {
            test(glob.index, &|| glob.matches_name(name, is_dir));
        }
        for rule in self.others[dir.others..].iter().rev() {
            test(rule.index, &|| rule.matcher.is_match(path));
        }
        owner
    }

    /// Enter the directory `path`, which is directly inside the innermost one.
    fn enter(&mut self, path: &[u8]) {
        let owner = self.owner(path);
        let parent = &self.dirs[self.dirs.len() - 1];
        let name = &path[parent.len..path.len() - 1];
        let (partials, others) = (parent.partials, parent.others);
        let (partials_end, others_end) = (self.partials.len(), self.others.len());
        for i in partials..partials_end {
            let Partial { glob, segment } = self.partials[i];
            // A rule whose last segment matches a directory owns everything
            // inside, so only the segments before it lead anywhere.
            if segment + 1 == glob.segments.len() {
                continue;
            }
            if glob.segments[segment] == b"**" {
                self.push_partial(partials_end, glob, segment);
            } else if segment_match(&glob.segments[segment], name) {
                self.push_partial(partials_end, glob, segment + 1);
            }
        }
        // A rule that can't match in a directory can't match deeper either.
        for i in others..others_end {
            let rule = self.others[i];
            if could_match_in(&rule.prefix, &path[..path.len() - 1]) {
                self.others.push(rule);
            }
        }
        self.push_dir(path, owner, partials_end, others_end);
    }

    /// Leave the innermost directory.
    fn leave(&mut self) {
        if let Some(dir) = self.dirs.pop() {
            self.partials.truncate(dir.partials);
            self.others.truncate(dir.others);
        }
    }
}

/// Count the files each rule owns. Files should be grouped by directory, as
/// git's index lists them; any order is correct, but out-of-order files redo
/// their directories' work.
pub fn count<P: AsRef<[u8]>>(rules: &Rules, files: &[P]) -> Counts {
    let mut counter = Counter::new(rules);
    let mut owned = vec![0; rules.linenos.len()];
    let mut unowned = 0;
    let mut previous: &[u8] = b"";
    for file in files {
        let file = file.as_ref();
        // The root is never left, as its path is empty.
        let mut len = counter.dirs[counter.dirs.len() - 1].len;
        while !file.starts_with(&previous[..len]) {
            counter.leave();
            len = counter.dirs[counter.dirs.len() - 1].len;
        }
        for (i, _) in file[len..].iter().enumerate().filter(|&(_, &c)| c == b'/') {
            counter.enter(&file[..=len + i]);
        }
        match counter.owner(file) {
            Some(i) => owned[i] += 1,
            None => unowned += 1,
        }
        previous = file;
    }
    Counts {
        files: files.len(),
        unowned,
        rules: rules
            .linenos
            .iter()
            .enumerate()
            .map(|(i, &lineno)| RuleCount {
                lineno,
                owned: owned[i],
                matches_any: counter.matched[i],
            })
            .collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rules(patterns: &[&str]) -> Rules {
        let list: Vec<Rule> = patterns
            .iter()
            .enumerate()
            .map(|(lineno, p)| Rule {
                pattern: p.to_string(),
                lineno,
            })
            .collect();
        Rules::new(&list)
    }

    fn owned(counts: &Counts) -> Vec<(usize, bool)> {
        counts
            .rules
            .iter()
            .map(|r| (r.owned, r.matches_any))
            .collect()
    }

    #[test]
    fn counts_files_towards_the_last_matching_rule() {
        let r = rules(&["*", "/web/", "*.css", "/web/old.css", "/missing/", "/web/"]);
        let files = [
            "README.md",
            "Makefile",
            "web/index.ts",
            "web/old.css",
            "web/new.css",
            "api/style.css",
        ];
        assert_eq!(
            owned(&count(&r, &files)),
            [
                (2, true),
                (0, true),
                (1, true),
                (0, true),
                (0, false),
                (3, true)
            ]
        );
    }

    #[test]
    fn follows_githubs_matching_rules() {
        let r = rules(&[
            "web/",
            "*.TS",
            "/docs/*",
            "/lib",
            "/missing/*.md",
            "/app/\\[id\\]/",
        ]);
        let files = [
            "web",
            "src/web/a.js",
            "x.ts",
            "y.TS",
            "Lib/y.js",
            "lib/x.js",
            "docs/a.md",
            "docs/sub/b.md",
            "app/[id]/page.tsx",
            "app/i/page.tsx",
        ];
        assert_eq!(
            owned(&count(&r, &files)),
            [
                (1, true),
                (1, true),
                (1, true),
                (1, true),
                (0, false),
                (1, true)
            ]
        );
    }
}
