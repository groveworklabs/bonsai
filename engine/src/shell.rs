//! Reads a command string the way a shell would, as far as the guard needs: which simple commands it holds, and which
//! of them stand somewhere the guard cannot follow. Where the two readings of a command differ, this one keeps the
//! reading that finds more commands.

use std::collections::HashMap;

/// Stands in a word for text only the shell knows, such as a variable set elsewhere. No shell word can hold it.
pub const UNKNOWN: char = '\0';

/// How deep substitutions and nested shells are followed.
const DEEPEST: usize = 32;

/// What ends a word. `list` consumes every one of them.
const BREAKS: &str = " \t\r\n;&|()<>";
const KEYWORDS: [&str; 10] = [
    "if", "then", "elif", "else", "while", "until", "do", "!", "{", "time",
];
const DECLARES: [&str; 5] = ["export", "declare", "typeset", "local", "readonly"];
const MOVES: [&str; 3] = ["cd", "pushd", "popd"];
/// Programs that run the text they are given.
const SHELLS: [&str; 10] = [
    "eval", "sh", "bash", "dash", "zsh", "ksh", "fish", "su", "ssh", "watch",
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

pub struct Word {
    pub text: String,
    /// Some of it came out of a variable.
    pub variable: bool,
}

impl Word {
    /// The name of the program this word would run.
    pub fn program(&self) -> &str {
        self.text.rsplit('/').next().unwrap_or_default()
    }
}

pub struct Command {
    pub words: Vec<Word>,
    /// It stands in a substitution, or in text that another shell runs.
    pub nested: bool,
    /// A command before it changed the folder, or a variable names another repository.
    pub elsewhere: bool,
}

/// The simple commands in a text, in order, or nothing when it nests too deep to follow.
pub fn commands(text: &str) -> Option<Vec<Command>> {
    let mut shell = Shell::default();
    let chars: Vec<char> = text.chars().collect();
    Reader::new(&mut shell, &chars).list(0, false, false);
    (!shell.too_deep).then_some(shell.commands)
}

#[derive(Default)]
struct Shell {
    commands: Vec<Command>,
    /// What each variable holds, as far as this text says.
    variables: HashMap<String, String>,
    moved: bool,
    too_deep: bool,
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
}

impl<'a> Reader<'a> {
    fn new(shell: &'a mut Shell, chars: &'a [char]) -> Self {
        Self {
            shell,
            chars,
            at: 0,
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.at).copied()
    }

    fn next(&mut self) -> Option<char> {
        let next = self.peek();
        self.at += usize::from(next.is_some());
        next
    }

    fn eat(&mut self, wanted: char) -> bool {
        let found = self.peek() == Some(wanted);
        self.at += usize::from(found);
        found
    }

    /// Gives up on the whole text when it nests too deep.
    fn too_deep(&mut self, depth: usize) -> bool {
        if depth > DEEPEST {
            self.shell.too_deep = true;
            self.at = self.chars.len();
        }
        self.shell.too_deep
    }

    /// Reads commands to the end of the text, or to the `)` that closes a substitution.
    fn list(&mut self, depth: usize, nested: bool, closes: bool) {
        if self.too_deep(depth) {
            return;
        }
        let mut words = Vec::new();
        let mut heredocs = Vec::new();
        let mut open = 0_usize;
        // Where the commands of this line, and of this pipeline, start.
        let mut line = self.shell.commands.len();
        let mut pipeline = line;
        while let Some(next) = self.next() {
            match next {
                ' ' | '\t' | '\r' => {}
                '\\' if self.eat('\n') => {}
                '#' => {
                    while self.peek().is_some_and(|next| next != '\n') {
                        self.at += 1;
                    }
                }
                '|' if self.peek() != Some('|') => {
                    self.eat('&');
                    self.end(&mut words, depth, nested, pipeline);
                }
                '\n' | ';' | '&' | '|' | '(' | ')' => {
                    self.end(&mut words, depth, nested, pipeline);
                    pipeline = self.shell.commands.len();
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
                    self.list(depth + 1, true, true);
                    words.push(Word {
                        text: UNKNOWN.into(),
                        variable: false,
                    });
                }
                '<' if self.eat('<') => {
                    // The text after `<<<` is kept as a word, because a shell may be what reads it.
                    if !self.eat('<') {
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
        self.end(&mut words, depth, nested, pipeline);
    }

    /// Records the command that these words make, and follows the text it runs when it is a shell.
    fn end(&mut self, words: &mut Vec<Word>, depth: usize, nested: bool, pipeline: usize) {
        let mut words = std::mem::take(words).into_iter().peekable();
        while words
            .next_if(|word| KEYWORDS.contains(&word.text.as_str()))
            .is_some()
        {}
        while words.next_if(|word| self.assign(word)).is_some() {}
        let words: Vec<Word> = words.collect();
        let Some(program) = words.first().map(Word::program) else {
            return;
        };
        if DECLARES.contains(&program) {
            for word in &words {
                self.assign(word);
            }
        }
        // What a substitution or a nested shell does to the folder ends with it.
        self.shell.moved |= !nested && MOVES.contains(&program);

        let mut texts = Vec::new();
        if let Some(own) = text_it_runs(&words) {
            let piped = &self.shell.commands[pipeline.min(self.shell.commands.len())..];
            texts.extend(
                piped
                    .iter()
                    .filter(|command| !command.nested)
                    .map(|command| joined(&command.words[1..])),
            );
            texts.push(joined(own));
        }
        let elsewhere = self.shell.moved
            || REPOSITORY_VARIABLES
                .iter()
                .any(|name| self.shell.variables.contains_key(*name));
        self.shell.commands.push(Command {
            words,
            nested,
            elsewhere,
        });
        for text in texts {
            self.nested_text(&text, depth);
        }
    }

    /// Notes what a word such as `NAME=value` sets, and says whether it is one.
    fn assign(&mut self, word: &Word) -> bool {
        let Some((name, value)) = word.text.split_once('=') else {
            return false;
        };
        let (name, before) = match name.strip_suffix('+') {
            Some(name) => (name, self.shell.variables.get(name).cloned()),
            None => (name, None),
        };
        let valid = !name.starts_with(|first: char| first.is_ascii_digit())
            && !name.is_empty()
            && name.chars().all(in_name);
        if valid {
            let value = before.unwrap_or_default() + value;
            self.shell.variables.insert(name.to_owned(), value);
        }
        valid
    }

    fn nested_text(&mut self, text: &str, depth: usize) {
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
        while self.peek().is_some_and(|next| !BREAKS.contains(next)) {
            self.at += 1;
        }
        let raw = &self.chars[start..self.at];
        let delimiter: String = raw
            .iter()
            .filter(|next| !"'\"\\".contains(**next))
            .collect();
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
        let text = if heredoc.quoted {
            body.iter().collect()
        } else {
            Reader::new(self.shell, body).quoted(None, depth + 1).0
        };
        if self.shell.commands[line.min(self.shell.commands.len())..]
            .iter()
            .any(|command| text_it_runs(&command.words).is_some())
        {
            self.nested_text(&text, depth);
        }
    }

    /// Reads one word, which a variable may split into several.
    fn word(&mut self, words: &mut Vec<Word>, depth: usize) {
        let mut text = String::new();
        let mut variable = false;
        while let Some(next) = self.peek() {
            if BREAKS.contains(next) {
                break;
            }
            self.at += 1;
            match next {
                '\\' => text.extend(self.next().filter(|escaped| *escaped != '\n')),
                '\'' => {
                    while let Some(inside) = self.next().filter(|inside| *inside != '\'') {
                        text.push(inside);
                    }
                }
                '$' if self.eat('\'') => {
                    while let Some(inside) = self.next().filter(|inside| *inside != '\'') {
                        text.extend(if inside == '\\' {
                            self.next()
                        } else {
                            Some(inside)
                        });
                    }
                }
                '$' if self.peek() == Some('"') => {}
                '"' => {
                    let (inside, held) = self.quoted(Some('"'), depth + 1);
                    text.push_str(&inside);
                    variable |= held;
                }
                '$' => match self.expansion(depth) {
                    Expansion::Literal => text.push('$'),
                    Expansion::Unknown => text.push(UNKNOWN),
                    Expansion::Value(value) => {
                        variable = true;
                        let mut pieces = value.split(char::is_whitespace);
                        text.push_str(pieces.next().unwrap_or_default());
                        for piece in pieces {
                            let text = std::mem::replace(&mut text, piece.to_owned());
                            if !text.is_empty() {
                                words.push(Word { text, variable });
                            }
                        }
                    }
                },
                '`' => {
                    self.backquoted(depth);
                    text.push(UNKNOWN);
                }
                _ => text.push(next),
            }
        }
        let descriptor = matches!(self.peek(), Some('<' | '>'))
            && !text.is_empty()
            && text.chars().all(|digit| digit.is_ascii_digit());
        if !descriptor && !(variable && text.is_empty()) {
            words.push(Word { text, variable });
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
        while let Some(next) = self.next().filter(|next| Some(*next) != close) {
            match next {
                '\\' => match self.next() {
                    Some('\n') | None => {}
                    Some(escaped) => {
                        if !"\\\"$`}".contains(escaped) {
                            text.push('\\');
                        }
                        text.push(escaped);
                    }
                },
                '$' => match self.expansion(depth) {
                    Expansion::Literal => text.push('$'),
                    Expansion::Unknown => text.push(UNKNOWN),
                    Expansion::Value(value) => {
                        variable = true;
                        text.push_str(&value);
                    }
                },
                '`' => {
                    self.backquoted(depth);
                    text.push(UNKNOWN);
                }
                _ => text.push(next),
            }
        }
        (text, variable)
    }

    /// Reads what follows a dollar sign, and records the commands in it.
    fn expansion(&mut self, depth: usize) -> Expansion {
        match self.peek() {
            Some('(') => {
                self.at += 1;
                self.list(depth + 1, true, true);
                Expansion::Unknown
            }
            Some('{') => {
                self.at += 1;
                let name = self.name();
                if !name.is_empty() && self.eat('}') {
                    return self.value(&name);
                }
                self.quoted(Some('}'), depth + 1);
                Expansion::Unknown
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

    fn value(&self, name: &str) -> Expansion {
        match self.shell.variables.get(name) {
            Some(value) => Expansion::Value(value.clone()),
            None => Expansion::Unknown,
        }
    }

    fn backquoted(&mut self, depth: usize) {
        let mut text = String::new();
        while let Some(next) = self.next().filter(|next| *next != '`') {
            match next {
                '\\' if matches!(self.peek(), Some('`' | '\\' | '$')) => text.extend(self.next()),
                _ => text.push(next),
            }
        }
        self.nested_text(&text, depth);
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
    if PRINTERS.contains(&program) {
        return None;
    }
    let runs = if program == "git" {
        words
            .iter()
            .position(|word| GIT_SHELLS.contains(&word.text.as_str()))
    } else {
        words
            .iter()
            .position(|word| SHELLS.contains(&word.program()))
    }?;
    let rest = &words[runs + 1..];
    let options = rest
        .iter()
        .take_while(|word| word.text.starts_with('-'))
        .count();
    Some(&rest[options..])
}
