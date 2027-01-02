//! What is in progress in a checkout, by the documents of Bonsai's in it. `docs/PRODUCT.md` says where they are.
//!
//! A checkout may come from a stranger and the line goes to the agent, so it holds nothing that a document says in
//! words, and of names only those in the form that the conventions give.

use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

/// Where the disk is slow, the line is left out, because session start takes an engine that is slow for a broken one.
const TIME: Duration = Duration::from_secs(1);
/// Of each kind of document, only so many are read, the newest first.
const MOST_FILES: usize = 2_000;
const LARGEST_HEADER: u64 = 4 << 10;
const LARGEST_FILE: u64 = 1 << 20;
const MOST_NAMED: usize = 3;
/// The longest part of a path.
const LONGEST_NAME: usize = 64;
/// In bytes. `tests/skills.sh` holds session start to its budget with a line of this length.
const LONGEST_LINE: usize = 600;

/// The line that names what is in progress in the checkout around the current folder, and the skills that go on with it.
pub fn in_progress() -> Option<String> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || sender.send(look()));
    receiver.recv_timeout(TIME).ok().flatten()
}

fn look() -> Option<String> {
    let folder = std::env::current_dir().ok()?.canonicalize().ok()?;
    let root = folder
        .ancestors()
        .find(|folder| folder.join(".git").exists())?;
    let place = place(root)?;
    let plans = documents(root, &place, "plan");
    let specs = documents(root, &place, "spec");

    let mut found = Vec::new();
    for status in ["building", "approved", "draft"] {
        found.extend(plans.iter().filter(|plan| plan.status == status));
    }
    found.extend(specs.iter().filter(|spec| {
        let planned = || plans.iter().any(|plan| plan.is_from(spec));
        spec.status == "draft" || (spec.status == "approved" && !planned())
    }));
    let named = found.iter().take(MOST_NAMED);
    let named: Vec<_> = named
        .map(|document| document.describe(root, &specs))
        .collect();
    let line = |shown: usize| {
        let more = match found.len() - shown {
            0 => String::new(),
            more => format!(" And {more} more."),
        };
        let named = named[..shown].join(" ");
        format!("In progress in this checkout: {named}{more}")
    };
    let mut lines = (1..=named.len()).rev().map(line);
    lines.find(|line| line.len() <= LONGEST_LINE)
}

struct Document {
    kind: &'static str,
    /// From the root of the checkout.
    path: String,
    /// Empty when the name or the header is not as the conventions say, so that the document is never named.
    status: String,
    /// What it was made from. Without a header that can be read, all that was read, which may say it some other way.
    from: String,
}

impl Document {
    /// Whether it was made from this one, by the name of the file alone, because the path before it is written in many ways.
    fn is_from(&self, other: &Self) -> bool {
        let name = other.path.rsplit('/').next();
        name.is_some_and(|name| self.from.contains(name))
    }

    fn describe(&self, root: &Path, specs: &[Self]) -> String {
        let (state, next) = match (self.kind, self.status.as_str()) {
            (_, "building") => {
                let steps = steps(root, &self.path);
                let steps = steps.map(|(done, all)| format!(", {done} of {all} steps ticked"));
                let state = format!("being built{}", steps.unwrap_or_default());
                (state, "`/bonsai grow` goes on with it.")
            }
            ("plan", "approved") => ("approved".to_owned(), "`/bonsai grow` can start it."),
            (_, "approved") => (
                "approved and has no plan".to_owned(),
                "`/bonsai sprout` goes on with it.",
            ),
            // `grow` made it from a list of the user's own, and by itself it looks for no draft.
            ("plan", _) if !specs.iter().any(|spec| self.is_from(spec)) => (
                "a draft".to_owned(),
                "`/bonsai grow` with its path goes on with it.",
            ),
            _ => ("a draft".to_owned(), "`/bonsai sprout` goes on with it."),
        };
        format!("`{}` is {state}. {next}", self.path)
    }
}

/// The folder of the documents, or nothing when the one that is named is no plain path.
fn place(root: &Path) -> Option<String> {
    let files = [
        "CLAUDE.md",
        ".claude/CLAUDE.md",
        "AGENTS.md",
        ".claude/AGENTS.md",
    ];
    let named = files.iter().find_map(|file| {
        let text = read(root, file, LARGEST_FILE)?;
        text.lines().find_map(|line| {
            let place = line.strip_prefix("- Bonsai documents: `")?;
            let place = place.trim_end().strip_suffix('`')?;
            Some(place.strip_suffix('/').unwrap_or(place).to_owned())
        })
    });
    let place = named.unwrap_or_else(|| "docs/bonsai".to_owned());
    let plain = |part: &str| {
        let known = |letter: char| letter.is_ascii_alphanumeric() || "._-".contains(letter);
        let dots = part.trim_matches('.').is_empty();
        !dots && part.len() <= LONGEST_NAME && part.chars().all(known)
    };
    place.split('/').all(plain).then_some(place)
}

/// The documents of a kind, the newest first.
fn documents(root: &Path, place: &str, kind: &'static str) -> Vec<Document> {
    let folder = format!("{place}/{kind}s");
    let listing = inside(root, &folder).and_then(|folder| folder.read_dir().ok());
    let names = listing.into_iter().flatten().flatten();
    let names = names.filter_map(|entry| entry.file_name().into_string().ok());
    let mut names: Vec<_> = names.filter(|name| name.ends_with(".md")).collect();
    names.sort_unstable_by(|one, other| other.cmp(one));
    names.truncate(MOST_FILES);
    let documents = names.into_iter().filter_map(|name| {
        let path = format!("{folder}/{name}");
        let text = read(root, &path, LARGEST_HEADER)?;
        let header = is_dated(&name).then(|| header(&text, kind)).flatten();
        let (status, from) = header.unwrap_or_else(|| (String::new(), text));
        Some(Document {
            kind,
            path,
            status,
            from,
        })
    });
    documents.collect()
}

/// Whether a file is named `<date>-<name>.md`.
fn is_dated(file: &str) -> bool {
    let Some((date, name)) = file
        .strip_suffix(".md")
        .and_then(|name| name.split_at_checked(11))
    else {
        return false;
    };
    let dated = date.bytes().zip(*b"0000-00-00-").all(|(byte, form)| {
        if form == b'0' {
            byte.is_ascii_digit()
        } else {
            byte == form
        }
    });
    let word = |word: &str| {
        let known = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
        !word.is_empty() && word.bytes().all(known)
    };
    dated && name.len() <= LONGEST_NAME && name.split('-').all(word)
}

/// The status and the source of a document of this kind, when its header is as it should be.
fn header(text: &str, kind: &str) -> Option<(String, String)> {
    let mut lines = text.lines();
    let mut next = |start: &str| {
        let value = lines.next()?.strip_prefix(start)?.trim();
        // A value has no quotes and no comment.
        let plain = !value.starts_with(['"', '\'', '#']) && !value.contains(" #");
        plain.then(|| value.to_owned())
    };
    let whole = |value: &String| !value.is_empty();
    next("---").filter(String::is_empty)?;
    next("kind: ").filter(|value| value == kind)?;
    let status = next("status: ")?;
    let from = next("from: ").filter(whole)?;
    if kind == "plan" {
        next("branch: ").filter(whole)?;
    }
    next("---").filter(String::is_empty)?;
    Some((status, from))
}

/// How many steps of a plan have a tick, and how many there are, when all of it can be read.
fn steps(root: &Path, plan: &str) -> Option<(usize, usize)> {
    let text = read(root, plan, LARGEST_FILE)?;
    let count = |mark: &str| {
        let steps = text.lines().filter_map(|line| line.strip_prefix(mark));
        steps
            .filter(|step| step.starts_with(|first: char| first.is_ascii_digit()))
            .count()
    };
    let done = count("- [x] ") + count("- [X] ");
    let all = done + count("- [ ] ");
    (all > 0 && (text.len() as u64) < LARGEST_FILE).then_some((done, all))
}

/// The start of a file of the checkout, up to this many bytes.
fn read(root: &Path, path: &str, most: u64) -> Option<String> {
    let path = inside(root, path)?;
    // Opening a pipe would wait for somebody who writes to it.
    if !path.metadata().ok()?.is_file() {
        return None;
    }
    let mut start = Vec::new();
    let file = File::open(path).ok()?;
    file.take(most).read_to_end(&mut start).ok()?;
    Some(String::from_utf8_lossy(&start).into_owned())
}

/// Where something in the checkout is, or nothing when a link leads out of it.
fn inside(root: &Path, path: &str) -> Option<PathBuf> {
    let path = root.join(path).canonicalize().ok()?;
    path.starts_with(root).then_some(path)
}
