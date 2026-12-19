//! The outline of a RON text: its items (fields, list elements), where each one starts and
//! ends, and its comments. The `ron` crate exposes no tokens, and only positions are needed
//! here, so this reads brackets, strings and comments and leaves validation to `ron`.

/// Where a comment stands relative to its item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Place {
    /// On the lines before it.
    Above,
    /// After it, on the line it ends on.
    Beside,
    /// After its last child, before its closing bracket.
    Inside,
}

#[derive(Debug)]
pub(crate) struct Comment {
    pub text: String,
    /// `None` for a comment after the whole document.
    pub item: Option<usize>,
    pub place: Place,
}

/// A field (`key: value`) or a list element (`value`).
#[derive(Debug, Default)]
pub(crate) struct Item {
    pub parent: Option<usize>,
    pub key: Option<String>,
    /// The value's first token; empty when it opens with a bracket.
    pub head: String,
    pub children: Vec<usize>,
    pub start: usize,
    pub end: usize,
}

#[derive(Debug, Default)]
pub(crate) struct Outline {
    pub items: Vec<Item>,
    pub comments: Vec<Comment>,
}

impl Outline {
    pub fn read(text: &str) -> Outline {
        let mut reader = Reader {
            text,
            at: 0,
            outline: Outline::default(),
        };
        reader.group(None);
        reader.outline
    }

    /// The value of `item`'s own field `key`, as written.
    pub fn field(&self, item: usize, key: &str) -> Option<&str> {
        self.items[item]
            .children
            .iter()
            .map(|child| &self.items[*child])
            .find(|child| child.key.as_deref() == Some(key))
            .map(|child| child.head.as_str())
    }
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
    outline: Outline,
}

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    /// The next character that is not white space, without passing it.
    fn peek(&mut self) -> Option<char> {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start().len();
        self.rest().chars().next()
    }

    fn comment(&mut self) -> Option<&'a str> {
        let rest = self.rest();
        let length = if rest.starts_with("//") {
            rest.find('\n').unwrap_or(rest.len())
        } else if rest.starts_with("/*") {
            block_comment_length(rest)
        } else {
            return None;
        };
        self.at += length;
        Some(rest[..length].trim_end())
    }

    fn keep(&mut self, text: &str, item: Option<usize>, place: Place) {
        self.outline.comments.push(Comment {
            text: text.to_owned(),
            item,
            place,
        });
    }

    fn same_line(&self, from: usize, to: usize) -> bool {
        !self.text[from..to].contains('\n')
    }

    /// Reads items up to the closing bracket (left for the caller) or the end of the text.
    fn group(&mut self, parent: Option<usize>) {
        let mut waiting: Vec<&str> = Vec::new();
        let mut last: Option<usize> = None;
        while let Some(next) = self.peek() {
            let start = self.at;
            if let Some(text) = self.comment() {
                match last {
                    Some(item) if self.same_line(self.outline.items[item].end, start) => {
                        self.keep(text, last, Place::Beside);
                    }
                    _ => waiting.push(text),
                }
                continue;
            }
            match next {
                ')' | ']' | '}' => break,
                ',' => self.at += 1,
                // `#![enable(…)]`, only allowed before the document.
                '#' => self.at += self.rest().find(']').map_or(1, |end| end + 1),
                _ => {
                    let item = self.outline.items.len();
                    self.outline.items.push(Item {
                        parent,
                        start,
                        end: start,
                        ..Item::default()
                    });
                    if let Some(parent) = parent {
                        self.outline.items[parent].children.push(item);
                    }
                    for text in waiting.drain(..) {
                        self.keep(text, Some(item), Place::Above);
                    }
                    self.item(item);
                    last = Some(item);
                }
            }
        }
        for text in waiting {
            self.keep(text, parent, Place::Inside);
        }
    }

    fn item(&mut self, item: usize) {
        let mut has_value = false;
        while let Some(next) = self.peek() {
            let start = self.at;
            if let Some(text) = self.comment() {
                let beside = self.same_line(self.outline.items[item].end, start);
                if has_value && !beside {
                    // Below a finished value with no comma after it: the group places it.
                    self.at = start;
                    break;
                }
                let place = if beside { Place::Beside } else { Place::Above };
                self.keep(text, Some(item), place);
                continue;
            }
            match next {
                ',' | ')' | ']' | '}' => break,
                '(' | '[' | '{' => {
                    self.at += 1;
                    self.group(Some(item));
                    has_value = true;
                    if self.peek().is_some() {
                        self.at += 1;
                    }
                }
                ':' => {
                    self.at += 1;
                    let key = std::mem::take(&mut self.outline.items[item].head);
                    self.outline.items[item].key = Some(key);
                    has_value = false;
                }
                _ => {
                    let length = token_length(self.rest());
                    let token = &self.rest()[..length];
                    self.at += length;
                    has_value = true;
                    let entry = &mut self.outline.items[item];
                    if entry.head.is_empty() && entry.children.is_empty() {
                        entry.head = token.to_owned();
                    }
                }
            }
            self.outline.items[item].end = self.at;
        }
    }
}

/// RON block comments nest.
fn block_comment_length(text: &str) -> usize {
    let mut depth = 0usize;
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        if rest.starts_with("/*") {
            depth += 1;
            at += 2;
        } else if rest.starts_with("*/") {
            depth -= 1;
            at += 2;
            if depth == 0 {
                return at;
            }
        } else {
            at += rest.chars().next().map_or(1, char::len_utf8);
        }
    }
    text.len()
}

/// The length of the string, character, number or name `text` starts with; at least one
/// character, so the reader always advances.
fn token_length(text: &str) -> usize {
    let prefix = text.len() - text.trim_start_matches(['b', 'r']).len();
    let quoted = &text[prefix..];
    let hashes = quoted.len() - quoted.trim_start_matches('#').len();
    if text[..prefix].contains('r') && quoted[hashes..].starts_with('"') {
        let close = format!("\"{}", "#".repeat(hashes));
        let body = prefix + hashes + 1;
        return text[body..]
            .find(&close)
            .map_or(text.len(), |end| body + end + close.len());
    }
    if let Some(quote) = quoted.chars().next().filter(|c| matches!(c, '"' | '\'')) {
        let mut escaped = false;
        for (index, character) in quoted.char_indices().skip(1) {
            match character {
                _ if escaped => escaped = false,
                '\\' => escaped = true,
                _ if character == quote => return prefix + index + 1,
                _ => {}
            }
        }
        return text.len();
    }
    let end = text
        .find(|c: char| c.is_whitespace() || "()[]{},:\"'/".contains(c))
        .unwrap_or(text.len());
    end.max(text.chars().next().map_or(1, char::len_utf8))
}
