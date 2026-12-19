//! Where a drop or an insert lands. Flex decides positions, so a drop is a reorder or a
//! reparent (docs/ARCHITECTURE.md, "Drag-and-drop works with flex"): onto a container it
//! goes inside, last; onto anything else it goes right after; onto the strip above a layer
//! it goes right before; onto the strip closing a container's children, right after it.

use shitae_doc::edit::{fresh_id, parent_of};
use shitae_doc::{Document, EditCommand, Kind, Node};
use shitae_render::DragPayload;

fn is_container(kind: &Kind) -> bool {
    matches!(kind, Kind::Div | Kind::Row | Kind::Column)
}

/// Where, relative to the target node, a drop goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropAt {
    Before,
    /// Inside when the target is a container, after it otherwise.
    Onto,
    After,
}

/// The parent and index a node dropped on `target` goes to; `None` beside the root.
pub fn drop_place(document: &Document, target: &str, at: DropAt) -> Option<(String, usize)> {
    let node = document
        .nodes()
        .into_iter()
        .find(|node| node.id == target)?;
    if at == DropAt::Onto && is_container(&node.kind) {
        return Some((node.id.clone(), node.children.len()));
    }
    let (parent, index) = parent_of(document, target)?;
    Some((
        parent,
        if at == DropAt::Before {
            index
        } else {
            index + 1
        },
    ))
}

/// A new empty node of `kind`, with an id the document does not use yet.
pub fn new_node(document: &Document, label: &str, kind: Kind) -> Node {
    let prefix = label.to_lowercase();
    Node {
        id: fresh_id(document, &prefix),
        name: prefix,
        kind,
        style: Vec::new(),
        variants: Vec::new(),
        hover: Vec::new(),
        when: None,
        repeat: None,
        children: Vec::new(),
    }
}

/// The command a drop makes, or `None` when it would do nothing (a node onto itself).
pub fn drop_command(
    document: &Document,
    payload: &DragPayload,
    target: &str,
    at: DropAt,
) -> Result<Option<EditCommand>, String> {
    let (parent, index) = drop_place(document, target, at)
        .ok_or_else(|| "nothing can go beside the root".to_owned())?;
    Ok(match payload {
        DragPayload::Node(id) if id == target => None,
        DragPayload::Node(id) => {
            // `Move` detaches first: a later sibling's index drops by one once it is out.
            let index = match parent_of(document, id) {
                Some((from, at)) if from == parent && at < index => index - 1,
                _ => index,
            };
            Some(EditCommand::Move {
                node: id.clone(),
                parent,
                index,
            })
        }
        DragPayload::Insert { label, kind } => Some(EditCommand::Insert {
            parent,
            index,
            node: new_node(document, label, kind.clone()),
        }),
    })
}

#[cfg(test)]
mod tests {
    use shitae_doc::{Content, Document, EditCommand, Kind, apply_command};
    use shitae_render::DragPayload;

    use super::{DropAt, drop_command};

    fn question_card() -> Result<Document, Box<dyn std::error::Error>> {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../examples/question_card.shitae"
        );
        Ok(Document::from_ron(&std::fs::read_to_string(path)?)?)
    }

    fn children(document: &Document, id: &str) -> Vec<String> {
        document
            .nodes()
            .into_iter()
            .find(|node| node.id == id)
            .map(|node| node.children.iter().map(|child| child.id.clone()).collect())
            .unwrap_or_default()
    }

    fn dropped(
        document: &Document,
        payload: DragPayload,
        target: &str,
        at: DropAt,
    ) -> Result<Document, Box<dyn std::error::Error>> {
        let command = drop_command(document, &payload, target, at)?.ok_or("no command")?;
        Ok(apply_command(document, &command)?)
    }

    #[test]
    fn drops_go_inside_after_or_before() -> Result<(), Box<dyn std::error::Error>> {
        let document = question_card()?;
        let skip = || DragPayload::Node("qc-skip".to_owned());
        // Onto a container: inside, last.
        let inside = dropped(&document, skip(), "qc-answer-button", DropAt::Onto)?;
        assert_eq!(
            children(&inside, "qc-answer-button"),
            ["qc-answer-button-label", "qc-skip"]
        );
        // After a container: its next sibling. The skip button was before it, so the index
        // shifts once it is detached; the footer must read answer, skip.
        let after = dropped(&document, skip(), "qc-answer-button", DropAt::After)?;
        assert_eq!(
            children(&after, "qc-footer"),
            ["qc-answer-button", "qc-skip"]
        );
        // Before: back to the front.
        let before = dropped(&after, skip(), "qc-answer-button", DropAt::Before)?;
        assert_eq!(
            children(&before, "qc-footer"),
            ["qc-skip", "qc-answer-button"]
        );
        // Onto a text node: after it, never inside.
        let text = dropped(&document, skip(), "qc-title", DropAt::Onto)?;
        let root = children(&text, "qc-root");
        let title = root.iter().position(|id| id == "qc-title").ok_or("title")?;
        assert_eq!(root.get(title + 1).map(String::as_str), Some("qc-skip"));
        Ok(())
    }

    #[test]
    fn a_node_onto_itself_does_nothing_and_the_root_has_no_siblings()
    -> Result<(), Box<dyn std::error::Error>> {
        let document = question_card()?;
        let itself = DragPayload::Node("qc-skip".to_owned());
        assert_eq!(
            drop_command(&document, &itself, "qc-skip", DropAt::Onto)?,
            None
        );
        assert!(drop_command(&document, &itself, "qc-root", DropAt::Before).is_err());
        Ok(())
    }

    #[test]
    fn an_insert_gets_a_fresh_id() -> Result<(), Box<dyn std::error::Error>> {
        let document = question_card()?;
        let payload = DragPayload::Insert {
            label: "Text".to_owned(),
            kind: Kind::Text(Content::Literal("Text".to_owned())),
        };
        let Some(EditCommand::Insert { node, parent, .. }) =
            drop_command(&document, &payload, "qc-footer", DropAt::Onto)?
        else {
            return Err("expected an insert".into());
        };
        assert_eq!((node.id.as_str(), parent.as_str()), ("text-1", "qc-footer"));
        Ok(())
    }
}
