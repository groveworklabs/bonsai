//! Reads a command string the way a shell would, as far as the guard needs: which simple commands it holds, and which
//! of them stand somewhere the guard cannot follow. It models little of the shell on purpose: where it is not sure what
//! the shell would run, it marks a word as unknown, or doubts the whole text, and the guard asks.

use std::collections::{HashMap, HashSet};

const HIDDEN: &str = "the command hides the program it runs";

/// Stands in a word for text only the shell knows, such as a variable set elsewhere. No shell word can hold it.
pub const UNKNOWN: char = '\0';

/// How deep substitutions and nested shells are followed.
const DEEPEST: usize = 32;

/// How many steps the reading of one command may take, so that it ends well inside the launcher's two seconds.
pub const MOST_STEPS: usize = 1_000_000;

/// What ends a word. `list` consumes every one of them.
const BREAKS: &str = " \t\n;&|()<>";
const KEYWORDS: [&str; 10] = [
    "if", "then", "elif", "else", "while", "until", "do", "!", "{", "time",
];
const DECLARES: [&str; 5] = ["export", "declare", "typeset", "local", "readonly"];
const MOVES: [&str; 3] = ["cd", "pushd", "popd"];
/// Programs that run the text they are given.
const SHELLS: [&str; 11] = [
    "eval", "trap", "sh", "bash", "dash", "zsh", "ksh", "fish", "su", "ssh", "watch",
];
/// Those of them that take one word as their text after `-c`, and the words after it as its arguments.
const TAKE_ONE: [&str; 5] = ["sh", "bash", "dash", "zsh", "ksh"];
/// Programs whose text runs in a folder that the reader does not know.
const RUN_ELSEWHERE: [&str; 3] = ["ssh", "su", "submodule"];
/// Programs that run the program they are given.
pub const PREFIXES: [&str; 14] = [
    "sudo",
    "doas",
    "env",
    "command",
    "builtin",
    "exec",
    "nohup",
    "nice",
    "time",
    "timeout",
    "noglob",
    "nocorrect",
    "xargs",
    "-",
];
/// Commands that give the variables they name a value the reader does not follow.
const SETTERS: [&str; 7] = [
    "for",
    "select",
    "read",
    "mapfile",
    "readarray",
    "printf",
    "getopts",
];
/// Subcommands of git that do the same.
const GIT_SHELLS: [&str; 4] = ["submodule", "rebase", "bisect", "filter-branch"];
/// Programs that only print the words after them.
pub const PRINTERS: [&str; 2] = ["echo", "printf"];
const REPOSITORY_VARIABLES: [&str; 4] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_COMMON_DIR",
];
/// Variables that name the folder git reads its settings from.
const HOMES: [&str; 2] = ["HOME", "XDG_CONFIG_HOME"];

pub struct Word {
    pub text: String,
    /// The word as it is written.
    raw: String,
    /// What is written where the word holds unknown text.
    hidden: String,
    /// Some of it came out of a variable.
    pub variable: bool,
    /// It holds a brace or a pattern outside quotes, so the shell may put something else in its place.
    pub rewritten: bool,
}

impl Word {
    /// The name of the program this word would run. File names on macOS ignore case, in zsh `=git` is git's path, and there
    /// no blank has to follow the brace that opens a group.
    pub fn program(&self) -> String {
        let name = self.text.rsplit('/').next().unwrap_or_default();
        name.trim_start_matches(['=', '{']).to_ascii_lowercase()
    }

    pub fn unknown(&self) -> bool {
        self.rewritten || self.text.contains(UNKNOWN)
    }

    /// The word as an argument: only unknown text when it may be an option the reader cannot name. What one of these
    /// is set to may be unknown, but not which option it is.
    pub fn argument(&self) -> &str {
        let named = ["--source=", "--force-with-lease=", "--onto="]
            .iter()
            .any(|option| self.text.starts_with(option));
        let option = self.text.starts_with(['-', '{']) && !named;
        if option && self.unknown() {
            "\0"
        } else {
            &self.text
        }
    }

    /// Whether it is a substitution that gives the name of the branch `HEAD` is on.
    pub fn names_current_branch(&self) -> bool {
        let inside = self.hidden.trim_matches(['(', ')', ' ']);
        self.text == "\0"
            && [
                "git branch --show-current",
                "git rev-parse --abbrev-ref HEAD",
                "git symbolic-ref --short HEAD",
            ]
            .contains(&inside)
    }
}

pub struct Command {
    pub words: Vec<Word>,
    /// It stands in a substitution, or in text that another shell runs.
    pub nested: bool,
    /// A command may have changed the folder before it runs, or a variable names another repository.
    pub elsewhere: bool,
    /// A variable may lead git to other settings, or change which files a path matches.
    pub settings: bool,
    /// Of two commands with the same number, the second runs only when the first has succeeded.
    pub chain: Option<usize>,
}

pub struct Reading {
    pub commands: Vec<Command>,
    /// The folder that a `cd` at the start of the text goes to, for every command that is not `elsewhere`.
    pub start: Option<String>,
    /// Why the reading may have missed a command that the text holds.
    pub doubt: Option<&'static str>,
}

/// The simple commands in a text, in order, or nothing when it takes too long to follow.
pub fn read(text: &str) -> Option<Reading> {
    let chars: Vec<char> = text.chars().collect();
    let mut shell = Shell::default();
    Reader::new(&mut shell, &chars).list(0, false, false);
    if shell.variables.contains_key("IFS") {
        shell.changed.extend(shell.variables.keys().cloned());
    }
    // A function or a loop may use a variable before the text says what else it holds, so the text is read again.
    if !shell.changed.is_empty() {
        shell = Shell {
            changed: shell.changed,
            steps: shell.steps,
            lost: shell.lost,
            ..Shell::default()
        };
        Reader::new(&mut shell, &chars).list(0, false, false);
    }
    shell.settle();
    // Whatever prints may turn an escape into any letter.
    if shell.fed && (mentions_form(text) || escapes(text)) {
        shell.doubt = Some("a shell in it reads commands from another part of it");
    }
    if shell.unsure && mentions_form(text) {
        shell.doubt = Some("it cannot be sure where a quote or a substitution in the command ends");
    }
    (!shell.lost).then_some(Reading {
        commands: shell.commands,
        start: shell.start,
        doubt: shell.doubt,
    })
}

#[derive(Default)]
struct Shell {
    commands: Vec<Command>,
    /// What each variable holds, as far as this text says.
    variables: HashMap<String, String>,
    /// The variables that hold more than one value, or one the reader does not follow.
    changed: HashSet<String>,
    /// Every text that was put in a variable, as it is written.
    values: String,
    /// A command changed the folder.
    moved: bool,
    /// The folder that the first command went to, when it is sure that all the others run there.
    start: Option<String>,
    /// The first command that may run more than once, or later than it stands.
    repeats: Option<usize>,
    /// The number of the commands that `&&` joins here.
    chain: usize,
    /// A `||` stands before this on the same list, so what follows it may not have run.
    skips: bool,
    /// Some of the text may have been read as data that is not.
    unsure: bool,
    /// A shell reads commands from its standard input.
    fed: bool,
    doubt: Option<&'static str>,
    steps: usize,
    /// It nests too deep, or takes too many steps.
    lost: bool,
}

impl Shell {
    /// Marks what a loop or a function holds when the folder changes, because it may run after a change that stands
    /// later in the text.
    fn settle(&mut self) {
        if let Some(from) = self.repeats.filter(|_| self.moved) {
            for command in &mut self.commands[from..] {
                command.elsewhere = true;
            }
        }
    }

    /// Ends a shell inside this one. What it ran again, it ran where it was then, and this one is still where it was.
    fn leave(&mut self, outside: (bool, Option<usize>)) {
        self.settle();
        (self.moved, self.repeats) = outside;
    }
}

/// How a program takes the text it runs.
#[derive(Clone, Copy)]
enum Takes {
    /// All the words, as one text.
    Joined,
    /// The first word. The others are its arguments.
    First,
    /// Each word may be a text of its own.
    Each,
}

enum Expansion {
    /// Not an expansion: the dollar sign is itself.
    Literal,
    Value(String),
    Unknown,
}

struct Heredoc {
    delimiter: String,
    quoted: bool,
    tabs: bool,
}

struct Reader<'a> {
    shell: &'a mut Shell,
    chars: &'a [char],
    at: usize,
    /// What is written where the word that is being read holds unknown text.
    hidden: String,
}

impl<'a> Reader<'a> {
    fn new(shell: &'a mut Shell, chars: &'a [char]) -> Self {
        Self {
            shell,
            chars,
            at: 0,
            hidden: String::new(),
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn next(&mut self) -> Option<char> {
        self.spend(1);
        let next = self.peek();
        self.at += usize::from(next.is_some());
        next
    }

    fn eat(&mut self, wanted: char) -> bool {
        let found = self.peek() == Some(wanted);
        self.at += usize::from(found);
        found
    }

    fn give_up(&mut self) {
        self.shell.lost = true;
        self.at = self.chars.len();
    }

    fn spend(&mut self, steps: usize) {
        self.shell.steps += steps;
        if self.shell.steps > MOST_STEPS {
            self.give_up();
        }
    }

    /// The text from a place up to here, to be copied. Text that nests is copied at every depth, so it takes steps.
    fn written(&mut self, start: usize) -> &'a [char] {
        let written = &self.chars[start..self.at];
        self.spend(written.len());
        if self.shell.lost { &[] } else { written }
    }

    /// Gives up on the whole text when it nests too deep.
    fn too_deep(&mut self, depth: usize) -> bool {
        if depth > DEEPEST || self.shell.lost {
            self.give_up();
        }
        self.shell.lost
    }

    /// Reads commands to the end of the text, or to the `)` that closes a substitution.
    fn list(&mut self, depth: usize, nested: bool, closes: bool) {
        if self.too_deep(depth) {
            return;
        }
        let mut words = Vec::new();
        let mut heredocs = Vec::new();
        // What stood before each `(` that is still open. A subshell leaves the folder as it was.
        let mut open = Vec::new();
        let mut patterns = false;
        let mut arithmetic = false;
        // Where the commands of this line start.
        let mut line = self.shell.commands.len();
        // Nothing but blanks and comments stands after the last operator, so a new line does not end anything.
        let mut bare = true;
        while let Some(next) = self.next() {
            match next {
                ' ' | '\t' => {}
                '\\' if self.eat('\n') => {}
                '#' => {
                    // In parentheses, or right after one, it may be part of a pattern of zsh.
                    self.shell.unsure |=
                        !open.is_empty() || (self.at > 1 && self.chars[self.at - 2] == ')');
                    while self.peek().is_some_and(|next| next != '\n') {
                        self.at += 1;
                    }
                }
                '\n' | ';' | '&' | '|' | '(' | ')' => {
                    if next == '(' {
                        arithmetic |= self.peek() == Some('(');
                        self.array(&words);
                    }
                    // The `)` of its patterns may be read as the end of the substitution, or of a subshell.
                    patterns |= words.iter().any(|word: &Word| word.text == "case");
                    self.shell.unsure |= closes && patterns;
                    let function = words.last().is_some_and(|word| !word.text.ends_with('='));
                    if depth == 0 && next == '&' && open.is_empty() {
                        self.start(&mut words);
                    }
                    self.end(&mut words, depth, nested);
                    if next != '\n' || !bare {
                        self.link(next);
                    }
                    bare = true;
                    // A word right before a `(` is the name of a function, unless it opens an array.
                    if next == '(' && function {
                        self.shell.repeats.get_or_insert(self.shell.commands.len());
                    }
                    match next {
                        '\n' => {
                            for heredoc in heredocs.drain(..) {
                                self.heredoc(&heredoc, depth, line);
                            }
                            line = self.shell.commands.len();
                        }
                        '(' => open.push((self.shell.moved, self.shell.repeats)),
                        ')' if closes && open.is_empty() => return,
                        ')' => {
                            if let Some(outside) = open.pop().filter(|_| !patterns) {
                                self.shell.leave(outside);
                            }
                        }
                        _ => {}
                    }
                }
                '<' | '>' if self.eat('(') => {
                    let start = self.at;
                    self.substitution(depth);
                    words.push(Word {
                        text: UNKNOWN.into(),
                        raw: String::new(),
                        hidden: self.written(start).iter().collect(),
                        variable: false,
                        rewritten: false,
                    });
                    // What is joined to it belongs to the word, a `#` included.
                    self.word(&mut Vec::new(), depth);
                    bare = false;
                }
                '<' if self.eat('<') => {
                    // The text after `<<<` is kept as a word, because a shell may be what reads it.
                    if !self.eat('<') {
                        // In arithmetic it is a shift.
                        self.shell.unsure |= arithmetic
                            || words.first().is_some_and(|word: &Word| {
                                word.text == "let" || DECLARES.contains(&word.text.as_str())
                            });
                        heredocs.push(self.delimiter());
                    }
                    bare = false;
                }
                '<' | '>' => {
                    while matches!(self.peek(), Some('>' | '&' | '|')) {
                        self.at += 1;
                    }
                    self.blanks();
                    self.word(&mut Vec::new(), depth);
                    bare = false;
                }
                _ => {
                    self.at -= 1;
                    self.word(&mut words, depth);
                    bare = false;
                }
            }
        }
        self.shell.unsure |= closes;
        self.end(&mut words, depth, nested);
    }

    /// Reads up to the `)` that closes a substitution.
    fn substitution(&mut self, depth: usize) {
        self.apart(|reader| reader.list(depth + 1, true, true));
    }

    /// Reads what runs in a shell of its own, so that a change of folder in it ends with it.
    fn apart(&mut self, read: impl FnOnce(&mut Self)) {
        let outside = (self.shell.moved, self.shell.repeats.take());
        let chain = (self.shell.chain, self.shell.skips);
        read(self);
        (self.shell.chain, self.shell.skips) = chain;
        self.shell.leave(outside);
    }

    /// Ends the chain of commands at what stands between two of them, unless that is `&&`.
    fn link(&mut self, next: char) {
        let before = self.at.checked_sub(2).map(|before| self.chars[before]);
        let twice = self.peek() == Some(next) || before == Some(next);
        let shell = &mut *self.shell;
        match next {
            '&' if twice => shell.chain += usize::from(shell.skips),
            '|' if twice => {
                shell.chain += 1;
                shell.skips = true;
            }
            _ => {
                shell.chain += 1;
                shell.skips &= next == '|';
            }
        }
    }

    /// Follows a `cd` that ends at this `&`, when it is the first command, takes one path that is written out and is
    /// joined to the next by `&&`. Without the `cd`, nothing after it on its list runs. A path that starts in any other
    /// way than these may be looked up in `CDPATH`. Nothing but comments may stand before it, because a `{` or an `if`
    /// there may open a group that runs in a shell of its own.
    fn start(&mut self, words: &mut Vec<Word>) {
        let joined = self.peek() == Some('&');
        let written = &self.chars[..self.at - 1];
        let first = || {
            let written: String = written.iter().collect();
            let mut lines = written.lines().rev().map(str::trim_start);
            // A redirection that fails keeps the `cd` from running.
            lines
                .next()
                .is_some_and(|line| line.starts_with("cd") && !line.contains(['<', '>']))
                && lines.all(|line| line.is_empty() || line.starts_with('#'))
        };
        let shell = &mut *self.shell;
        if let [cd, path] = words.as_slice()
            && cd.text == "cd"
            && let Some(path) = literal(path)
            && (path == ".."
                || ["/", "./", "../"]
                    .iter()
                    .any(|start| path.starts_with(start)))
            && joined
            && shell.start.is_none()
            && shell.commands.is_empty()
            && first()
        {
            shell.start = Some(path.to_owned());
            words.clear();
        } else if !joined && !written.ends_with(&['&']) && !written.ends_with(&['|']) {
            // What stands before a single `&` runs in a shell of its own, the `cd` included.
            shell.moved |= shell.start.is_some();
        }
    }

    /// Notes the array that a parenthesis opens when a word such as `NAME=` stands right before it.
    fn array(&mut self, words: &[Word]) {
        let before = self.at.checked_sub(2).map(|before| self.chars[before]);
        let name = words.last().and_then(|word| word.text.strip_suffix('='));
        if let Some(name) = name.filter(|_| before == Some('=')) {
            let name = name.trim_end_matches('+').to_owned();
            self.shell.changed.insert(name);
            let rest = &self.chars[self.at..];
            let elements = rest.iter().take_while(|next| **next != ')');
            let before = self.shell.values.len();
            self.shell.values.extend(elements);
            self.shell.values.push(' ');
            self.spend(self.shell.values.len() - before);
        }
    }

    /// Records the command that these words make, and follows the text it runs when it is a shell.
    fn end(&mut self, words: &mut Vec<Word>, depth: usize, nested: bool) {
        let mut words = std::mem::take(words).into_iter().peekable();
        while let Some(keyword) = words.next_if(|word| KEYWORDS.contains(&word.text.as_str())) {
            if ["while", "until", "do", "{"].contains(&keyword.text.as_str()) {
                self.shell.repeats.get_or_insert(self.shell.commands.len());
            }
            // What follows runs when this one fails.
            self.shell.skips |= keyword.text == "!";
        }
        while words.next_if(|word| self.assign(word)).is_some() {}
        let mut words: Vec<Word> = words.collect();
        let Some(program) = words.first().map(Word::program) else {
            return;
        };
        let program = program.as_str();
        if let Some(at) = words.iter().position(|word| word.program() == "xargs") {
            hide_replaced(&mut words[at..]);
        }
        if DECLARES.contains(&program) || PREFIXES.contains(&program) {
            // An option such as `-n` or `-l` makes the variable hold something else than the text says.
            let changes = words.iter().any(|word| {
                let letters = word.text.strip_prefix('-').unwrap_or_default();
                !letters.chars().all(|letter| "xrg".contains(letter))
            });
            for word in &words {
                if self.assign(word) && changes {
                    let name = word.text.split('=').next().unwrap_or_default();
                    self.shell.changed.insert(name.to_owned());
                }
            }
        }
        let sets = SETTERS.contains(&program)
            && (program != "printf" || words.iter().any(|word| word.text.starts_with("-v")));
        if sets {
            let names = words[1..].iter().map(|word| word.text.clone());
            self.shell.changed.extend(names);
            if ["read", "mapfile", "readarray"].contains(&program) {
                self.shell.values.extend(self.chars);
            } else {
                self.shell.values += &joined(&words);
            }
            self.shell.values.push(' ');
            self.spend(self.chars.len());
        }
        // These run what follows them in this shell.
        let run = words.iter().map(Word::program).find(|word| {
            !["command", "builtin", "noglob", "nocorrect"].contains(&word.as_str())
                && !word.starts_with('-')
        });
        let run = run.unwrap_or_default();
        self.shell.moved |= MOVES.contains(&run.as_str())
            // The first command of its body stands behind the name of a function.
            || (run == "function" && runs(&words, &MOVES));
        if ["trap", "function"].contains(&run.as_str()) {
            self.shell.repeats.get_or_insert(self.shell.commands.len());
        }
        let words = split_texts(words);

        let own = text_it_runs(&words);
        self.shell.fed |= own.is_some_and(|(own, _)| reads_input(&words, own));
        let texts = own.map(|(own, takes)| match takes {
            Takes::Joined => vec![joined(own).replace("--exec=", "")],
            Takes::Each => own.iter().map(|word| word.text.clone()).collect(),
            Takes::First => {
                // A parameter such as `$1` or `$@` in the text holds one of the others.
                let arguments = joined(own.get(1..).unwrap_or_default());
                self.spend(arguments.len());
                self.shell.values += &arguments;
                self.shell.values.push(' ');
                own.iter().take(1).map(|word| word.text.clone()).collect()
            }
        });
        self.doubt(&words, texts.is_some());
        let set = |names: &[&str]| {
            let variables = &self.shell.variables;
            names.iter().any(|name| variables.contains_key(*name))
        };
        let elsewhere = self.shell.moved || set(&REPOSITORY_VARIABLES) || changes_folder(&words);
        let mut variables = self.shell.variables.keys();
        let settings = set(&HOMES)
            || variables.any(|name| name.starts_with("GIT_CONFIG") || name.ends_with("_PATHSPECS"));
        // A call of git that names another repository runs its text there too.
        let away = elsewhere || runs(&words, &RUN_ELSEWHERE) || {
            let mut call = words.iter().skip_while(|word| word.program() != "git");
            call.any(names_repository)
        };
        self.shell.commands.push(Command {
            words,
            nested,
            elsewhere,
            settings,
            chain: (!nested).then_some(self.shell.chain),
        });
        for text in texts.unwrap_or_default() {
            if run == "eval" {
                self.nested_text(&text, depth);
            } else {
                self.apart(|reader| {
                    reader.shell.moved |= away;
                    reader.nested_text(&text, depth);
                });
            }
        }
    }

    /// Doubts the text when a program that the reader cannot name may be a form the text mentions.
    fn doubt(&mut self, words: &[Word], shell: bool) {
        let program = words[0].program();
        if PRINTERS.contains(&program.as_str()) {
            return;
        }
        let braces = |word: &Word| {
            let mut names = word.text.split(['{', ',', '}']);
            word.rewritten
                && word.text.starts_with('{')
                && names.any(|name| name.rsplit('/').next() == Some("git"))
        };
        let list = words[0].rewritten && words[0].text.contains('{') && words[0].text.contains(',');
        let mut hidden = list || words.iter().any(braces);
        let prefix = PREFIXES.contains(&program.as_str());
        // Where the program stands that the reader cannot name. After a program such as `env` it may be any word.
        let unknown = words
            .iter()
            .take(if prefix { words.len() } else { 1 })
            .position(|word| word.unknown() && !word.text.contains('='));
        if unknown.is_some() || (shell && words.iter().any(Word::unknown)) {
            let mut text = self.shell.values.clone();
            for word in &words[unknown.filter(|_| !shell).unwrap_or(0)..] {
                text = text + " " + &word.text + " " + &word.hidden;
            }
            self.spend(text.len());
            hidden |= mentions_form(&text);
        }
        if hidden {
            self.shell.doubt = Some(HIDDEN);
        }
    }

    /// Notes what a word such as `NAME=value` sets, and says whether it is one.
    fn assign(&mut self, word: &Word) -> bool {
        let Some((name, value)) = word.text.split_once('=') else {
            return false;
        };
        let whole = name
            .split('[')
            .next()
            .unwrap_or_default()
            .trim_end_matches('+');
        let valid = !whole.starts_with(|first: char| first.is_ascii_digit())
            && !whole.is_empty()
            && whole.chars().all(in_name);
        if valid {
            self.shell.values += &word.raw;
            self.shell.values.push(' ');
            let before = self
                .shell
                .variables
                .insert(whole.to_owned(), value.to_owned());
            if whole != name || before.is_some_and(|before| before != value) {
                self.shell.changed.insert(whole.to_owned());
            }
        }
        valid
    }

    fn nested_text(&mut self, text: &str, depth: usize) {
        self.spend(text.len());
        let chars: Vec<char> = text.chars().collect();
        Reader::new(self.shell, &chars).list(depth + 1, true, false);
    }

    fn blanks(&mut self) {
        while self.eat(' ') || self.eat('\t') {}
    }

    /// Reads what follows `<<`.
    fn delimiter(&mut self) -> Heredoc {
        let tabs = self.eat('-');
        self.blanks();
        let start = self.at;
        let mut quote = None;
        while let Some(next) = self.peek() {
            if quote == Some(next) {
                quote = None;
            } else if quote.is_none() && "'\"".contains(next) {
                quote = Some(next);
            } else if quote.is_none() && BREAKS.contains(next) {
                break;
            }
            self.at += 1;
        }
        let raw = &self.chars[start..self.at];
        let delimiter: String = raw
            .iter()
            .filter(|next| !"'\"\\".contains(**next))
            .collect();
        // `$[1<<2]` is a shift too.
        self.shell.unsure |= delimiter.contains(['[', ']', '$', '=']) || raw.ends_with(&['\\']);
        Heredoc {
            quoted: delimiter.chars().count() != raw.len(),
            delimiter,
            tabs,
        }
    }

    /// Reads past the body of a here-document. It is data, unless a shell on its line reads it.
    fn heredoc(&mut self, heredoc: &Heredoc, depth: usize, line: usize) {
        let start = self.at;
        let mut at = start;
        loop {
            // With no end in sight this was no here-document, but a shift in arithmetic.
            if at >= self.chars.len() {
                return;
            }
            let length = self.chars[at..].iter().position(|next| *next == '\n');
            let end = length.map_or(self.chars.len(), |length| at + length);
            self.spend(end - at + 1);
            let mut text: String = self.chars[at..end].iter().collect();
            if heredoc.tabs {
                text = text.trim_start_matches('\t').to_owned();
            }
            if text == heredoc.delimiter {
                self.at = end;
                break;
            }
            at = end + 1;
        }
        let body = &self.chars[start..at];
        self.spend(body.len());
        // A line that ends in a backslash goes on in the next, so the end may stand on two.
        self.shell.unsure |= !heredoc.quoted && body.windows(2).any(|pair| pair == ['\\', '\n']);
        let text = if heredoc.quoted {
            body.iter().collect()
        } else {
            Reader::new(self.shell, body).quoted(None, depth + 1).0
        };
        let line = line.min(self.shell.commands.len());
        let commands = &self.shell.commands[line..];
        let scanned: usize = commands.iter().map(|command| command.words.len()).sum();
        self.spend(scanned);
        if self.shell.commands[line..]
            .iter()
            .any(|command| text_it_runs(&command.words).is_some())
        {
            self.apart(|reader| reader.nested_text(&text, depth));
        }
    }

    /// Reads one word, which a variable may split into several.
    fn word(&mut self, words: &mut Vec<Word>, depth: usize) {
        let start = self.at;
        let outer = std::mem::take(&mut self.hidden);
        let mut text = String::new();
        let mut variable = false;
        let mut rewritten = false;
        while let Some(next) = self.peek() {
            if BREAKS.contains(next) {
                break;
            }
            self.at += 1;
            match next {
                '\\' => text.extend(self.next().filter(|escaped| *escaped != '\n')),
                '\'' => self.single(&mut text, false),
                '$' if self.eat('\'') => self.single(&mut text, true),
                '$' if self.peek() == Some('"') => {}
                '"' => {
                    let (inside, held) = self.quoted(Some('"'), depth + 1);
                    text.push_str(&inside);
                    variable |= held;
                }
                '$' => match self.expansion(depth, false) {
                    Expansion::Literal => text.push('$'),
                    Expansion::Unknown => text.push(UNKNOWN),
                    Expansion::Value(value) => {
                        variable = true;
                        rewritten |= value.contains(['*', '?', '[']);
                        let mut pieces = value.split(char::is_whitespace);
                        text.push_str(pieces.next().unwrap_or_default());
                        for piece in pieces {
                            let text = std::mem::replace(&mut text, piece.to_owned());
                            if !text.is_empty() {
                                words.push(Word {
                                    text,
                                    raw: String::new(),
                                    hidden: String::new(),
                                    variable,
                                    rewritten,
                                });
                            }
                        }
                    }
                },
                '`' => {
                    self.backquoted(depth, false);
                    text.push(UNKNOWN);
                }
                _ => {
                    rewritten |= "{}*?[".contains(next);
                    text.push(next);
                }
            }
        }
        let hidden = std::mem::replace(&mut self.hidden, outer);
        let descriptor = matches!(self.peek(), Some('<' | '>'))
            && !text.is_empty()
            && text.chars().all(|digit| digit.is_ascii_digit());
        if !descriptor && !(variable && text.is_empty()) {
            words.push(Word {
                text,
                raw: self.written(start).iter().collect(),
                hidden,
                variable,
                rewritten,
            });
        }
    }

    /// Reads up to the single quote that closes this one. With `escapes`, a backslash may stand for anything.
    fn single(&mut self, text: &mut String, escapes: bool) {
        loop {
            match self.next() {
                Some('\'') => return,
                Some('\\') if escapes => {
                    let digits = match self.next() {
                        Some('x' | '0'..='7') => 2,
                        Some('u') => 4,
                        Some('U') => 8,
                        _ => 0,
                    };
                    for _ in 0..digits {
                        if self.peek().is_some_and(|next| next.is_ascii_hexdigit()) {
                            self.next();
                        }
                    }
                    text.push(UNKNOWN);
                }
                Some(inside) => text.push(inside),
                None => {
                    self.shell.unsure = true;
                    return;
                }
            }
        }
    }

    /// Reads text in which only a dollar sign, a backquote and a backslash are special, up to what closes it. Says
    /// whether a variable is part of it.
    fn quoted(&mut self, close: Option<char>, depth: usize) -> (String, bool) {
        let mut text = String::new();
        let mut variable = false;
        if self.too_deep(depth) {
            return (text, variable);
        }
        loop {
            match self.next() {
                None => {
                    self.shell.unsure |= close.is_some();
                    break;
                }
                next if next == close => break,
                Some('\\') => match self.next() {
                    Some('\n') | None => {}
                    Some(escaped) => {
                        if !"\\\"$`}".contains(escaped) {
                            text.push('\\');
                        }
                        text.push(escaped);
                    }
                },
                Some('$') => match self.expansion(depth, close == Some('"')) {
                    Expansion::Literal => text.push('$'),
                    Expansion::Unknown => text.push(UNKNOWN),
                    Expansion::Value(value) => {
                        variable = true;
                        text.push_str(&value);
                    }
                },
                Some('`') => {
                    self.backquoted(depth, close == Some('"'));
                    text.push(UNKNOWN);
                }
                Some(next) => text.push(next),
            }
        }
        (text, variable)
    }

    /// Reads up to the brace that closes `${`. Which quotes count in here depends on the shell and on the operator.
    fn braces(&mut self, depth: usize, in_quotes: bool) {
        if self.too_deep(depth) {
            return;
        }
        let mut ignored = String::new();
        loop {
            match self.next() {
                Some('}') => return,
                Some('\\') => {
                    self.next();
                }
                Some('"') => {
                    self.shell.unsure = true;
                    self.quoted(Some('"'), depth + 1);
                }
                Some('\'') => {
                    self.shell.unsure = true;
                    if !in_quotes {
                        self.single(&mut ignored, false);
                    }
                }
                Some('$') => {
                    self.expansion(depth, in_quotes);
                }
                Some('`') => self.backquoted(depth, in_quotes),
                Some(_) => {}
                None => {
                    self.shell.unsure = true;
                    return;
                }
            }
        }
    }

    /// Reads what follows a dollar sign, and records the commands in it.
    fn expansion(&mut self, depth: usize, in_quotes: bool) -> Expansion {
        let start = self.at;
        let expansion = self.expanded(depth, in_quotes);
        if matches!(expansion, Expansion::Unknown) {
            let written = self.written(start);
            self.hidden.extend(written);
        }
        expansion
    }

    fn expanded(&mut self, depth: usize, in_quotes: bool) -> Expansion {
        match self.peek() {
            Some('(') => {
                self.at += 1;
                self.substitution(depth);
                Expansion::Unknown
            }
            Some('{') => {
                self.at += 1;
                let start = self.at;
                let name = self.name();
                if !name.is_empty() && self.eat('}') {
                    return self.value(&name);
                }
                self.braces(depth + 1, in_quotes);
                // What stands in here may be the value itself, or be given to the variable.
                let written = self.written(start);
                self.shell.values.extend(written);
                self.shell.values.push(' ');
                Expansion::Unknown
            }
            Some('=' | '~' | '^')
                if self
                    .chars
                    .get(self.at + 1)
                    .is_some_and(|next| in_name(*next)) =>
            {
                self.at += 1;
                let name = self.name();
                self.value(&name)
            }
            Some(next) if next == '_' || next.is_ascii_alphabetic() => {
                let name = self.name();
                self.value(&name)
            }
            Some(next) if next.is_ascii_digit() || "@*#?$!-".contains(next) => {
                self.at += 1;
                Expansion::Unknown
            }
            _ => Expansion::Literal,
        }
    }

    fn name(&mut self) -> String {
        let start = self.at;
        while self.peek().is_some_and(in_name) {
            self.at += 1;
        }
        self.chars[start..self.at].iter().collect()
    }

    fn value(&mut self, name: &str) -> Expansion {
        let known = self.shell.variables.get(name);
        let known = known.filter(|_| !self.shell.changed.contains(name));
        let Some(value) = known.cloned() else {
            return Expansion::Unknown;
        };
        self.spend(value.len());
        Expansion::Value(value)
    }

    fn backquoted(&mut self, depth: usize, in_quotes: bool) {
        let mut text = String::new();
        loop {
            match self.next() {
                Some('`') => break,
                Some('\\')
                    if matches!(self.peek(), Some('`' | '\\' | '$'))
                        || (in_quotes && self.peek() == Some('"')) =>
                {
                    text.extend(self.next());
                }
                Some(next) => text.push(next),
                None => {
                    self.shell.unsure = true;
                    break;
                }
            }
        }
        self.apart(|reader| reader.nested_text(&text, depth));
        self.hidden += &text;
    }
}

fn in_name(next: char) -> bool {
    next == '_' || next.is_ascii_alphanumeric()
}

fn joined(words: &[Word]) -> String {
    let texts: Vec<&str> = words.iter().map(|word| word.text.as_str()).collect();
    texts.join(" ")
}

/// Whether one of these programs is among the words.
fn runs(words: &[Word], programs: &[&str]) -> bool {
    let mut names = words.iter().map(Word::program);
    names.any(|name| programs.contains(&name.as_str()))
}

/// Whether a program before git or a shell runs it in another folder: `env -C`, `sudo -D`, a login with `sudo -i`, or
/// `find -execdir`.
fn changes_folder(words: &[Word]) -> bool {
    let mut wrapper = String::new();
    for word in words {
        let program = word.program();
        if program == "git" || SHELLS.contains(&program.as_str()) {
            return false;
        }
        let option = word.text.as_str();
        let short = |letters: &[char]| !option.starts_with("--") && option.contains(letters);
        let found = option.starts_with('-')
            && match wrapper.as_str() {
                "env" => short(&['C']) || option.starts_with("--c"),
                "sudo" => {
                    short(&['D', 'i']) || option.starts_with("--ch") || option.starts_with("--l")
                }
                "find" => ["-execdir", "-okdir"].contains(&option),
                _ => false,
            };
        if found {
            return true;
        }
        if ["env", "sudo", "find"].contains(&program.as_str()) {
            wrapper = program;
        }
    }
    false
}

/// Whether a word is an option of git that names another repository.
fn names_repository(word: &Word) -> bool {
    let name = word.text.split('=').next().unwrap_or_default();
    ["-C", "--git-dir", "--work-tree"].contains(&name)
}

/// The path in a word, when it is written out and the shell hands it on as it is. In zsh `=git` is git's path.
pub fn literal(word: &Word) -> Option<&str> {
    let plain = !word.unknown() && !word.variable && !word.text.starts_with(['~', '=']);
    plain.then_some(word.text.as_str())
}

/// Splits each text of `su` and `fish` off the option it is joined to, as in `-c'text'` and `--command='text'`.
fn split_texts(words: Vec<Word>) -> Vec<Word> {
    if !runs(&words, &["su", "fish"]) {
        return words;
    }
    let mut split = Vec::with_capacity(words.len());
    for mut word in words {
        if let Some(text) = joined_text(&word.text).map(str::to_owned) {
            split.push(Word {
                text: "-c".to_owned(),
                raw: String::new(),
                hidden: String::new(),
                variable: false,
                rewritten: false,
            });
            word.text = text;
        }
        split.push(word);
    }
    split
}

/// The text that is joined to the option before it. Only options that take no value may stand before the `c`.
fn joined_text(word: &str) -> Option<&str> {
    let long = word
        .strip_prefix("--command=")
        .or_else(|| word.strip_prefix("--session-command="));
    long.or_else(|| {
        let (before, text) = word.strip_prefix('-')?.split_once('c')?;
        let plain = before.chars().all(|letter| "filmnpPTN".contains(letter));
        (plain && !text.is_empty()).then_some(text)
    })
}

/// The words that hold the text a command runs, when it is one that runs text, and how it takes them.
fn text_it_runs(mut words: &[Word]) -> Option<(&[Word], Takes)> {
    let program = words.first()?.program();
    if PRINTERS.contains(&program.as_str()) {
        return None;
    }
    let mut found = None;
    let sources = ["source", "."].contains(&program.as_str());
    loop {
        let git = words.iter().position(|word| word.program() == "git");
        let of_git = git.and_then(|git| {
            let runs = |word: &Word| GIT_SHELLS.contains(&word.text.as_str());
            Some(git + words[git..].iter().position(runs)?)
        });
        // Behind another program, the word `git` may be a value, as in `sudo -u git sh`.
        let shell = words
            .iter()
            .position(|word| SHELLS.contains(&word.program().as_str()))
            .filter(|_| git != Some(0));
        let source = (sources && found.is_none()).then_some(0);
        let Some(runs) = of_git.into_iter().chain(shell).min().or(source) else {
            return found;
        };
        let git = of_git == Some(runs);
        let shell = words[runs].program();
        let rest = &words[runs + 1..];
        let given = match shell.as_str() {
            "su" | "fish" => rest.iter().position(takes_text).map(|at| at + 1),
            shell if TAKE_ONE.contains(&shell) => after_options(rest),
            _ => None,
        };
        if let Some(at) = given {
            let takes = if shell == "fish" {
                Takes::Each
            } else {
                Takes::First
            };
            return Some((&rest[at..], takes));
        }
        let options = rest
            .iter()
            .take_while(|word| word.text.starts_with('-') && !word.text.starts_with("--exec="))
            .count();
        found = Some((&rest[options..], Takes::Joined));
        // These may run the words after them as they are, so a shell among those takes its own text.
        let direct = git || shell == "watch" || TAKE_ONE.contains(&shell.as_str());
        if !direct {
            return found;
        }
        words = &rest[options..];
    }
}

/// Whether a word is the option of a shell that says a text follows.
fn takes_text(word: &Word) -> bool {
    let short = word.text.starts_with('-') && !word.text.starts_with("--");
    word.text == "--command" || (short && word.text.contains('c'))
}

/// Where the text stands after the options of a shell, when one of them says that a text follows.
fn after_options(words: &[Word]) -> Option<usize> {
    let mut at = 0;
    let mut text = false;
    while let Some(word) = words
        .get(at)
        .filter(|word| word.text.starts_with(['-', '+']))
    {
        text |= takes_text(word);
        let long = word.text.starts_with("--");
        // The next word is the value of these.
        let valued = ["--rcfile", "--init-file"].contains(&word.text.as_str())
            || (!long && word.text.contains(['o', 'O']));
        at += 1 + usize::from(valued);
        if ["-", "--"].contains(&word.text.as_str()) {
            break;
        }
    }
    text.then_some(at.min(words.len()))
}

/// Hides what `xargs` puts something else in the place of.
fn hide_replaced(words: &mut [Word]) {
    let mark = words.iter().enumerate().find_map(|(at, word)| {
        let options = word.text.strip_prefix('-')?;
        if let Some(long) = options.strip_prefix('-') {
            let mark = long.strip_prefix("replace")?.strip_prefix('=');
            return Some((at, mark.unwrap_or("{}").to_owned()));
        }
        let (_, mark) = options.split_once(['I', 'J', 'i'])?;
        match words.get(at + 1) {
            _ if !mark.is_empty() => Some((at, mark.to_owned())),
            Some(next) if !options.ends_with('i') => Some((at + 1, next.text.clone())),
            _ => Some((at, "{}".to_owned())),
        }
    });
    if let Some((at, mark)) = mark.filter(|(_, mark)| !mark.is_empty()) {
        for word in &mut words[at + 1..] {
            word.text = word.text.replace(&mark, "\0");
        }
    }
}

/// Whether a command that runs text takes it from its standard input, as far as its own words tell.
fn reads_input(words: &[Word], own: &[Word]) -> bool {
    let (before, _) = words.split_at(words.len() - own.len());
    let options = before.iter().rev();
    let mut options = options.take_while(|word| word.text.starts_with('-'));
    let given = own.iter().any(|word| word.text.starts_with("/dev/"));
    let program = before.iter().rfind(|word| !word.text.starts_with('-'));
    let program = program.map(Word::program).unwrap_or_default();
    let most = match program.as_str() {
        "sh" | "bash" | "dash" | "zsh" | "ksh" | "fish" => {
            if options
                .clone()
                .any(|word| !word.text.starts_with("--") && word.text.contains('c'))
            {
                return given || words[0].program() == "xargs";
            }
            // The word after an option may belong to it.
            usize::from(options.next().is_some())
        }
        "ssh" | "su" => 1,
        _ => return given || words[0].program() == "xargs",
    };
    given || own.len() <= most
}

fn escapes(text: &str) -> bool {
    let escape = |pair: &[u8]| pair[0] == b'\\' && b"xuU01234567".contains(&pair[1]);
    text.as_bytes().windows(2).any(escape)
}

/// Whether a text names git and what makes one of the listed forms, in any order.
fn mentions_form(text: &str) -> bool {
    // Quotes and backslashes may stand inside a name, and `\n` right before one.
    let bare = text.replace("\\n", " ").replace(['\'', '"', '\\'], "");
    names_form(text) || names_form(&bare)
}

fn names_form(text: &str) -> bool {
    // `git-reset` is a program too.
    let lower = text.to_ascii_lowercase().replace("git-", "git ");
    let split = |next: char| !in_name(next) && next != '-';
    let names = || lower.split(split);
    let has = |wanted: &str| names().any(|name| name.trim_start_matches('-') == wanted);
    let any = |wanted: &[&str]| wanted.iter().any(|wanted| has(wanted));
    let hard = || {
        names().any(|name| {
            name.trim_start_matches('-') == "hard" || (name.len() > 2 && "--hard".starts_with(name))
        })
    };
    let merge = || names().any(|name| name.len() > 2 && "--merge".starts_with(name));
    // `--discard-changes` holds an `i`.
    let forced = || names().any(|name| name.starts_with('-') && name.contains(['f', 'i']));
    let short = |letters: &[char]| {
        let mut names = text.split(split);
        names.any(|name| name.starts_with('-') && !name.starts_with("--") && name.contains(letters))
    };
    let pushed = ["force", "force-with-lease", "delete", "mirror", "prune"];
    has("git")
        && (any(&["checkout", "restore", "amend", "filter-branch", "filter-repo"])
            || (has("reset") && (hard() || merge() || has("keep")))
            || ((has("clean") || has("switch")) && forced())
            || (has("switch") && short(&['C']))
            || (has("branch") && (short(&['D', 'M', 'C', 'f']) || has("force")))
            || (has("stash") && any(&["drop", "clear"]))
            || (has("worktree") && (has("remove") || short(&['B'])))
            || (has("push") && (short(&['f', 'd']) || any(&pushed) || text.contains(" +") || text.contains(" :")))
            || (has("reflog") && any(&["expire", "delete", "drop"]))
            // `--prune` is an option of other commands too.
            || (has("gc") && has("prune"))
            || names().any(|name| name == "prune"))
}
