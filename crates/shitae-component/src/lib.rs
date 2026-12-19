//! `#[shitae_component::component]` marks a function a Shitae document may place as a Rust
//! component:
//!
//! ```ignore
//! #[shitae_component::component]
//! pub fn option_row(label: SharedString, recommended: bool, selected: bool) -> impl IntoElement
//! ```
//!
//! The attribute changes nothing in the compiled code. `shitae-launch` finds it by reading
//! the source, and writes the adapter that turns a document's arguments into this call; the
//! arguments may be `SharedString`, `String`, `bool` or `i64`, the types the expression
//! language has. Keeping it a no-op means a project pays no dependency for it beyond this
//! crate, which itself depends on nothing.

use proc_macro::TokenStream;

#[proc_macro_attribute]
pub fn component(_arguments: TokenStream, item: TokenStream) -> TokenStream {
    item
}
