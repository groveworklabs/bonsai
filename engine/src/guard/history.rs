//! Judges a form by where the earlier parts of the command leave the repository. They are gone through first, on paper.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::commits::{Act, EVERY, full, is_no};
use super::forms::{Destroys, Loses, Push, Rebase, hides_word};
use super::repository::{FAILED, Failure, Repository, first_few, instead, named, quoted};
use super::{IN_VARIABLE, Listed, Loss};
use crate::shell::UNKNOWN;

const MISSING: Failure = "the commit or branch it names is not in this repository";
const STRAYED: Failure = "an earlier part of the command may change which branch `HEAD` is on";
const MOVED: Failure = "an earlier part of the command may move the branch";
const EARLIER: Failure = "an earlier part of the command may change which branches there are";
const FAILS: Failure = "an earlier part of the command may fail";
const UNDOES: Failure = "an earlier part of the command may leave what it holds only in the folder";
pub(super) const FETCHES: Failure = "an earlier part of the command fetches commits";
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

/// Whether it matters to a form which of the steps have failed.
fn depends(steps: &[Step], destroys: &Destroys) -> bool {
    let any = |is: &dyn Fn(&Act) -> bool| steps.iter().any(|step| is(&step.act));
    // Which commits a reset turned into changes, and what holds them still, may hang on any step.
    any(&|act| matches!(act, Act::Resets { keeps: true, .. }))
        || match destroys {
            Destroys::Untracked { .. } => any(&Act::changes_files),
            Destroys::Changes(overwrite) if overwrite.undecided => {
                overwrite.paths.len() > 1 || overwrite.loses != Loses::Nothing
            }
            Destroys::Changes(overwrite) => {
                !matches!(overwrite.from.as_deref(), None | Some("HEAD"))
            }
            _ => true,
        }
}

/// A commit, and what it has in common with its later versions: an amend, a rebase and a cherry-pick keep the author and the
/// author's date. Others may be made in the same second, so the title counts too.
const VERSION: &str = "--format=%m%H %an %ae %at %s";

/// More ways than this in which the steps may go are not tried.
const MOST_WAYS: usize = 64;

/// What a form would destroy after these steps. Those on its own chain have done what they were told to. Any other may
/// have failed, or not have run, and then nothing after it on its chain has.
pub(super) fn losses(
    repository: &Repository,
    steps: &[Step],
    listed: &Listed,
) -> Result<Vec<Loss>, Failure> {
    let (chain, destroys) = (listed.chain, &listed.form.destroys);
    if is_new(repository, steps, destroys) {
        return Ok(Vec::new());
    }
    let depends = depends(steps, destroys);
    let mut ways = vec![vec![true; steps.len()]];
    let mut last = steps.len();
    while last > 0 {
        let of = steps[last - 1].chain;
        let together = |step: &&Step| of.is_some() && step.chain == of;
        let before = steps[..last].iter().rev().take_while(together).count();
        let first = last - before.max(1);
        let unsure = (first..last).filter(|at| {
            // What these do counts in any case.
            let counts = matches!(steps[*at].act, Act::Fetches(_) | Act::Stashes { .. });
            // It fails with what it brings.
            let same = *at > first && matches!(steps[at - 1].act, Act::Brings(_));
            depends && !counts && !same && (of.is_none() || of != chain)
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
        repository.in_time()?;
        let mut losses = History::new(repository, steps, way)?.losses(listed)?;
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

/// Whether the command makes the repository itself, and only puts commits on its one branch before the form. When that
/// fails there is no repository, so it does not matter what joins the parts.
fn is_new(repository: &Repository, steps: &[Step], destroys: &Destroys) -> bool {
    let whole = match destroys {
        // An older commit would leave some behind.
        Destroys::Commits { to, .. } => to
            .as_deref()
            .is_none_or(|to| !hides_word(to) && !to.contains(['~', '^', ':', '{'])),
        Destroys::Amended => true,
        _ => false,
    };
    let mut steps = steps.iter().rev();
    let here = |step: &Step| step.within.as_deref() == Some(repository.within);
    whole
        && steps
            .find(|step| !matches!(step.act, Act::Commits { .. }))
            .is_some_and(|step| here(step) && matches!(step.act, Act::Starts))
        && repository.is_missing()
}

/// Where a branch or `HEAD` stands.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Tip {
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
    /// It is where this clone has it now, and only a fetch may move it from there.
    fetched: bool,
    /// The commits it may still hold, because a step that was to replace them may have left it alone.
    maybe: Vec<String>,
}

impl Tip {
    fn at(commit: String) -> Self {
        Self::seen(commit, false)
    }

    fn seen(commit: String, fetched: bool) -> Self {
        Self {
            commit: Some(commit),
            above: (!fetched).then_some(0),
            fetched,
            ..Self::default()
        }
    }

    fn is_exact(&self) -> bool {
        self.above == Some(0)
    }

    /// The commit it stands at, when the guard knows which.
    pub(super) fn exact(&self) -> Option<&str> {
        self.commit.as_deref().filter(|_| self.is_exact())
    }

    /// The same, or the one it stands at before the command fetches.
    fn last_seen(&self) -> Option<&str> {
        let known = self.is_exact() || self.fetched;
        self.commit.as_deref().filter(|_| known)
    }

    /// Whether it may have a commit that the base does not. Without one, a rebase only takes it forward.
    fn has_own(&self, there: &Repository, base: &Tip) -> Result<bool, Failure> {
        let (Some(commit), Some(_)) = (self.last_seen(), &base.commit) else {
            return Ok(true);
        };
        let base: Vec<_> = base.known().cloned().collect();
        let own = there.commits(&["--max-count=1", commit], &base)?;
        Ok(!own.is_empty())
    }

    /// Every commit that it is known to hold.
    fn known(&self) -> impl Iterator<Item = &String> {
        self.commit.iter().chain(&self.holds)
    }

    /// The same, when it holds what these do too.
    fn and(mut self, others: &[Tip]) -> Self {
        let known = others.iter().flat_map(Tip::known).cloned();
        self.holds.extend(known);
        self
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
    remote: String,
    /// What this clone calls it.
    seen: String,
    /// What is pushed there, unless it is deleted.
    from: Option<Tip>,
}

pub(super) struct History<'a> {
    repository: &'a Repository<'a>,
    /// Git's own folder for the work tree the form runs in.
    place: String,
    /// Where `HEAD` is in each work tree that was looked at.
    heads: BTreeMap<String, Head>,
    /// The work trees in which a step changed that.
    switched: BTreeSet<String>,
    /// The commits whose files the steps put in the folder of the form, or mixed there, when one did.
    laid: Option<Vec<Tip>>,
    /// The branches and tags that a step changed, by their full names. One without a place is gone.
    refs: BTreeMap<String, Option<Tip>>,
    /// Where a step put a branch that a later one moved, which no reflog has yet.
    stood: Vec<(String, Tip)>,
    /// Where a branch stood before a step that made its commits anew, as a rebase does, except those of the second.
    anew: BTreeMap<usize, [Tip; 2]>,
    /// What a step gave a remote.
    given: Vec<Tip>,
    /// Where the branch stood before a reset that made the commits it left changes again.
    undone: Vec<(String, Tip)>,
    /// Where it stood before an amend, which may leave out a file that a step took out of the index.
    amended: Vec<(String, Tip)>,
    /// The branches that were fetched, or all when there are none.
    fetched: Option<Vec<String>>,
    /// Branches of remotes may be gone.
    pruned: bool,
    /// Tags may be gone.
    untagged: bool,
    /// Branches may be gone that the guard cannot name.
    unnamed: bool,
    pushed: bool,
    /// There may be a new stash above the others, or one of them may be gone.
    stashed: bool,
    /// What the steps leave of the stashes, by the numbers they had before. One that a step makes has none.
    stashes: Vec<Option<usize>>,
    /// Those that were there before are on that list.
    listed: bool,
    /// A step stashes ignored files, or in another folder, so what it takes is no change that the guard lists.
    unseen: bool,
    /// The places on that list of those whose changes are in the folder again.
    applied: BTreeSet<usize>,
    /// The work trees that a step put the changes of a stash in.
    unstashed: BTreeSet<String>,
    /// What a step made a branch from, which it follows when that is a branch of a remote.
    starts: BTreeMap<String, String>,
    /// A branch may follow another one than before.
    refollowed: bool,
    /// A worktree is in another folder.
    moved: bool,
    /// A step moves a branch that the guard cannot name.
    astray: bool,
    /// A step ran where the guard does not follow it.
    strayed: bool,
}

impl<'a> History<'a> {
    /// Goes through the steps, of which the guard takes only some to do what they are told to.
    pub(super) fn new(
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
            laid: None,
            refs: BTreeMap::new(),
            stood: Vec::new(),
            anew: BTreeMap::new(),
            given: Vec::new(),
            undone: Vec::new(),
            amended: Vec::new(),
            fetched: None,
            pruned: false,
            untagged: false,
            unnamed: false,
            pushed: false,
            stashed: false,
            stashes: Vec::new(),
            listed: false,
            unseen: false,
            applied: BTreeSet::new(),
            unstashed: BTreeSet::new(),
            starts: BTreeMap::new(),
            refollowed: false,
            moved: false,
            astray: false,
            strayed: false,
        };
        for (number, (step, works)) in steps.iter().zip(works).enumerate() {
            if !works || !step.act.changes_files() {
                history.follow(number, step, *works)?;
                continue;
            }
            let place = history.place.clone();
            let before = history.stands(repository, &place)?;
            history.follow(number, step, true)?;
            let after = history.stands(repository, &place)?;
            if step.within.is_none() {
                history.laid = Some(vec![Tip::default()]);
            } else if step.act.lays_files() && after != before {
                history.laid = Some(vec![after]);
            }
        }
        Ok(history)
    }

    /// What a form would destroy where the steps leave the repository.
    fn losses(&mut self, listed: &Listed) -> Result<Vec<Loss>, Failure> {
        let destroys = &listed.form.destroys;
        let of_files = matches!(destroys, Destroys::Changes(_) | Destroys::Untracked { .. });
        if self.strayed && !of_files && !matches!(destroys, Destroys::Stashes(_)) {
            return Err(ELSEWHERE);
        }
        match destroys {
            Destroys::Commits { branches, to } => self.left(branches, to.as_deref()),
            Destroys::Amended => self.amended(),
            Destroys::Rebased(rebase) => self.rebased(rebase),
            Destroys::Pushed(push) => self.dropped(push),
            Destroys::Stashes(which) => {
                self.dropped_stashes(which.as_deref(), listed.before.untracks)
            }
            Destroys::Worktree { path, forced } => {
                let changed = listed.before.changed || listed.steps > 0;
                self.worktree(path, *forced, changed)
            }
            Destroys::Changes(_) | Destroys::Untracked { .. } => {
                let mut losses = self.repository.at_risk(listed, self)?;
                let cleans = matches!(destroys, Destroys::Untracked { .. });
                losses.extend(self.unmade(cleans && listed.before.untracks)?);
                Ok(losses)
            }
            Destroys::Always(_) => Ok(Vec::new()),
        }
    }

    /// The commits that nothing holds any more, and whose content may only be in the folder.
    fn unmade(&mut self, untracks: bool) -> Result<Vec<Loss>, Failure> {
        let mut tips = self.undone.clone();
        if untracks {
            tips.extend(self.amended.iter().cloned());
        }
        if tips.is_empty() {
            return Ok(Vec::new());
        }
        let place = self.place.clone();
        let head = self.stands(self.repository, &place)?;
        let mut losses = self.lost(&tips, &[], Some(&head))?;
        for loss in &mut losses {
            loss.unsure = Some(UNDOES);
        }
        Ok(losses)
    }

    /// The commits whose files the earlier parts put in the folder or mixed there, when one did, as far as this clone has
    /// them now. Without a list the guard does not know them.
    pub(super) fn laid(&self) -> Option<Option<Vec<&str>>> {
        Some(self.laid.as_ref()?.iter().map(Tip::last_seen).collect())
    }

    /// Whether they are the files of one commit, as they will be.
    pub(super) fn lays_one(&self) -> bool {
        matches!(self.laid.as_deref(), Some([tip]) if tip.is_exact())
    }

    /// Mixes the files of these commits into those in the folder.
    fn mix(&mut self, tips: Vec<Tip>) -> Result<(), Failure> {
        let mut laid = match self.laid.take() {
            Some(laid) => laid,
            None => Vec::from_iter(self.repository.commit("HEAD")?.map(Tip::at)),
        };
        laid.extend(tips);
        self.laid = Some(laid);
        Ok(())
    }

    /// The commit that the index holds without its files in the folder, when a reset left it so.
    pub(super) fn indexed(&mut self) -> Result<Option<Tip>, Failure> {
        if self.undone.is_empty() {
            return Ok(None);
        }
        let place = self.place.clone();
        self.stands(self.repository, &place).map(Some)
    }

    /// The commit that a name stands for where the form runs, or nothing when git does not know it.
    pub(super) fn names(&mut self, name: &str) -> Result<Option<Tip>, Failure> {
        if self.strayed {
            return Ok(Some(Tip::default()));
        }
        let place = self.place.clone();
        self.resolve(self.repository, &place, name)
    }

    /// Why it may not know that commit.
    pub(super) fn doubt(&self) -> Failure {
        if self.strayed {
            ELSEWHERE
        } else if self.fetched.is_some() {
            FETCHES
        } else {
            MOVED
        }
    }

    /// Whether a step made a branch or a tag of this name.
    pub(super) fn made(&self, name: &str) -> bool {
        let tip = |name: String| self.refs.get(&name).is_some_and(Option::is_some);
        tip(full(name)) || tip(format!("refs/tags/{name}"))
    }

    fn follow(&mut self, number: usize, step: &Step, works: bool) -> Result<(), Failure> {
        self.pushed |= matches!(step.act, Act::Pushes(_));
        let reorders = match &step.act {
            Act::Stashes { .. } => true,
            Act::Unstashes { which, .. } => {
                step.within.is_none()
                    || which
                        .as_deref()
                        .is_some_and(|which| stash_number(which).is_none())
            }
            _ => false,
        };
        if reorders {
            self.stashed = true;
            self.applied.clear();
        }
        if matches!(step.act, Act::Stashes { .. }) {
            self.stashes.insert(0, None);
        }
        if !works {
            return Ok(());
        }
        let Some(within) = &step.within else {
            self.strayed |= !matches!(step.act, Act::Fetches(_));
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
                let old = tip.clone();
                if *amends {
                    self.amended.push((String::new(), tip.clone()));
                    // The commit it replaces may be one that the last step made, so the branch no longer has them all.
                    tip.fresh.pop();
                }
                if *amends && !tip.made {
                    let last = tip.commit.filter(|_| tip.above == Some(0));
                    let parent = last.map(|last| self.repository.commit(&format!("{last}^")));
                    tip.commit = parent.transpose()?.flatten();
                    tip.above = Some(1);
                    tip.holds.clear();
                } else if !amends {
                    tip.above = tip.above.map(|above| above + 1).filter(|_| !several);
                }
                if *amends {
                    self.renew(number, &old, &tip);
                }
                tip.fresh.push(number);
                (tip.made, tip.fetched) = (true, false);
                self.put(&place, tip);
            }
            Act::Advances { branch, holds } => {
                let mut tip = match branch {
                    Some(name) => self.tip(&full(name))?.unwrap_or_default(),
                    None => self.stands(there, &place)?,
                };
                (tip.above, tip.made, tip.fetched) = (None, false, false);
                for name in holds {
                    if let Some(held) = self.resolve(there, &place, name)? {
                        tip.holds.extend(held.known().cloned());
                        tip.maybe.extend(held.maybe);
                        // In the order in which they were made, and each once, because an amend takes the last.
                        for step in held.fresh {
                            if !tip.fresh.contains(&step) {
                                tip.fresh.push(step);
                            }
                        }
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
                let upstream = self.upstream(there, &place, rebase, &tip)?;
                let (forks, _) = self.forks(there, &place, rebase, &tip)?;
                let stays = match &upstream {
                    Some(upstream) if forks.is_empty() => self.stays(rebase, &tip, upstream)?,
                    _ => None,
                };
                if stays == Some(true) {
                    return Ok(());
                }
                let after = upstream.clone().unwrap_or_default().and(&forks);
                let onto = match &rebase.onto {
                    Some(onto) => self.resolve(there, &place, onto)?,
                    None => upstream,
                };
                let own = tip.has_own(there, &after)?;
                if own {
                    self.renew(number, &tip, &after);
                    self.take_along(there, &place, rebase.updates, [&tip, &after])?;
                }
                let mut tip = onto.unwrap_or_default();
                if place == self.place {
                    self.mix(vec![tip.clone()])?;
                }
                if own {
                    (tip.above, tip.made, tip.fetched) = (None, false, false);
                    tip.maybe.clear();
                    tip.fresh.push(number);
                }
                self.put(&place, tip);
            }
            Act::Pulls {
                rebases,
                updates,
                onto,
            } => {
                let mut tip = self.stands(there, &place)?;
                let rebases = match rebases {
                    Some(rebases) => *rebases,
                    None => self.pulls_rebase(there, &place)?,
                };
                if rebases {
                    let onto = self.resolve(there, &place, onto)?.unwrap_or_default();
                    if !tip.has_own(there, &onto)? {
                        self.put(&place, onto);
                        return Ok(());
                    }
                    self.renew(number, &tip, &onto);
                    self.take_along(there, &place, *updates, [&tip, &onto])?;
                    let old = tip;
                    tip = onto;
                    tip.maybe.extend(old.known().chain(&old.maybe).cloned());
                    // It may still hold others that the guard does not know.
                    if old.commit.is_none() && old.maybe.is_empty() {
                        tip.commit = None;
                    }
                    tip.fresh.push(number);
                }
                (tip.above, tip.made, tip.fetched) = (None, false, false);
                self.put(&place, tip);
            }
            Act::Resumes => {
                for (name, onto) in Repository::rebasing(&place) {
                    let old = self.tip(&name)?.unwrap_or_default();
                    let tip = Tip {
                        commit: Some(onto),
                        fresh: vec![number],
                        maybe: old.known().chain(&old.maybe).cloned().collect(),
                        ..Tip::default()
                    };
                    self.refs.insert(name, Some(tip));
                }
                self.switch(place, Head::Unknown);
            }
            Act::Brings(names) => {
                let mut tips = Vec::new();
                for name in names {
                    tips.push(self.resolve(there, &place, name)?.unwrap_or_default());
                }
                if tips.is_empty() {
                    tips.push(Tip::default());
                }
                if place == self.place {
                    self.mix(tips)?;
                }
            }
            Act::Resets { to, keeps } => {
                let Some(to) = self.resolve(there, &place, to)? else {
                    return Ok(());
                };
                let left = self.stands(there, &place)?;
                if *keeps && place == self.place {
                    self.undone.push((String::new(), left));
                }
                self.put(&place, to);
            }
            Act::Points { name, to, switches } => {
                let Some(tip) = self.resolve(there, &place, to)? else {
                    return Ok(());
                };
                let hidden = hides_word(name);
                if !hidden {
                    self.point(name.clone(), tip);
                    self.starts.insert(name.clone(), to.clone());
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
                    (name == "fetch.prune" || prunes) && !is_no(value)
                });
            }
            Act::Forgets { tags: true } => self.untagged = true,
            Act::Forgets { tags: false } => self.pruned = true,
            Act::Pushes(names) => {
                for name in names {
                    if name == EVERY {
                        let branches = self.branches()?;
                        self.given.extend(branches.into_values());
                    } else if name != "HEAD" || !self.pushes_others()? {
                        let given = self.resolve(there, &place, name)?;
                        self.given.extend(given);
                    }
                }
            }
            Act::Unpushes(names) => {
                for name in names {
                    if hides_word(name) {
                        self.pruned = true;
                    } else {
                        self.refs.insert(name.clone(), None);
                    }
                }
            }
            Act::Unstashes { which, drops } => {
                self.unstash(which.as_deref(), *drops)?;
                self.unstashed.insert(place);
            }
            Act::Starts => {}
            Act::Stashes { ignored } => self.unseen |= *ignored || place != self.place,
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
        let start = self.starts.get(&from).cloned();
        let start = start.unwrap_or_else(|| format!("{}@{{upstream}}", short(&from)));
        self.starts.insert(to.clone(), start);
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

    /// Takes a stash off the list, or notes that its changes are in the folder too.
    fn unstash(&mut self, which: Option<&str>, drops: bool) -> Result<(), Failure> {
        let stashes = self.stashes()?;
        let Some(which) = which else {
            stashes.clear();
            return Ok(());
        };
        let Some(number) = stash_number(which) else {
            // It has been noted that the guard cannot tell which.
            return Ok(());
        };
        if !drops {
            self.applied.insert(number);
            return Ok(());
        }
        if number < stashes.len() {
            stashes.remove(number);
        }
        let applied = self.applied.iter().filter(|at| **at != number);
        self.applied = applied.map(|at| at - usize::from(*at > number)).collect();
        Ok(())
    }

    fn stashes(&mut self) -> Result<&mut Vec<Option<usize>>, Failure> {
        if !self.listed {
            let all = self.repository.stashes()?.len();
            self.stashes.extend((0..all).map(Some));
            self.listed = true;
        }
        Ok(&mut self.stashes)
    }

    /// Whether a setting makes a push with no branch named push others than the one `HEAD` is on.
    fn pushes_others(&self) -> Result<bool, Failure> {
        let settings = self.repository.settings()?;
        Ok(settings.iter().any(|(name, value)| {
            let pushes = name.starts_with("remote.") && name.ends_with(".push");
            pushes || (name == "push.default" && value == "matching")
        }))
    }

    /// Whether a setting makes a pull rebase the branch that `HEAD` is on.
    fn pulls_rebase(&mut self, there: &Repository, place: &str) -> Result<bool, Failure> {
        let own = match self.head(there, place)? {
            Head::On(name) => format!("branch.{}.rebase", short(&name)),
            _ => String::new(),
        };
        let own = there.is_set(&own)?;
        Ok(own.or(there.is_set("pull.rebase")?) == Some(true))
    }

    /// Moves the other branches on the commits that a rebase replaces, those of the first tip and not of the second, when
    /// it takes them along. Git leaves some where they are, as one that is checked out in another worktree, so nothing is
    /// sure about them after it.
    fn take_along(
        &mut self,
        there: &Repository,
        place: &str,
        updates: Option<bool>,
        [old, after]: [&Tip; 2],
    ) -> Result<(), Failure> {
        let updates = updates.or(there.is_set("rebase.updaterefs")?);
        let old: Vec<_> = old.known().chain(&old.maybe).collect();
        if updates != Some(true) || old.is_empty() {
            return Ok(());
        }
        let ends = old.iter().map(|old| format!("--merged={old}"));
        let after = after.known().map(|after| format!("--no-merged={after}"));
        let range: Vec<_> = ends.chain(after).collect();
        // An earlier part may have made a branch where only a remote had one.
        let mut listing = vec!["for-each-ref", "--format=%(objectname)"];
        listing.extend(range.iter().map(String::as_str));
        let replaced = there.git(&listing)?;
        let on = self.head(there, place)?;
        for (name, other) in self.branches()? {
            let own = matches!(&on, Head::On(on) if *on == name);
            let gone = matches!(self.refs.get(&name), Some(None));
            let on_it = |commit| replaced.lines().any(|replaced| replaced == commit);
            if !own && !gone && other.exact().is_some_and(on_it) {
                let tip = Tip {
                    maybe: Vec::from_iter(other.commit),
                    ..Tip::default()
                };
                self.refs.insert(name, Some(tip));
            }
        }
        Ok(())
    }

    /// Every branch, and where the steps put it. One that they delete stays.
    fn branches(&self) -> Result<BTreeMap<String, Tip>, Failure> {
        let format = "--format=%(objectname) %(refname)";
        let listing = self
            .repository
            .git(&["for-each-ref", format, "refs/heads"])?;
        let listing = listing.lines().filter_map(|line| line.split_once(' '));
        let mut branches: BTreeMap<_, _> = listing
            .map(|(commit, name)| (name.to_owned(), Tip::at(commit.to_owned())))
            .collect();
        for (name, tip) in &self.refs {
            let tip = tip.clone().filter(|_| name.starts_with("refs/heads/"));
            branches.extend(tip.map(|tip| (name.clone(), tip)));
        }
        Ok(branches)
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
                let commit = self.repository.commit(seen)?;
                let tip = commit.map(|commit| Tip::seen(commit, self.is_refetched(seen)));
                self.refs
                    .insert(name.clone(), Some(tip.unwrap_or_default()));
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
            Some(Head::On(name)) => self.point(name.clone(), tip),
            Some(Head::Detached(_)) => {
                self.heads.insert(place.to_owned(), Head::Detached(tip));
            }
            _ => self.astray = true,
        }
    }

    fn point(&mut self, name: String, tip: Tip) {
        if let Some(Some(old)) = self.refs.insert(name.clone(), Some(tip)) {
            self.stood.push((name, old));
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
        Ok(Some(Tip::seen(commit, moves)))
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
        let to_head = to.is_some_and(|to| ["HEAD", "@"].contains(&to));
        if branches.is_empty() && to_head {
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
                Head::Detached(tip) => tips.push((String::new(), tip)),
                Head::On(name) => {
                    tips.extend(self.tip(&name)?.map(|tip| (quoted(short(&name)), tip)));
                    gone.push(name);
                }
            }
        }
        for name in branches {
            match self.branch(repository, &place, name)? {
                // It is put where it stands.
                Some(name)
                    if to_head
                        && matches!(self.head(repository, &place)?, Head::On(on) if on == name) => {
                }
                Some(name) => {
                    tips.extend(self.tip(&name)?.map(|tip| (quoted(short(&name)), tip)));
                    gone.push(name);
                }
                // It may be any but the one that git is on.
                None => {
                    let on = self.head(repository, &place)?;
                    for (name, tip) in self.branches()? {
                        if !matches!(&on, Head::On(on) if *on == name) {
                            tips.push((String::new(), tip));
                            gone.push(name);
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

    /// The commits of these tips that nothing else holds when these branches are gone from there. The text beside a tip
    /// says what stands there, for the question.
    fn lost(
        &self,
        tips: &[(String, Tip)],
        gone: &[String],
        to: Option<&Tip>,
    ) -> Result<Vec<Loss>, Failure> {
        let others = self.refs.iter().filter(|(name, _)| !gone.contains(name));
        let others = others.filter_map(|(_, tip)| tip.as_ref()).chain(to);
        let kept: Vec<&Tip> = others.chain(&self.given).collect();
        let mut losses = Vec::new();
        let fresh = tips.iter().flat_map(|(_, tip)| &tip.fresh);
        if fresh
            .clone()
            .any(|step| !kept.iter().any(|tip| tip.fresh.contains(step)))
        {
            losses.push(Loss {
                what: "lose a commit that an earlier part of the command makes".to_owned(),
                unsure: self.astray.then_some(STRAYED),
            });
        }
        let unknown = |tip: &Tip| tip.commit.is_none() && tip.maybe.is_empty();
        if tips.iter().any(|(_, tip)| unknown(tip)) {
            return Err(MOVED);
        }
        // A branch that has merged one of these holds what that one does, whichever it is.
        let merged = |tip: &Tip, commit: &String| {
            let has = |other: &Tip| tip.fresh.iter().all(|step| other.fresh.contains(step));
            !tip.fresh.is_empty()
                && kept
                    .iter()
                    .any(|other| other.maybe.contains(commit) && has(other))
        };
        let maybe = tips.iter().flat_map(|(_, tip)| {
            let maybe = tip.maybe.iter();
            maybe.filter(|commit| !merged(tip, commit))
        });
        let maybe: Vec<_> = maybe.collect();
        let known = tips.iter().flat_map(|(_, tip)| tip.known());
        let known: Vec<_> = known
            .chain(maybe.iter().copied())
            .map(String::as_str)
            .collect();
        if known.is_empty() {
            return Ok(losses);
        }

        let mut keep: Vec<String> = kept.iter().flat_map(|tip| tip.known()).cloned().collect();
        // What may hold them, when an earlier part does not take it away.
        let mut doubtful = Vec::new();
        let changed = self.refs.keys().filter(|name| !gone.contains(name));
        let excluded: Vec<_> = gone.iter().chain(changed).collect();
        let others = |start: &str, all: &str| {
            let names = excluded.iter().filter_map(|name| name.strip_prefix(start));
            let names = names.map(|name| format!("--exclude={name}"));
            names.chain([all.to_owned()]).collect::<Vec<_>>()
        };
        let branches = others("refs/heads/", "--branches");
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
        .extend(others("refs/tags/", "--tags"));
        if self.pruned {
            // A remote keeps the branch it calls its own.
            keep.push("--glob=refs/remotes/*/HEAD".to_owned());
            &mut doubtful
        } else {
            &mut keep
        }
        .extend(others("refs/remotes/", "--remotes"));

        let mut commits = self.repository.commits_of(&known, &keep)?;
        // What is fetched may hold them, or the branch that the guard does not know.
        let mut unsure = self.fetched.as_ref().map(|_| FETCHES);
        unsure = unsure.or(self.astray.then_some(STRAYED));
        unsure = unsure.or((!maybe.is_empty()).then_some(MOVED));
        if !commits.is_empty() && !doubtful.is_empty() {
            keep.extend(doubtful);
            let surely = self.repository.commits_of(&known, &keep)?;
            if surely.is_empty() {
                unsure = Some(EARLIER);
            } else {
                commits = surely;
            }
        }
        let mut owners: BTreeMap<_, BTreeSet<_>> = BTreeMap::new();
        for (owner, tip) in tips.iter().filter(|(owner, _)| !owner.is_empty()) {
            for commit in tip.known().chain(&tip.maybe) {
                owners.entry(commit).or_default().insert(owner.as_str());
            }
        }
        let mut each: BTreeMap<_, Vec<_>> = BTreeMap::new();
        for (tip, commit) in commits {
            let owners = owners.get(&tip).cloned().unwrap_or_default();
            each.entry(owners).or_default().push(commit);
        }
        losses.extend(each.into_iter().map(|(owners, commits)| {
            let owners = first_few(owners.into_iter().map(str::to_owned));
            let of = if owners.is_empty() { "" } else { " of " };
            Loss {
                what: format!(
                    "lose {}{of}{owners} that no other branch, branch of a remote or tag has: {}",
                    count(&commits),
                    named(&commits)
                ),
                unsure,
            }
        }));
        Ok(losses)
    }

    /// The branches of remotes that a branch stands for: the one it follows, and any of the same name. Rewriting a commit
    /// that one of them has parts the two.
    fn counterparts(&self, name: &str) -> Result<Vec<String>, Failure> {
        let repository = self.repository;
        let start = self.starts.get(name);
        if self.refollowed || hides_word(name) || start.is_some_and(|start| hides_word(start)) {
            // It may stand for any.
            let any = repository.git(&["for-each-ref", "--count=1", "refs/remotes"])?;
            return Ok(Vec::from_iter(
                (!any.is_empty()).then(|| "--remotes".to_owned()),
            ));
        }
        let same = format!("refs/remotes/*/{}", short(name));
        let listing = [
            "for-each-ref",
            "--format=%(refname) %(upstream)",
            name,
            &same,
        ];
        let listing = repository.git(&listing)?;
        let mut others: Vec<String> = listing
            .lines()
            .filter_map(|line| line.split_once(' '))
            .map(|(branch, follows)| if branch == name { follows } else { branch })
            .map(str::to_owned)
            .collect();
        if let Some(start) = start {
            let start = repository.git(&["rev-parse", "--symbolic-full-name", start]);
            others.push(start.unwrap_or_default().trim_end().to_owned());
        }
        let mut seen = Vec::new();
        for other in others {
            // It may follow a local branch, or one that is gone.
            if other.starts_with("refs/remotes/") && repository.commit(&other)?.is_some() {
                seen.push(other);
            }
        }
        Ok(seen)
    }

    /// The last commit, when a branch of a remote that stands for this one has it already.
    fn amended(&mut self) -> Result<Vec<Loss>, Failure> {
        let place = self.place.clone();
        let theirs = match self.head(self.repository, &place)? {
            Head::On(name) => self.counterparts(&name)?,
            Head::Detached(_) => return Ok(Vec::new()),
            Head::Unknown => self.counterparts(&UNKNOWN.to_string())?,
        };
        let tip = self.stands(self.repository, &place)?;
        // The commit was made a moment ago.
        if (tip.made || theirs.is_empty()) && !self.pushed {
            return Ok(Vec::new());
        }
        let commit = tip.commit.as_ref().ok_or(MOVED)?;
        let unsure = if self.pushed {
            Some(PUSHES)
        } else {
            (!tip.is_exact()).then_some(MOVED)
        };
        let on_remotes = self.on_remotes(&["--max-count=1", commit], &[], &theirs)?;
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
        let (repository, place) = (self.repository, self.place.clone());
        // Without a branch it leaves what a remote has alone.
        let (branch, tip) = match (&rebase.branch, self.head(repository, &place)?) {
            (Some(name), _) => {
                let own = if hides_word(name) {
                    None
                } else {
                    self.tip(&full(name))?
                };
                let tip = own.map_or_else(
                    || self.resolve(repository, &place, name),
                    |tip| Ok(Some(tip)),
                )?;
                (Some(full(name)), tip.ok_or(MISSING)?)
            }
            (None, Head::On(name)) => (Some(name), self.stands(repository, &place)?),
            (None, Head::Detached(tip)) => (None, tip),
            (None, Head::Unknown) => (Some(UNKNOWN.to_string()), Tip::default()),
        };
        let theirs = match &branch {
            Some(name) => self.counterparts(name)?,
            None => Vec::new(),
        };
        let (forks, mut left) = self.forks(repository, &place, rebase, &tip)?;
        let alone = theirs.is_empty() && !self.pushed;
        if alone && rebase.onto.is_none() && left.is_empty() {
            return Ok(Vec::new());
        }
        let upstream = self.upstream(repository, &place, rebase, &tip)?;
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
        let (to, name) = match (&rebase.onto, &upstream) {
            (Some(onto), Some(upstream)) => {
                upstream.commit.as_ref().ok_or(why(&rebase.upstream))?;
                left.push(upstream.clone());
                let to = self.resolve(repository, &place, onto)?.ok_or(MISSING)?;
                (to, &rebase.onto)
            }
            _ => (upstream.clone().unwrap_or_default(), &rebase.upstream),
        };
        let after = upstream.clone().unwrap_or_default().and(&forks);
        self.take_along(repository, &place, rebase.updates, [&tip, &after])?;
        let owner = branch.as_ref().filter(|name| !hides_word(name));
        let owner = owner.map(|name| quoted(short(name))).unwrap_or_default();
        // It takes those after these, so the branch no longer has the ones before.
        let left: Vec<_> = left.into_iter().map(|tip| (owner.clone(), tip)).collect();
        let mut losses = self.lost(&left, branch.as_slice(), Some(&to))?;
        for loss in &mut losses {
            loss.unsure = loss.unsure.or(to.commit.is_none().then_some(why(name)));
        }
        if alone {
            return Ok(losses);
        }
        let mut from = Vec::new();
        let mut stays = None;
        if let Some(upstream) = &upstream {
            let base = upstream.commit.clone().ok_or(why(&rebase.upstream))?;
            if forks.is_empty() {
                stays = self.stays(rebase, &tip, upstream)?;
            }
            from.push(base);
        }
        if stays == Some(true) {
            return Ok(losses);
        }
        // What a pull may have replaced, it may also have left for this one to replace.
        let maybe = tip.maybe.iter().map(String::as_str);
        let held: Vec<_> = maybe.chain([commit]).collect();
        let mut on_remotes = self.on_remotes(&held, &from, &theirs)?;
        let mut unsure = stays.map(|_| FETCHES);
        unsure = unsure.or((!tip.maybe.is_empty()).then_some(MOVED));
        if on_remotes.is_empty() && self.pushed {
            on_remotes = repository.commits(&held, &from)?;
            unsure = Some(PUSHES);
        }
        if !on_remotes.is_empty() {
            let (count, named) = (count(&on_remotes), named(&on_remotes));
            let also = (!forks.is_empty()).then_some(" or leave out");
            let also = also.unwrap_or_default();
            losses.push(Loss {
                what: format!("replace{also} {count} that a remote already has: {named}"),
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
        tip: &Tip,
    ) -> Result<Option<Tip>, Failure> {
        if rebase.root {
            return Ok(None);
        }
        let followed = match &rebase.upstream {
            None => self.followed(there, place, rebase)?,
            named => named.clone(),
        };
        let name = followed.as_deref().unwrap_or("@{upstream}");
        let upstream = self.resolve(there, place, name)?;
        match upstream {
            Some(upstream) if rebase.keeps => self.shared(tip, &upstream).map(Some),
            upstream => Ok(upstream),
        }
    }

    /// The full name of the branch that a rebase goes by, or nothing when the guard knows none.
    fn followed(
        &mut self,
        there: &Repository,
        place: &str,
        rebase: &Rebase,
    ) -> Result<Option<String>, Failure> {
        let names = match (&rebase.upstream, self.head(there, place)?) {
            (Some(name), _) => vec![name.clone()],
            (None, Head::On(on)) if !self.refollowed => {
                // One that a step made follows the branch it was made from.
                let start = self.starts.get(&on).filter(|start| *start != "HEAD");
                let set = format!("{}@{{upstream}}", short(&on));
                [set].into_iter().chain(start.cloned()).collect()
            }
            _ => Vec::new(),
        };
        for name in names.into_iter().filter(|name| !hides_word(name)) {
            if self.refs.contains_key(&full(&name)) {
                return Ok(Some(full(&name)));
            }
            match there.git(&["rev-parse", "--symbolic-full-name", &name]) {
                Ok(name) if name.starts_with("refs/") => {
                    return Ok(Some(name.trim_end().to_owned()));
                }
                Ok(_) | Err(FAILED) => {}
                Err(why) => return Err(why),
            }
        }
        Ok(None)
    }

    /// Where the upstream of a rebase stood before, as far as the branch still has commits from there that the upstream
    /// has not. Git takes them for removed on purpose, and leaves them out. Behind these, those of them that the
    /// upstream has no later version of.
    fn forks(
        &mut self,
        there: &Repository,
        place: &str,
        rebase: &Rebase,
        tip: &Tip,
    ) -> Result<(Vec<Tip>, Vec<Tip>), Failure> {
        let goes = match rebase.forks {
            Some(goes) => goes,
            None => there.is_set("rebase.forkpoint")? != Some(false),
        };
        if !goes {
            return Ok(Default::default());
        }
        let Some(name) = self.followed(there, place, rebase)? else {
            return Ok(Default::default());
        };
        let mut stood = Vec::new();
        for commit in tip.known() {
            match there.git(&["merge-base", "--fork-point", &name, commit]) {
                Ok(fork) => stood.push(Tip::at(fork.trim_end().to_owned())),
                Err(FAILED) => {}
                Err(why) => return Err(why),
            }
        }
        let steps = self.stood.iter().filter(|(branch, _)| *branch == name);
        stood.extend(steps.map(|(_, stood)| stood.clone()));
        let upstream = self.resolve(there, place, &name)?.unwrap_or_default();
        let (mut forks, mut alone) = (Vec::new(), Vec::new());
        for stood in stood {
            if self.has(tip, &stood)? && !self.has(&upstream, &stood)? {
                alone.extend(self.unversioned(&stood, &upstream)?);
                forks.push(stood);
            }
        }
        Ok((forks, alone))
    }

    /// Whether one of these surely has all that is known of the other.
    fn has(&self, one: &Tip, other: &Tip) -> Result<bool, Failure> {
        let fresh = other.fresh.iter().all(|step| one.fresh.contains(step));
        let mut own = vec!["--max-count=1"];
        own.extend(other.known().map(String::as_str));
        let known: Vec<_> = one.known().cloned().collect();
        Ok(fresh && self.repository.commits(&own, &known)?.is_empty())
    }

    /// Each commit that only the first has, when the second has no later version of it, also none from an earlier step.
    fn unversioned(&self, one: &Tip, other: &Tip) -> Result<Vec<Tip>, Failure> {
        if other.commit.is_none() || !one.fresh.is_empty() {
            return Ok(vec![one.clone()]);
        }
        let mut gone = self.only(one, other)?;
        let mut steps = BTreeSet::from_iter(other.fresh.iter().copied());
        while let Some(step) = steps.pop_last() {
            if let Some([old, except]) = self.anew.get(&step) {
                let (still, own) = (self.only(one, old)?, self.only(one, except)?);
                gone.retain(|commit| still.contains(commit) || !own.contains(commit));
                // These are older than this one, so none comes twice.
                let older = old.fresh.iter().filter(|step| !except.fresh.contains(step));
                steps.extend(older);
            }
        }
        Ok(gone)
    }

    /// The same, without what a step made.
    fn only(&self, one: &Tip, other: &Tip) -> Result<Vec<Tip>, Failure> {
        let commit = other.commit.as_deref().unwrap_or_default();
        let between = one.known().map(|one| format!("{commit}...{one}"));
        let between: Vec<_> = between.collect();
        let mut from: Vec<_> = between.iter().map(String::as_str).collect();
        // What makes the same change gets another mark than `>`.
        from.extend(["--left-right", "--cherry-mark"]);
        let listed = self.repository.log(VERSION, &from, &other.holds)?;
        let (gone, has): (Vec<_>, Vec<_>) = listed
            .iter()
            .partition(|(commit, _)| commit.starts_with('>'));
        let has: BTreeSet<_> = has.into_iter().map(|(_, version)| version).collect();
        let gone = gone.iter().filter(|(_, version)| !has.contains(version));
        Ok(gone
            .map(|(commit, _)| Tip::at(commit[1..].to_owned()))
            .collect())
    }

    /// Notes that a step makes the commits of the first tip anew, except those of the second.
    fn renew(&mut self, number: usize, old: &Tip, except: &Tip) {
        if old.commit.is_some() && except.commit.is_some() {
            self.anew.insert(number, [old.clone(), except.clone()]);
        }
    }

    /// The last commit that two branches share.
    fn shared(&self, one: &Tip, other: &Tip) -> Result<Tip, Failure> {
        if one.commit.is_none() || other.commit.is_none() {
            return Ok(Tip::default());
        }
        let mut bases = Vec::new();
        for commit in other.known() {
            let mut call = vec!["merge-base", commit];
            call.extend(one.known().map(String::as_str));
            let base = self.repository.git(&call);
            let base = base.map_err(|why| instead(why, "the two branches share no commit"))?;
            bases.push(base.trim_end().to_owned());
        }
        let both = other.fresh.iter().filter(|step| one.fresh.contains(step));
        let fresh: Vec<_> = both.copied().collect();
        Ok(Tip {
            commit: Some(bases.remove(0)),
            above: one.above.and(other.above).map(|_| fresh.len()),
            holds: bases,
            fetched: other.fetched,
            fresh,
            ..Tip::default()
        })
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
        let sure = tip.maybe.is_empty() && (tip.is_exact() || tip.made);
        let linear = merges.is_empty() && sure;
        Ok((rebase.stays && behind.is_empty() && linear).then_some(upstream.is_exact()))
    }

    /// The commits that these reach and that one of these branches of remotes has.
    fn on_remotes(
        &self,
        from: &[&str],
        keep: &[String],
        theirs: &[String],
    ) -> Result<Vec<String>, Failure> {
        let mut all = self.repository.commits(from, keep)?;
        let unpushed = self.repository.commits(from, &[keep, theirs].concat())?;
        let unpushed: BTreeSet<_> = unpushed.iter().collect();
        all.retain(|commit| !unpushed.contains(commit));
        Ok(all)
    }

    /// What a push takes from the remote.
    fn dropped(&mut self, push: &Push) -> Result<Vec<Loss>, Failure> {
        let targets = self.targets(push);
        if push.leased {
            let mut losses = Vec::new();
            for target in targets? {
                losses.extend(self.unleased(push, &target)?);
            }
            return Ok(losses);
        }
        let known = match &targets {
            Err(why) => format!("The guard cannot tell which commits would go: {why}"),
            Ok(targets) => {
                let mut commits = Vec::new();
                let mut seen = false;
                for target in targets {
                    if let Some(last) = self.repository.commit(&target.seen)? {
                        seen = true;
                        commits.extend(self.overwritten(target, &last)?);
                    }
                }
                match (seen, commits.as_slice()) {
                    (false, _) => "This clone has not seen it there".to_owned(),
                    (_, []) => "As this clone last saw it, no commit would go".to_owned(),
                    (_, commits) => format!(
                        "As this clone last saw it, {} would go that no other branch there has: {}",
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
        let first = targets.first().map(|target| &target.remote);
        let first = first.or(push.words.first().filter(|word| !hides_word(word)));
        let remote = first.map(|name| format!(" {}", quoted(name)));
        let remote = remote.unwrap_or_default();
        let names: Vec<_> = targets.into_iter().map(|target| target.name).collect();
        let names = if names.is_empty() {
            "what is".to_owned()
        } else {
            named(&names)
        };
        Ok(vec![Loss::sure(format!(
            "{verb} {names} on the remote{remote}, whatever is there by now. {known}"
        ))])
    }

    /// What a push takes from a branch of a remote although the remote looks at which commit is there.
    fn unleased(&mut self, push: &Push, target: &Target) -> Result<Option<Loss>, Failure> {
        let place = format!(
            "{} on the remote {}",
            quoted(&target.name),
            quoted(&target.remote)
        );
        let open = |why| {
            Ok(Some(Loss {
                what: format!("take commits from {place} that nobody has looked at"),
                unsure: Some(why),
            }))
        };
        // Git goes by the first lease that names the branch.
        let mut leases = push.leases.iter();
        let lease = leases.find(|(name, _)| hides_word(name) || full(name) == full(&target.name));
        let last = match lease {
            // The remote refuses it when there is such a branch.
            Some((_, Some(commit))) if commit.is_empty() => return Ok(None),
            Some((_, Some(commit))) => {
                let here = self.place.clone();
                match self.resolve(self.repository, &here, commit)? {
                    Some(tip) if tip.is_exact() => tip.commit,
                    Some(_) if hides_word(commit) => return open(IN_VARIABLE),
                    Some(_) => return open(MOVED),
                    None => return open("the lease names a commit that is not in this repository"),
                }
            }
            _ if self.is_refetched(&target.seen) => return open(FETCHES),
            _ => self.repository.commit(&target.seen)?,
        };
        // Git refuses a lease on a branch that this clone has not seen.
        let Some(last) = last else {
            return Ok(None);
        };
        let commits = self.overwritten(target, &last)?;
        let from = target.from.as_ref();
        let hidden = from.is_some_and(|tip| tip.commit.is_none() || !tip.maybe.is_empty());
        Ok((!commits.is_empty()).then(|| Loss {
            what: format!(
                "take {} from {place} that no other branch there has: {}",
                count(&commits),
                named(&commits)
            ),
            unsure: hidden.then_some(MOVED),
        }))
    }

    /// The commits that a push takes from a branch of a remote when it stands at this one.
    fn overwritten(&self, target: &Target, last: &str) -> Result<Vec<String>, Failure> {
        let mut keep: Vec<String> = target
            .from
            .iter()
            .filter_map(|tip| tip.commit.clone())
            .collect();
        let all = format!("refs/remotes/{}", target.remote);
        // What the remote calls `HEAD` is one of its other branches, or this one.
        keep.push(format!("--exclude={}", target.seen));
        keep.push(format!("--exclude={all}/HEAD"));
        keep.push(format!("--glob={all}/*"));
        self.repository.commits(&[last], &keep)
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
                remote: remote.to_owned(),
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
                remote: remote.to_owned(),
                seen: format!("refs/remotes/{remote}/{name}"),
                name,
                from,
            });
        }
        Ok(targets)
    }

    /// The stashes that go: one, or all.
    fn dropped_stashes(
        &mut self,
        which: Option<&str>,
        untracks: bool,
    ) -> Result<Vec<Loss>, Failure> {
        let names = self.repository.stashes()?;
        let mut stashes = self.stashes()?.clone();
        let earlier = "an earlier part of the command changes the stashes";
        let unsure = self.stashed.then_some(earlier);
        // With nothing to stash, an earlier part has made none, and this is the list.
        let older: Vec<_> = stashes.iter().flatten().copied().collect();
        let mut files = BTreeSet::new();
        if let Some(number) = which.and_then(stash_number) {
            if self.applied.contains(&number) {
                return Ok(Vec::new());
            }
            // Git stops when there is none of that number.
            let dropped = stashes.get(number).copied();
            stashes = Vec::from_iter(dropped.filter(Option::is_none));
            if let Some(old) = dropped.flatten().or(older.get(number).copied()) {
                files = self.repository.stashed(old)?;
                stashes.push(Some(old));
            }
        } else {
            let mut at = 0..;
            stashes.retain(|_| at.next().is_none_or(|at| !self.applied.contains(&at)));
        }
        let mut losses = Vec::new();
        // What a step stashes is a change now, or was in a stash or a commit that an earlier one has taken back.
        if stashes.contains(&None) {
            if self.unseen
                || self.strayed
                || older.len() < names.len()
                || self.repository.has_changes()?
            {
                losses.push(Loss {
                    what: "destroy the changes that are not committed".to_owned(),
                    unsure,
                });
            }
            losses.extend(self.unmade(untracks)?);
        }
        let names: Vec<_> = stashes
            .iter()
            .flatten()
            .filter_map(|at| names.get(*at))
            .collect();
        if names.is_empty() {
            return Ok(losses);
        }
        let what = match names.len() {
            1 if files.is_empty() => format!("destroy the stash {}", named(names)),
            1 => format!(
                "destroy the stash {} with changes to {}",
                named(names),
                named(&files)
            ),
            many => format!("destroy {many} stashes: {}", named(names)),
        };
        losses.push(Loss { what, unsure });
        Ok(losses)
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
            } else if path.contains(['*', '?', '[']) && worktrees.len() > 1 {
                Err(IN_VARIABLE)
            } else {
                Ok(Vec::new())
            };
        };
        let there = &Repository {
            folder: Some(&worktree.path),
            within: &[],
            ..*self.repository
        };
        let name = format!("the worktree {}", quoted(path));
        // One whose folder is gone has nothing but its place in the history.
        if !Path::new(&worktree.path).exists() {
            let tip = worktree
                .detached
                .clone()
                .map(|commit| (name, Tip::at(commit)));
            return self.lost(tip.as_slice(), &[], None);
        }
        let place = there.place()?;
        if self.unstashed.contains(&place) {
            return Err("an earlier part of the command takes work out of the stash there");
        }
        let mut losses = match there.held(forced, changed) {
            Ok(held) => Vec::from_iter(held),
            Err(why) => vec![Loss {
                what: "destroy work".to_owned(),
                unsure: Some(why),
            }],
        };
        for loss in &mut losses {
            loss.what += &format!(" in {name}");
        }
        if let Some(operation) = Repository::operation(&place) {
            losses.push(Loss::sure(format!(
                "destroy the {operation} that is in progress in {name}, with any change that git put aside for it"
            )));
        }
        if let Head::Detached(tip) = self.head(there, &place)? {
            losses.extend(self.lost(&[(name, tip)], &[], None)?);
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

/// The place of a stash on the list, by a name such as `stash@{1}`.
fn stash_number(name: &str) -> Option<usize> {
    let number = name.trim_start_matches("refs/").strip_prefix("stash@{");
    let number = number.and_then(|number| number.strip_suffix('}'));
    number.unwrap_or(name).parse().ok()
}
