//! The Shitae document model. No GPUI here: this crate is what both the canvas (through
//! `shitae-render`) and, later, the code generator read.

pub mod candidates;
pub mod check;
pub mod comments;
pub mod edit;
pub mod expr;
pub mod fixtures;
pub mod model;
pub mod recovery;
mod ron_outline;
pub mod style;
pub mod typed_text;
pub mod value;

pub use candidates::{BindingRole, argument_role, binding_candidates, unused_props};
pub use check::{Diagnostic, check_document};
pub use edit::{EditCommand, EditError, EditHistory, apply_command};
pub use fixtures::{Fixture, FixtureError, FixtureSet};
pub use model::{Content, DocError, Document, FORMAT_VERSION, Kind, Node, Repeat, Variant};
pub use style::StyleOp;
pub use value::{PropDecl, PropType, Value};
