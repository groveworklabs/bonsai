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
    rewritten: bool,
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

    /// The word as an argument: only unknown text when it may be an option the reader cannot name.
    pub fn argument(&self) -> &str {
        let option = self.text.starts_with(['-', '{']);
        if option && self.unknown() {
            "\0"
        } else {
            &self.text
        }
    }
}

pub struct Command {
    pub words: Vec<Word>,
    /// It stands in a substitution, or in text that another shell runs.
    pub nested: bool,
    /// A command before it changed the folder, or a variable names another repository.
    pub elsewhere: bool,
    /// A variable may lead git to other settings.
    pub settings: bool,
}

pub struct Reading {
    pub commands: Vec<Command>,
    /// Why the reading may have missed a command that the text holds.
    pub doubt: Option<&'static str>,
}

/// The simple commands in a text, in order, or nothing when it takes too long to follow.
pub fn read(text: &str) -> Option<Reading> {
    let chars: Vec<char> = text.chars().collect();
    let mut shell = Shell::default();
    Reader::new(&mut shell, &chars).list(0, false, false);
    if shell.variables.contains_key("IFS") {
        shell.changed.extend(shell.variables.into_keys());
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
    // Whatever prints may turn an escape into any letter.
    if shell.fed && (mentions_form(text) || escapes(text)) {
        shell.doubt = Some("a shell in it reads commands from another part of it");
    }
    if shell.unsure && mentions_form(text) {
        shell.doubt = Some("it cannot be sure where a quote or a substitution in the command ends");
    }
    (!shell.lost).then_some(Reading {
        commands: shell.commands,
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
    moved: bool,
    /// Some of the text may have been read as data that is not.
    unsure: bool,
    /// A shell reads commands from its standard input.
    fed: bool,
    doubt: Option<&'static str>,
    steps: usize,
    /// It nests too deep, or takes too many steps.
    lost: bool,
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
        let mut open = 0_usize;
        let mut arithmetic = false;
        // Where the commands of this line start.
        let mut line = self.shell.commands.len();
        while let Some(next) = self.next() {
            match next {
                ' ' | '\t' => {}
                '\\' if self.eat('\n') => {}
                '#' => {
                    // In parentheses, or right after one, it may be part of a pattern of zsh.
                    self.shell.unsure |=
                        open > 0 || (self.at > 1 && self.chars[self.at - 2] == ')');
                    while self.peek().is_some_and(|next| next != '\n') {
                        self.at += 1;
                    }
                }
                '\n' | ';' | '&' | '|' | '(' | ')' => {
                    if next == '(' {
                        arithmetic |= self.peek() == Some('(');
                        self.array(&words);
                    }
                    // The `)` of its patterns may be read as the end of the substitution.
                    self.shell.unsure |=
                        closes && words.iter().any(|word: &Word| word.text == "case");
                    self.end(&mut words, depth, nested);
                    match next {
                        '\n' => {
                            for heredoc in heredocs.drain(..) {
                                self.heredoc(&heredoc, depth, line);
                            }
                            line = self.shell.commands.len();
                        }
                        '(' => open += 1,
                        ')' if closes && open == 0 => return,
                        ')' => open = open.saturating_sub(1),
                        _ => {}
                    }
                }
                '<' | '>' if self.eat('(') => {
                    let start = self.at;
                    self.list(depth + 1, true, true);
                    words.push(Word {
                        text: UNKNOWN.into(),
                        raw: String::new(),
                        hidden: self.written(start).iter().collect(),
                        variable: false,
                        rewritten: false,
                    });
                    // What is joined to it belongs to the word, a `#` included.
                    self.word(&mut Vec::new(), depth);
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
                }
                '<' | '>' => {
                    while matches!(self.peek(), Some('>' | '&' | '|')) {
                        self.at += 1;
                    }
                    self.blanks();
                    self.word(&mut Vec::new(), depth);
                }
                _ => {
                    self.at -= 1;
                    self.word(&mut words, depth);
                }
            }
        }
        self.shell.unsure |= closes;
        self.end(&mut words, depth, nested);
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
        while words
            .next_if(|word| KEYWORDS.contains(&word.text.as_str()))
            .is_some()
        {}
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
        // What a substitution or a nested shell does to the folder ends with it.
        self.shell.moved |= !nested && MOVES.contains(&program);

        let own = text_it_runs(&words);
        self.shell.fed |= own.is_some_and(|own| reads_input(&words, own));
        let text = own.map(|own| joined(own).replace("--exec=", ""));
        self.doubt(&words, text.is_some());
        let set = |names: &[&str]| {
            let variables = &self.shell.variables;
            names.iter().any(|name| variables.contains_key(*name))
        };
        let elsewhere = self.shell.moved || set(&REPOSITORY_VARIABLES);
        let mut variables = self.shell.variables.keys();
        let settings = set(&HOMES) || variables.any(|name| name.starts_with("GIT_CONFIG"));
        self.shell.commands.push(Command {
            words,
            nested,
            elsewhere,
            settings,
        });
        if let Some(text) = text {
            self.nested_text(&text, depth);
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
            self.nested_text(&text, depth);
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
                self.list(depth + 1, true, true);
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
        self.nested_text(&text, depth);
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

/// The words that hold the text a command runs, when it is one that runs text.
fn text_it_runs(words: &[Word]) -> Option<&[Word]> {
    let program = words.first()?.program();
    if PRINTERS.contains(&program.as_str()) {
        return None;
    }
    let runs = if program == "git" {
        words
            .iter()
            .position(|word| GIT_SHELLS.contains(&word.text.as_str()))
    } else {
        words
            .iter()
            .position(|word| SHELLS.contains(&word.program().as_str()))
            .or_else(|| ["source", "."].contains(&program.as_str()).then_some(0))
    }?;
    let rest = &words[runs + 1..];
    let options = rest
        .iter()
        .take_while(|word| word.text.starts_with('-') && !word.text.starts_with("--exec="))
        .count();
    Some(&rest[options..])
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
    let text = text.to_ascii_lowercase().replace("git-", "git ");
    let names = || text.split(|next: char| !in_name(next) && next != '-');
    let has = |wanted: &str| names().any(|name| name.trim_start_matches('-') == wanted);
    let hard = || {
        names().any(|name| {
            name.trim_start_matches('-') == "hard" || (name.len() > 2 && "--hard".starts_with(name))
        })
    };
    let forced = || names().any(|name| name.starts_with('-') && name.contains(['f', 'i']));
    has("git") && (has("checkout") || (has("reset") && hard()) || (has("clean") && forced()))
}
