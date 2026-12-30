//! Judges the forms that lose commits, stashes or worktrees. The earlier parts of the command are gone through first, on
//! paper, so that a form is judged by where they leave the branches.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::commits::{Act, full};
use super::forms::{Destroys, Push, Rebase, hides_word};
use super::repository::{FAILED, Failure, Repository, instead, named, quoted};
use super::{IN_VARIABLE, Loss};
use crate::shell::UNKNOWN;

const MISSING: Failure = "the commit or branch it names is not in this repository";
const STRAYED: Failure = "an earlier part of the command may change which branch `HEAD` is on";
const MOVED: Failure = "an earlier part of the command may move the branch";
const EARLIER: Failure = "an earlier part of the command may change which branches there are";
const FAILS: Failure = "an earlier part of the command may fail";
const UNDOES: Failure = "an earlier part of the command turns it into changes";
const FETCHES: Failure = "an earlier part of the command fetches commits";
const PUSHES: Failure = "an earlier part of the command pushes";
const ELSEWHERE: Failure =
    "an earlier part of the command works in a folder that the guard does not follow";
const SEVERAL: Failure = "it may reach any branch";

/// What an earlier part of the command does to the branches.
pub(super) struct Step {
    pub(super) act: Act,
    /// The folders git goes to for it, when the guard knows them.
    pub(super) within: Option<Vec<String>>,
    pub(super) chain: Option<usize>,
}

/// More ways than this in which the steps may go are not tried.
const MOST_WAYS: usize = 64;

/// What a form would destroy after these steps. Those on its own chain have done what they were told to. Any other may
/// have failed, or not have run, and then nothing after it on its chain has.
pub(super) fn losses(
    repository: &Repository,
    steps: &[Step],
    chain: Option<usize>,
    destroys: &Destroys,
    changed: bool,
) -> Result<Vec<Loss>, Failure> {
    let mut ways = vec![vec![true; steps.len()]];
    let mut last = steps.len();
    while last > 0 {
        let of = steps[last - 1].chain;
        let together = |step: &&Step| of.is_some() && step.chain == of;
        let before = steps[..last].iter().rev().take_while(together).count();
        let first = last - before.max(1);
        let unsure = (first..last).filter(|at| {
            let act = &steps[*at].act;
            // What these do counts in any case.
            (of.is_none() || of != chain) && !matches!(act, Act::Fetches(_) | Act::Stashes)
        });
        let whole = ways.clone();
        for stop in unsure {
            for way in &whole {
                let mut way = way.clone();
                way[stop..last].fill(false);
                ways.push(way);
            }
            if ways.len() > MOST_WAYS {
                return Err("too many other parts of the command stand before it");
            }
        }
        last = first;
    }
    for (number, way) in ways.iter().enumerate() {
        let mut losses = History::new(repository, steps, way)?.losses(destroys, changed)?;
        if losses.is_empty() {
            continue;
        }
        for loss in &mut losses {
            loss.unsure = loss.unsure.or((number > 0).then_some(FAILS));
        }
        return Ok(losses);
    }
    Ok(Vec::new())
}

/// Where a branch or `HEAD` stands.
#[derive(Clone, Default)]
struct Tip {
    /// A commit that it surely holds, when the guard knows one.
    commit: Option<String>,
    /// How many commits it stands above that one, when the guard knows.
    above: Option<usize>,
    /// The commits it holds beside that one, from a merge.
    holds: Vec<String>,
    /// The steps that put new commits on it.
    fresh: Vec<usize>,
    /// A step made the commit it stands at.
    made: bool,
}

impl Tip {
    fn at(commit: String) -> Self {
        Self {
            commit: Some(commit),
            above: Some(0),
            ..Self::default()
        }
    }

    fn is_exact(&self) -> bool {
        self.above == Some(0)
    }

    /// Every commit that it is known to hold.
    fn known(&self) -> impl Iterator<Item = &String> {
        self.commit.iter().chain(&self.holds)
    }
}

#[derive(Clone)]
enum Head {
    /// On this branch, by its full name.
    On(String),
    Detached(Tip),
    Unknown,
}

/// A branch of a remote that a push takes something from.
struct Target {
    name: String,
    /// What this clone calls it.
    seen: String,
    /// What is pushed there, unless it is deleted.
    from: Option<Tip>,
}

struct History<'a> {
    repository: &'a Repository<'a>,
    /// Git's own folder for the work tree the form runs in.
    place: String,
    /// Where `HEAD` is in each work tree that was looked at.
    heads: BTreeMap<String, Head>,
    /// The work trees in which a step changed that.
    switched: BTreeSet<String>,
    /// The branches and tags that a step changed, by their full names. One without a place is gone.
    refs: BTreeMap<String, Option<Tip>>,
    /// What a step gave a remote.
    given: Vec<Tip>,
    /// Where the branch stood before a reset that made the commits it left changes again.
    undone: Vec<Tip>,
    /// The branches that were fetched, or all when there are none.
    fetched: Option<Vec<String>>,
    /// Branches of remotes may be gone.
    pruned: bool,
    /// Tags may be gone.
    untagged: bool,
    /// Branches may be gone that the guard cannot name.
    unnamed: bool,
    pushed: bool,
    stashed: bool,
    /// A branch may follow another one than before.
    refollowed: bool,
    /// A worktree is in another folder.
    moved: bool,
    /// A step ran where the guard does not follow it.
    strayed: bool,
}

impl<'a> History<'a> {
    /// Goes through the steps, of which the guard takes only some to do what they are told to.
    fn new(
        repository: &'a Repository<'a>,
        steps: &[Step],
        works: &[bool],
    ) -> Result<Self, Failure> {
        let place = repository.place();
        let mut history = Self {
            repository,
            place: place
                .map_err(|why| instead(why, "it cannot read a git repository in this folder"))?,
            heads: BTreeMap::new(),
            switched: BTreeSet::new(),
            refs: BTreeMap::new(),
            given: Vec::new(),
            undone: Vec::new(),
            fetched: None,
            pruned: false,
            untagged: false,
            unnamed: false,
            pushed: false,
            stashed: false,
            refollowed: false,
            moved: false,
            strayed: false,
        };
        for (number, (step, works)) in steps.iter().zip(works).enumerate() {
            history.follow(number, step, *works)?;
        }
        Ok(history)
    }

    /// What a form would destroy where the steps leave the repository. The files may have `changed` too.
    fn losses(&mut self, destroys: &Destroys, changed: bool) -> Result<Vec<Loss>, Failure> {
        if self.strayed && !matches!(destroys, Destroys::Stashes(_)) {
            return Err(ELSEWHERE);
        }
        match destroys {
            Destroys::Commits { branches, to } => self.left(branches, to.as_deref()),
            Destroys::Amended => self.amended(),
            Destroys::Rebased(rebase) => self.rebased(rebase),
            Destroys::Pushed(push) => self.dropped(push),
            Destroys::Stashes(which) => self.stashes(which.as_deref()),
            Destroys::Worktree { path, forced } => self.worktree(path, *forced, changed),
            Destroys::Changes(_) | Destroys::Untracked { .. } => {
                let place = self.place.clone();
                let head = self.stands(self.repository, &place)?;
                let mut losses = self.lost(&self.undone, &[], Some(&head))?;
                for loss in &mut losses {
                    loss.unsure = Some(UNDOES);
                }
                Ok(losses)
            }
            Destroys::Always(_) => Ok(Vec::new()),
        }
    }

    fn follow(&mut self, number: usize, step: &Step, works: bool) -> Result<(), Failure> {
        self.stashed |= matches!(step.act, Act::Stashes);
        self.pushed |= matches!(step.act, Act::Pushes(_));
        if !works {
            return Ok(());
        }
        let Some(within) = &step.within else {
            self.strayed |= !matches!(step.act, Act::Stashes | Act::Fetches(_));
            return Ok(());
        };
        let there = &Repository {
            within,
            ..*self.repository
        };
        let place = if there.within == self.repository.within {
            self.place.clone()
        } else {
            match there.place() {
                Ok(place) if there.common()? == self.repository.common()? => place,
                // Nothing that happens in another repository changes this one.
                Ok(_) | Err(FAILED) => return Ok(()),
                Err(why) => return Err(why),
            }
        };
        match &step.act {
            Act::Commits { amends, several } => {
                let mut tip = self.stands(there, &place)?;
                if *amends && tip.made {
                    tip.fresh.pop();
                } else if *amends {
                    let last = tip.commit.filter(|_| tip.above == Some(0));
                    let parent = last.map(|last| self.repository.commit(&format!("{last}^")));
                    tip.commit = parent.transpose()?.flatten();
                    tip.above = Some(1);
                    tip.holds.clear();
                } else {
                    tip.above = tip.above.map(|above| above + 1).filter(|_| !several);
                }
                tip.fresh.push(number);
                tip.made = true;
                self.put(&place, tip);
            }
            Act::Advances { branch, holds } => {
                let mut tip = match branch {
                    Some(name) => self.tip(&full(name))?.unwrap_or_default(),
                    None => self.stands(there, &place)?,
                };
                (tip.above, tip.made) = (None, false);
                for name in holds {
                    if let Some(held) = self.resolve(there, &place, name)? {
                        tip.holds.extend(held.known().cloned());
                        tip.fresh.extend(&held.fresh);
                    }
                }
                if let Some(name) = branch {
                    self.refs.insert(full(name), Some(tip));
                } else {
                    self.put(&place, tip);
                }
            }
            Act::Rebases(rebase) => {
                let tip = self.stands(there, &place)?;
                let upstream = self.upstream(there, &place, rebase)?;
                let stays = match &upstream {
                    Some(upstream) => self.stays(rebase, &tip, upstream)?,
                    None => None,
                };
                if stays == Some(true) {
                    return Ok(());
                }
                let onto = match &rebase.onto {
                    Some(onto) => self.resolve(there, &place, onto)?,
                    None => upstream,
                };
                let mut tip = onto.unwrap_or_default();
                (tip.above, tip.made) = (None, false);
                tip.fresh.push(number);
                self.put(&place, tip);
            }
            Act::Resets { to, keeps } => {
                let Some(to) = self.resolve(there, &place, to)? else {
                    return Ok(());
                };
                let left = self.stands(there, &place)?;
                if *keeps && place == self.place {
                    self.undone.push(left);
                }
                self.put(&place, to);
            }
            Act::Points { name, to, switches } => {
                let Some(to) = self.resolve(there, &place, to)? else {
                    return Ok(());
                };
                let hidden = hides_word(name);
                if !hidden {
                    self.refs.insert(name.clone(), Some(to));
                }
                if *switches {
                    let on = if hidden {
                        Head::Unknown
                    } else {
                        Head::On(name.clone())
                    };
                    self.switch(place, on);
                }
            }
            Act::Switches { to, detaches } => {
                if let Some(head) = self.after_switch(there, &place, to, *detaches)? {
                    self.switch(place, head);
                }
            }
            Act::Renames { from, to, copies } => {
                let from = match (from, self.head(there, &place)?) {
                    (Some(from), _) => full(from),
                    (None, Head::On(name)) => name,
                    _ => return Ok(()),
                };
                self.rename(from, full(to), *copies)?;
            }
            Act::Deletes(names) => {
                for name in names {
                    let Some(name) = self.branch(there, &place, name)? else {
                        self.unnamed = true;
                        continue;
                    };
                    self.refs.insert(name, None);
                }
            }
            Act::Fetches(names) => {
                match &mut self.fetched {
                    Some(fetched) if !fetched.is_empty() && !names.is_empty() => {
                        fetched.extend(names.iter().cloned());
                    }
                    fetched => *fetched = Some(names.clone()),
                }
                self.pruned |= self.repository.settings()?.iter().any(|(name, value)| {
                    let prunes = name.starts_with("remote.") && name.ends_with(".prune");
                    let no = ["false", "no", "off", "0"].contains(&value.as_str());
                    (name == "fetch.prune" || prunes) && !no
                });
            }
            Act::Forgets { tags: true } => self.untagged = true,
            Act::Forgets { tags: false } => self.pruned = true,
            Act::Pushes(names) => {
                for name in names {
                    let given = self.resolve(there, &place, name)?;
                    self.given.extend(given);
                }
            }
            Act::Stashes => {}
            Act::Follows => self.refollowed = true,
            Act::Moves => self.moved = true,
            Act::Strays => self.switch(place, Head::Unknown),
        }
        Ok(())
    }

    fn rename(&mut self, from: String, to: String, copies: bool) -> Result<(), Failure> {
        if hides_word(&to) || hides_word(&from) {
            self.unnamed = true;
            return Ok(());
        }
        let tip = self.tip(&from)?.filter(|_| from != to);
        if tip.is_none() {
            return Ok(());
        }
        self.refs.insert(to.clone(), tip);
        if !copies {
            for head in self.heads.values_mut() {
                if matches!(head, Head::On(name) if *name == from) {
                    *head = Head::On(to.clone());
                }
            }
            self.refs.insert(from, None);
        }
        Ok(())
    }

    fn switch(&mut self, place: String, head: Head) {
        self.switched.insert(place.clone());
        self.heads.insert(place, head);
    }

    /// Where a switch leaves `HEAD`, or nothing when it is none.
    fn after_switch(
        &mut self,
        there: &Repository,
        place: &str,
        to: &str,
        detaches: bool,
    ) -> Result<Option<Head>, Failure> {
        let Some(name) = self.branch(there, place, to)? else {
            return Ok(Some(Head::Unknown));
        };
        if !detaches && self.tip(&name)?.is_some() {
            return Ok(Some(Head::On(name)));
        }
        let tip = self.resolve(there, place, to)?;
        if let Some(tip) = tip.filter(|tip| tip.commit.is_some()) {
            return Ok(Some(Head::Detached(tip)));
        }
        let of_remotes = format!("refs/remotes/*/{to}");
        let listing = ["for-each-ref", "--format=%(refname)", &of_remotes];
        let listing = self.repository.git(&listing)?;
        let mut seen = listing.lines();
        Ok(match (seen.next(), seen.next()) {
            (Some(seen), None) if !detaches => {
                let tip = Tip {
                    commit: self.repository.commit(seen)?,
                    above: (!self.is_refetched(seen)).then_some(0),
                    ..Tip::default()
                };
                self.refs.insert(name.clone(), Some(tip));
                Some(Head::On(name))
            }
            // It is a path, or git stops.
            (None, _) if self.fetched.is_none() => None,
            _ => Some(Head::Unknown),
        })
    }

    /// The full name of a branch, or nothing when the guard cannot tell which it is.
    fn branch(
        &mut self,
        there: &Repository,
        place: &str,
        name: &str,
    ) -> Result<Option<String>, Failure> {
        if hides_word(name) {
            return Ok(None);
        }
        if !name.starts_with("@{-") {
            return Ok(Some(full(name)));
        }
        // The one before the last switch, which may be a step.
        if self.switched.contains(place) {
            return Ok(None);
        }
        match there.git(&["rev-parse", "--symbolic-full-name", name]) {
            Ok(name) => Ok(Some(name.trim_end().to_owned())),
            Err(FAILED) => Ok(Some(full(name))),
            Err(why) => Err(why),
        }
    }

    fn head(&mut self, there: &Repository, place: &str) -> Result<Head, Failure> {
        if let Some(head) = self.heads.get(place) {
            return Ok(head.clone());
        }
        let head = match there.git(&["symbolic-ref", "--quiet", "HEAD"]) {
            Ok(name) => Head::On(name.trim_end().to_owned()),
            Err(FAILED) => Head::Detached(Tip::at(there.commit("HEAD")?.ok_or(FAILED)?)),
            Err(why) => return Err(why),
        };
        self.heads.insert(place.to_owned(), head.clone());
        Ok(head)
    }

    /// Where `HEAD` stands, as far as the guard knows.
    fn stands(&mut self, there: &Repository, place: &str) -> Result<Tip, Failure> {
        Ok(match self.head(there, place)? {
            Head::On(name) => self.tip(&name)?.unwrap_or_default(),
            Head::Detached(tip) => tip,
            Head::Unknown => Tip::default(),
        })
    }

    /// Puts `HEAD` and the branch it is on somewhere else.
    fn put(&mut self, place: &str, tip: Tip) {
        match self.heads.get(place) {
            Some(Head::On(name)) => {
                self.refs.insert(name.clone(), Some(tip));
            }
            Some(Head::Detached(_)) => {
                self.heads.insert(place.to_owned(), Head::Detached(tip));
            }
            _ => {}
        }
    }

    /// Where a branch or a tag stands, or nothing when there is none.
    fn tip(&self, name: &str) -> Result<Option<Tip>, Failure> {
        match self.refs.get(name) {
            Some(tip) => Ok(tip.clone()),
            None => Ok(self.repository.commit(name)?.map(Tip::at)),
        }
    }

    /// The commit that a name stands for after the steps, or nothing when git does not know it.
    fn resolve(
        &mut self,
        there: &Repository,
        place: &str,
        name: &str,
    ) -> Result<Option<Tip>, Failure> {
        if hides_word(name) {
            return Ok(Some(Tip::default()));
        }
        let end = name.find(['~', '^', ':']).unwrap_or(name.len());
        let end = name.find("@{").map_or(end, |at| at.min(end));
        let (base, suffix) = name.split_at(end);
        let of_head = ["", "HEAD", "@"].contains(&base);
        let changed = if of_head {
            let tip = self.stands(there, place)?;
            if !suffix.starts_with("@{") {
                return self.relative(tip, suffix);
            }
            self.switched.contains(place) || !self.refs.is_empty()
        } else if base.ends_with("_HEAD") {
            // Git writes these when it moves something.
            self.fetched.is_some() || !self.refs.is_empty() || !self.heads.is_empty()
        } else {
            let known = [full(base), format!("refs/tags/{base}")];
            match known.iter().find_map(|name| self.refs.get(name)) {
                Some(Some(tip)) if !suffix.starts_with("@{") => {
                    return self.relative(tip.clone(), suffix);
                }
                changed => changed.is_some(),
            }
        };
        // It is in the reflog, or it is the branch that this one follows.
        let moved = if suffix.to_ascii_lowercase().starts_with("@{u") {
            self.refollowed
        } else {
            changed
        };
        if moved {
            return Ok(Some(Tip::default()));
        }
        let name = match self.heads.get(place) {
            Some(Head::On(on)) if of_head && self.switched.contains(place) => {
                format!("{}{suffix}", short(on))
            }
            Some(Head::On(_)) | None => name.to_owned(),
            _ if changed => return Ok(Some(Tip::default())),
            _ => name.to_owned(),
        };
        let Some(commit) = there.commit(&name)? else {
            return Ok(self.fetched.is_some().then(Tip::default));
        };
        let moves = self.fetched.is_some() && {
            let seen = ["rev-parse", "--symbolic-full-name", &name];
            let seen = there.git(&seen).unwrap_or_default();
            self.is_refetched(seen.trim_end())
        };
        Ok(Some(Tip {
            above: (!moves).then_some(0),
            ..Tip::at(commit)
        }))
    }

    /// The commit that stands in some relation to another, as `~2` says.
    fn relative(&self, mut tip: Tip, suffix: &str) -> Result<Option<Tip>, Failure> {
        let mut down = 0;
        let mut rest = suffix;
        // As far as each step goes to the first parent.
        while let Some(next) = rest.strip_prefix(['~', '^']) {
            let digits = next.trim_start_matches(|next: char| next.is_ascii_digit());
            let number = &next[..next.len() - digits.len()];
            match (rest.starts_with('~'), number) {
                (_, "") if !next.starts_with('{') => down += 1,
                (true, number) => down += number.parse().unwrap_or(0),
                _ => break,
            }
            rest = digits;
        }
        let (Some(commit), Some(above)) = (&tip.commit, tip.above) else {
            return Ok(Some(if suffix.is_empty() {
                tip
            } else {
                Tip::default()
            }));
        };
        if down >= above && !suffix.is_empty() {
            let name = format!("{commit}~{}{rest}", down - above);
            return Ok(self.repository.commit(&name)?.map(Tip::at));
        }
        if !rest.is_empty() {
            return Ok(Some(Tip::default()));
        }
        // It is one of those that the steps made.
        tip.above = Some(above - down);
        tip.fresh.truncate(tip.fresh.len().saturating_sub(down));
        Ok(Some(tip))
    }

    /// Whether a fetch may have moved a branch of a remote.
    fn is_refetched(&self, seen: &str) -> bool {
        seen.starts_with("refs/remotes/")
            && self.fetched.as_ref().is_some_and(|names| {
                let fetched = |name: &String| seen.ends_with(&format!("/{name}"));
                names.is_empty() || names.iter().any(fetched)
            })
    }

    /// The commits that are lost when branches go away, or move to another commit: `HEAD` and its own when there are
    /// none.
    fn left(&mut self, branches: &[String], to: Option<&str>) -> Result<Vec<Loss>, Failure> {
        let (repository, place) = (self.repository, self.place.clone());
        if branches.is_empty() && to.is_some_and(|to| ["HEAD", "@"].contains(&to)) {
            return Ok(Vec::new());
        }
        let mut hidden = MOVED;
        let to = match to {
            Some(name) => {
                let to = self.resolve(repository, &place, name)?;
                if hides_word(name) {
                    hidden = IN_VARIABLE;
                } else if to.is_none() {
                    hidden = MISSING;
                }
                Some(to.unwrap_or_default())
            }
            None => None,
        };
        let mut tips = Vec::new();
        let mut gone = Vec::new();
        if branches.is_empty() {
            match self.head(repository, &place)? {
                Head::Unknown => return Err(STRAYED),
                Head::Detached(tip) => tips.push(tip),
                Head::On(name) => {
                    tips.extend(self.tip(&name)?);
                    gone.push(name);
                }
            }
        }
        for name in branches {
            match self.branch(repository, &place, name)? {
                Some(name) => {
                    tips.extend(self.tip(&name)?);
                    gone.push(name);
                }
                // It may be any but the one that git is on.
                None => {
                    let format = "--format=%(objectname) %(refname)";
                    let listing = repository.git(&["for-each-ref", format, "refs/heads"])?;
                    let on = self.head(repository, &place)?;
                    for (commit, name) in listing.lines().filter_map(|line| line.split_once(' ')) {
                        if !matches!(&on, Head::On(on) if on == name) {
                            let tip = Some(Tip::at(commit.to_owned()));
                            tips.extend(self.refs.get(name).cloned().unwrap_or(tip));
                            gone.push(name.to_owned());
                        }
                    }
                }
            }
        }
        let unknown = to.as_ref().is_some_and(|to| to.commit.is_none());
        let mut losses = self.lost(&tips, &gone, to.as_ref())?;
        for loss in &mut losses {
            loss.unsure = unknown.then_some(hidden).or(loss.unsure);
        }
        Ok(losses)
    }

    /// The commits of these tips that nothing else holds when these branches are gone from there.
    fn lost(&self, tips: &[Tip], gone: &[String], to: Option<&Tip>) -> Result<Vec<Loss>, Failure> {
        let others = self.refs.iter().filter(|(name, _)| !gone.contains(name));
        let others = others.filter_map(|(_, tip)| tip.as_ref()).chain(to);
        let kept: Vec<&Tip> = others.chain(&self.given).collect();
        let mut losses = Vec::new();
        let fresh = tips.iter().flat_map(|tip| &tip.fresh);
        if fresh
            .clone()
            .any(|step| !kept.iter().any(|tip| tip.fresh.contains(step)))
        {
            losses.push(Loss::sure(
                "lose a commit that an earlier part of the command makes".to_owned(),
            ));
        }
        if tips.iter().any(|tip| tip.commit.is_none()) {
            return Err(MOVED);
        }
        let known: Vec<_> = tips
            .iter()
            .flat_map(Tip::known)
            .map(String::as_str)
            .collect();
        if known.is_empty() {
            return Ok(losses);
        }

        let mut keep: Vec<String> = kept.iter().flat_map(|tip| tip.known()).cloned().collect();
        // What may hold them, when an earlier part does not take it away.
        let mut doubtful = Vec::new();
        let changed = self.refs.keys().filter(|name| !gone.contains(name));
        let excluded = gone.iter().chain(changed);
        let branches: Vec<String> = excluded
            .filter_map(|name| name.strip_prefix("refs/heads/"))
            .map(|name| format!("--exclude={name}"))
            .chain(["--branches".to_owned()])
            .collect();
        if self.unnamed {
            &mut doubtful
        } else {
            &mut keep
        }
        .extend(branches);
        if self.untagged {
            &mut doubtful
        } else {
            &mut keep
        }
        .push("--tags".to_owned());
        if self.pruned {
            // A remote keeps the branch it calls its own.
            keep.push("--glob=refs/remotes/*/HEAD".to_owned());
            doubtful.push("--remotes".to_owned());
        } else {
            keep.push("--remotes".to_owned());
        }

        let mut commits = self.repository.commits(&known, &keep)?;
        // What is fetched may hold them.
        let mut unsure = self.fetched.as_ref().map(|_| FETCHES);
        if !commits.is_empty() && !doubtful.is_empty() {
            keep.extend(doubtful);
            let surely = self.repository.commits(&known, &keep)?;
            if surely.is_empty() {
                unsure = Some(EARLIER);
            } else {
                commits = surely;
            }
        }
        if !commits.is_empty() {
            losses.push(Loss {
                what: format!(
                    "lose {} that no other branch, branch of a remote or tag has: {}",
                    count(&commits),
                    named(&commits)
                ),
                unsure,
            });
        }
        Ok(losses)
    }

    /// The last commit, when a remote has it already.
    fn amended(&mut self) -> Result<Vec<Loss>, Failure> {
        let place = self.place.clone();
        let tip = self.stands(self.repository, &place)?;
        // The commit was made a moment ago.
        if (tip.made && !self.pushed) || !self.has_remotes()? {
            return Ok(Vec::new());
        }
        let commit = tip.commit.as_ref().ok_or(MOVED)?;
        let unsure = if self.pushed {
            Some(PUSHES)
        } else {
            (!tip.is_exact()).then_some(MOVED)
        };
        let on_remotes = self.on_remotes(&["--max-count=1", commit], &[])?;
        // After a merge or a pull it may be at any commit.
        if on_remotes.is_empty() && unsure.is_none() {
            return Ok(Vec::new());
        }
        let named = if on_remotes.is_empty() {
            "the last commit, which a remote may have".to_owned()
        } else {
            format!("a commit that a remote already has: {}", named(&on_remotes))
        };
        Ok(vec![Loss {
            what: format!("replace {named}"),
            unsure,
        }])
    }

    /// The commits that a rebase leaves behind, and those that it replaces and that a remote already has.
    fn rebased(&mut self, rebase: &Rebase) -> Result<Vec<Loss>, Failure> {
        if !self.has_remotes()? && rebase.onto.is_none() {
            return Ok(Vec::new());
        }
        let (repository, place) = (self.repository, self.place.clone());
        let tip = if let Some(name) = &rebase.branch {
            let tip = self.tip(&full(name))?;
            let tip = tip.or(self.resolve(repository, &place, name)?);
            tip.ok_or(MISSING)?
        } else {
            self.stands(repository, &place)?
        };
        let upstream = self.upstream(repository, &place, rebase)?;
        if upstream.is_none() && !rebase.root {
            // With no branch to follow, git stops.
            return if rebase.upstream.is_some() {
                Err(MISSING)
            } else {
                Ok(Vec::new())
            };
        }
        let why = |name: &Option<String>| {
            if name.as_deref().is_some_and(hides_word) {
                IN_VARIABLE
            } else {
                MOVED
            }
        };
        let commit = tip.commit.as_deref().ok_or(why(&rebase.branch))?;
        let mut losses = Vec::new();
        if let (Some(onto), Some(upstream)) = (&rebase.onto, &upstream) {
            upstream.commit.as_ref().ok_or(why(&rebase.upstream))?;
            let to = self.resolve(repository, &place, onto)?.ok_or(MISSING)?;
            let branch = match (&rebase.branch, self.head(repository, &place)?) {
                (Some(name), _) => vec![full(name)],
                (None, Head::On(name)) => vec![name],
                _ => Vec::new(),
            };
            // It takes those after its upstream, so the branch no longer has the ones before.
            losses = self.lost(std::slice::from_ref(upstream), &branch, Some(&to))?;
            for loss in &mut losses {
                loss.unsure = loss
                    .unsure
                    .or(to.commit.is_none().then_some(why(&rebase.onto)));
            }
        }
        let mut from = Vec::new();
        let mut stays = None;
        if let Some(upstream) = &upstream {
            let base = upstream.commit.clone().ok_or(why(&rebase.upstream))?;
            stays = self.stays(rebase, &tip, upstream)?;
            from.push(base);
        }
        if stays == Some(true) {
            return Ok(losses);
        }
        let mut on_remotes = self.on_remotes(&[commit], &from)?;
        let mut unsure = stays.map(|_| FETCHES);
        if on_remotes.is_empty() && self.pushed {
            on_remotes = repository.commits(&[commit], &from)?;
            unsure = Some(PUSHES);
        }
        if !on_remotes.is_empty() {
            let (count, named) = (count(&on_remotes), named(&on_remotes));
            losses.push(Loss {
                what: format!("replace {count} that a remote already has: {named}"),
                unsure,
            });
        }
        Ok(losses)
    }

    /// The commit after which a rebase starts, or nothing when it takes them all or git does not know it.
    fn upstream(
        &mut self,
        there: &Repository,
        place: &str,
        rebase: &Rebase,
    ) -> Result<Option<Tip>, Failure> {
        if rebase.root {
            return Ok(None);
        }
        let name = rebase.upstream.as_deref().unwrap_or("@{upstream}");
        self.resolve(there, place, name)
    }

    /// Whether a rebase leaves the branch alone, because it stands on its upstream in one line. Nothing when it does not,
    /// and false when a fetch may have moved the upstream.
    fn stays(&self, rebase: &Rebase, tip: &Tip, upstream: &Tip) -> Result<Option<bool>, Failure> {
        let (Some(commit), Some(base)) = (&tip.commit, &upstream.commit) else {
            return Ok(None);
        };
        let first = "--max-count=1";
        let behind = self
            .repository
            .commits(&[first, base], std::slice::from_ref(commit))?;
        let merges = self
            .repository
            .commits(&[first, "--merges", commit], std::slice::from_ref(base))?;
        let linear = merges.is_empty() && (tip.is_exact() || tip.made);
        Ok((rebase.stays && behind.is_empty() && linear).then_some(upstream.is_exact()))
    }

    /// The commits that these reach and that a branch of a remote has.
    fn on_remotes(&self, from: &[&str], keep: &[String]) -> Result<Vec<String>, Failure> {
        let mut all = self.repository.commits(from, keep)?;
        let keep = [keep, &["--remotes".to_owned()]].concat();
        let unpushed = self.repository.commits(from, &keep)?;
        let unpushed: BTreeSet<_> = unpushed.iter().collect();
        all.retain(|commit| !unpushed.contains(commit));
        Ok(all)
    }

    fn has_remotes(&self) -> Result<bool, Failure> {
        let listing = ["for-each-ref", "--count=1", "refs/remotes"];
        Ok(!self.repository.git(&listing)?.is_empty())
    }

    /// What a push takes from the remote.
    fn dropped(&mut self, push: &Push) -> Result<Vec<Loss>, Failure> {
        let targets = self.targets(push);
        if push.leased {
            let mut losses = Vec::new();
            for target in targets? {
                losses.extend(self.unleased(&target)?);
            }
            return Ok(losses);
        }
        let known = match &targets {
            Err(why) => format!("The guard cannot tell which commits would go: {why}"),
            Ok(targets) => {
                let mut commits = Vec::new();
                let mut seen = false;
                for target in targets {
                    seen |= self.repository.commit(&target.seen)?.is_some();
                    commits.extend(self.overwritten(target)?);
                }
                match (seen, commits.as_slice()) {
                    (false, _) => "This clone has not seen it there".to_owned(),
                    (_, []) => "As this clone last saw it, no commit would go".to_owned(),
                    (_, commits) => format!(
                        "As this clone last saw it, {} would go that no other branch of a remote has: {}",
                        count(commits),
                        named(commits)
                    ),
                }
            }
        };
        let targets = targets.unwrap_or_default();
        let verb = if !targets.is_empty() && targets.iter().all(|target| target.from.is_none()) {
            "delete"
        } else {
            "overwrite"
        };
        let names: Vec<_> = targets.into_iter().map(|target| target.name).collect();
        let names = if names.is_empty() {
            "what is on the remote".to_owned()
        } else {
            format!("{} on the remote", named(&names))
        };
        Ok(vec![Loss::sure(format!(
            "{verb} {names}, whatever is there by now. {known}"
        ))])
    }

    /// What a push takes from a branch of a remote although the remote looks at where the branch was last seen.
    fn unleased(&self, target: &Target) -> Result<Option<Loss>, Failure> {
        let name = quoted(&target.name);
        if self.is_refetched(&target.seen) {
            return Ok(Some(Loss {
                what: format!("take commits from {name} on the remote that nobody has looked at"),
                unsure: Some(FETCHES),
            }));
        }
        let commits = self.overwritten(target)?;
        let hidden = target.from.as_ref().is_some_and(|tip| tip.commit.is_none());
        Ok((!commits.is_empty()).then(|| Loss {
            what: format!(
                "take {} from {name} on the remote that no other branch of a remote has: {}",
                count(&commits),
                named(&commits)
            ),
            unsure: hidden.then_some(MOVED),
        }))
    }

    /// The commits that a branch of a remote had when this clone last saw it, and that a push takes from it.
    fn overwritten(&self, target: &Target) -> Result<Vec<String>, Failure> {
        let Some(last) = self.repository.commit(&target.seen)? else {
            return Ok(Vec::new());
        };
        let seen = target
            .seen
            .strip_prefix("refs/remotes/")
            .unwrap_or_default();
        let mut keep: Vec<String> = target
            .from
            .iter()
            .filter_map(|tip| tip.commit.clone())
            .collect();
        // What a remote calls `HEAD` is one of its other branches, or this one.
        keep.push(format!("--exclude={seen}"));
        keep.push("--exclude=*/HEAD".to_owned());
        keep.push("--remotes".to_owned());
        self.repository.commits(&[&last], &keep)
    }

    /// The branches that a push goes to.
    fn targets(&mut self, push: &Push) -> Result<Vec<Target>, Failure> {
        if push.words.iter().any(|word| word.contains(UNKNOWN)) {
            return Err(IN_VARIABLE);
        }
        let settings = self.repository.settings()?;
        let setting = |name: &str| {
            let mut settings = settings.iter().rev();
            settings
                .find(|(set, _)| set == name)
                .map(|(_, value)| value.as_str())
        };
        let (repository, place) = (self.repository, self.place.clone());
        let head = self.head(repository, &place)?;
        let on = match &head {
            Head::On(name) => Some(short(name)),
            _ => None,
        };
        let (remote, places) = match push.words.split_first() {
            Some((remote, places)) => (remote.as_str(), places),
            None => {
                let own = |name: &str| setting(&format!("branch.{}.{name}", on?));
                let remote = own("pushremote").or(setting("remote.pushdefault"));
                (remote.or(own("remote")).unwrap_or("origin"), [].as_slice())
            }
        };
        let matching = places.is_empty() && setting("push.default") == Some("matching");
        if push.all || matching || setting(&format!("remote.{remote}.push")).is_some() {
            return Err(SEVERAL);
        }
        // Where this clone keeps the branches of the remote.
        let fetch = format!("remote.{remote}.fetch");
        let odd = settings.iter().any(|(name, value)| {
            let (from, to) = value
                .trim_start_matches('+')
                .split_once(':')
                .unwrap_or_default();
            let branch = from.strip_prefix("refs/heads/");
            *name == fetch
                && branch.is_some_and(|branch| to != format!("refs/remotes/{remote}/{branch}"))
        });
        if odd {
            return Err("a setting keeps the branches of the remote in another place");
        }
        let mut targets = Vec::new();
        if places.is_empty() {
            let Some(on) = on else {
                // Git stops without a branch.
                return if matches!(head, Head::Unknown) {
                    Err(STRAYED)
                } else {
                    Ok(targets)
                };
            };
            let follows = matches!(setting("push.default"), Some("upstream" | "tracking"));
            let followed = setting(&format!("branch.{on}.merge")).filter(|_| follows);
            let name = short(followed.unwrap_or(on));
            targets.push(Target {
                name: name.to_owned(),
                seen: format!("refs/remotes/{remote}/{name}"),
                from: Some(self.stands(repository, &place)?),
            });
        }
        for word in places {
            let word = word.trim_start_matches('+');
            if word == ":" || word.contains('*') {
                return Err(SEVERAL);
            }
            let (from, to) = word.split_once(':').unwrap_or((word, ""));
            let of_head = ["HEAD", "@"].contains(&from);
            let to = match (to, on) {
                ("", _) if !of_head => from,
                ("", Some(on)) => on,
                ("", None) => return Err(STRAYED),
                (to, _) => to,
            };
            let from = if push.deletes || from.is_empty() {
                None
            } else if of_head {
                Some(self.stands(repository, &place)?)
            } else {
                let tip = self.tip(&full(from))?;
                Some(
                    tip.or(self.resolve(repository, &place, from)?)
                        .unwrap_or_default(),
                )
            };
            let name = short(&full(to)).to_owned();
            targets.push(Target {
                seen: format!("refs/remotes/{remote}/{name}"),
                name,
                from,
            });
        }
        Ok(targets)
    }

    /// The stashes that go: one, or all.
    fn stashes(&self, which: Option<&str>) -> Result<Vec<Loss>, Failure> {
        let mut stashes = self.repository.stashes()?;
        let earlier = "an earlier part of the command changes the stashes";
        let unsure = self.stashed.then_some(earlier);
        if stashes.is_empty() {
            // What it stashes is a change now.
            let changes = self.stashed && self.repository.has_changes()?;
            return Ok(if changes {
                vec![Loss {
                    what: "destroy the changes that are not committed".to_owned(),
                    unsure,
                }]
            } else {
                Vec::new()
            });
        }
        let number = which.map(|which| {
            let number = which.trim_start_matches("refs/").strip_prefix("stash@{");
            let number = number.and_then(|number| number.strip_suffix('}'));
            number.unwrap_or(which).parse::<usize>()
        });
        let mut files = BTreeSet::new();
        if let Some(Ok(number)) = number {
            if number >= stashes.len() {
                // Git stops, unless there are more by then.
                stashes.truncate(usize::from(self.stashed));
            } else {
                stashes = vec![stashes.swap_remove(number)];
                files = self.repository.stashed(number)?;
            }
        }
        if stashes.is_empty() {
            return Ok(Vec::new());
        }
        let what = match stashes.len() {
            1 if files.is_empty() => format!("destroy the stash {}", named(&stashes)),
            1 => format!(
                "destroy the stash {} with changes to {}",
                named(&stashes),
                named(&files)
            ),
            many => format!("destroy {many} stashes: {}", named(&stashes)),
        };
        Ok(vec![Loss { what, unsure }])
    }

    /// What goes with the folder of a worktree.
    fn worktree(&mut self, path: &str, forced: bool, changed: bool) -> Result<Vec<Loss>, Failure> {
        let worktrees = self.repository.worktrees()?;
        if hides_word(path) {
            return if worktrees.len() > 1 {
                Err(IN_VARIABLE)
            } else {
                Ok(Vec::new())
            };
        }
        let Some(worktree) = self.repository.worktree(&worktrees, path) else {
            return if self.moved {
                Err("an earlier part of the command moves a worktree")
            } else {
                Ok(Vec::new())
            };
        };
        let there = &Repository {
            folder: Some(&worktree.path),
            within: &[],
            ..*self.repository
        };
        // One whose folder is gone has nothing but its place in the history.
        if !Path::new(&worktree.path).exists() {
            let tip = worktree.detached.clone().map(Tip::at);
            return self.lost(tip.as_slice(), &[], None);
        }
        let place = there.place()?;
        let mut losses = Vec::from_iter(there.held(forced, changed)?);
        if let Head::Detached(tip) = self.head(there, &place)? {
            losses.extend(self.lost(&[tip], &[], None)?);
        }
        if let Some(operation) = Repository::operation(&place) {
            losses.push(Loss::sure(format!(
                "destroy the {operation} that is in progress in that worktree, with any change that git put aside for it"
            )));
        }
        Ok(losses)
    }
}

/// The name of a branch as one writes it.
fn short(name: &str) -> &str {
    name.strip_prefix("refs/heads/").unwrap_or(name)
}

fn count(commits: &[String]) -> String {
    match commits.len() {
        1 => "1 commit".to_owned(),
        many => format!("{many} commits"),
    }
}
