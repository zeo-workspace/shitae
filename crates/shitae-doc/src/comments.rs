//! Carrying the comments of a RON file into its next printed version.
//!
//! serde drops comments, so a save prints none. `carry_comments` takes them from the text as
//! it was read and puts each one back beside the item it described. An item is addressed by
//! the nearest node `id` plus the field names and labels below it, so a comment follows its
//! node through a move. If the item is gone, the comment climbs to the closest item around it
//! that is left; only deleting a node deletes the comments inside it.

use std::collections::HashMap;

use crate::ron_outline::{Outline, Place};

/// One step from an item to the item inside it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Step {
    /// A node, wherever it sits in the document. Always the first step of an address.
    Node(String),
    Field(String),
    /// The nth element with this label among its siblings.
    Element(String, usize),
}

type Address = Vec<Step>;

/// `printed` with the comments of `source` put back; `printed` itself if there are none.
pub fn carry_comments(source: &str, printed: &str) -> String {
    let old = Outline::read(source);
    if old.comments.is_empty() {
        return printed.to_owned();
    }
    let new = Outline::read(printed);
    let old_addresses = addresses(&old);
    let new_items: HashMap<Address, usize> = addresses(&new)
        .into_iter()
        .enumerate()
        .map(|(item, address)| (address, item))
        .collect();

    let lines: Vec<&str> = printed.lines().collect();
    let line_of = |offset: usize| printed[..offset].matches('\n').count();
    let mut above: Vec<Vec<&str>> = vec![Vec::new(); lines.len()];
    let mut beside: Vec<Vec<&str>> = vec![Vec::new(); lines.len()];
    let mut tail: Vec<&str> = Vec::new();

    for comment in &old.comments {
        let Some(owner) = comment.item else {
            tail.push(&comment.text);
            continue;
        };
        let Some((item, exact)) = closest(&old_addresses[owner], &new_items) else {
            continue;
        };
        let item = &new.items[item];
        let (first, last) = (line_of(item.start), line_of(item.end.saturating_sub(1)));
        let multiline = comment.text.contains('\n');
        match comment.place {
            Place::Beside if exact && first == last && !multiline => {
                beside[first].push(&comment.text);
            }
            Place::Inside if exact && first != last => above[last].push(&comment.text),
            _ => above[first].push(&comment.text),
        }
    }

    let mut out = String::with_capacity(printed.len() + source.len() / 4);
    for (index, line) in lines.iter().enumerate() {
        // A comment before a closing bracket belongs with the items, one level in.
        let closes = line.trim_start().starts_with([')', ']', '}']);
        let indent = &line[..line.len() - line.trim_start().len()];
        for text in &above[index] {
            out.push_str(indent);
            out.push_str(if closes { "    " } else { "" });
            out.push_str(text);
            out.push('\n');
        }
        out.push_str(line);
        for text in &beside[index] {
            out.push(' ');
            out.push_str(text);
        }
        out.push('\n');
    }
    for text in tail {
        out.push_str(text);
        out.push('\n');
    }
    out
}

/// The item at `address`, or the closest one around it, and whether it is the item itself.
/// `None` when the node the address starts from was deleted.
fn closest(address: &[Step], items: &HashMap<Address, usize>) -> Option<(usize, bool)> {
    for length in (0..=address.len()).rev() {
        if length == 0 && matches!(address.first(), Some(Step::Node(_))) {
            return None;
        }
        if let Some(item) = items.get(&address[..length]) {
            return Some((*item, length == address.len()));
        }
    }
    None
}

/// The address of every item, in the outline's order (a parent comes before its children).
fn addresses(outline: &Outline) -> Vec<Address> {
    let mut id_uses: HashMap<&str, usize> = HashMap::new();
    let ids: Vec<Option<&str>> = (0..outline.items.len())
        .map(|item| outline.field(item, "id"))
        .collect();
    for id in ids.iter().flatten() {
        *id_uses.entry(id).or_default() += 1;
    }
    let mut seen: HashMap<(Option<usize>, &str), usize> = HashMap::new();
    let mut out: Vec<Address> = Vec::with_capacity(outline.items.len());
    for (index, item) in outline.items.iter().enumerate() {
        // Fixture data may repeat an `id`; only a unique one names a node.
        if let Some(id) = ids[index]
            && id_uses.get(id) == Some(&1)
        {
            out.push(vec![Step::Node(id.to_owned())]);
            continue;
        }
        let Some(parent) = item.parent else {
            out.push(Vec::new());
            continue;
        };
        let step = match &item.key {
            Some(key) => Step::Field(key.clone()),
            None => {
                let label = ["name", "when"]
                    .iter()
                    .find_map(|key| outline.field(index, key))
                    .unwrap_or(&item.head);
                let nth = seen.entry((item.parent, label)).or_default();
                *nth += 1;
                Step::Element(label.to_owned(), *nth)
            }
        };
        let mut address = out[parent].clone();
        address.push(step);
        out.push(address);
    }
    out
}
