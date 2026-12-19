//! Where each scrolling node of the canvas is scrolled to, kept between frames.
//!
//! GPUI moves every child of a scrolling element, so a selection outline drawn as a child
//! would leave with the content. Knowing the position puts it back on the visible part.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{Pixels, Point, ScrollHandle, SharedString, point, px};

/// Shared by every frame of one canvas; a clone is the same positions.
#[derive(Default, Clone)]
pub struct ScrollPositions(Rc<RefCell<HashMap<SharedString, ScrollHandle>>>);

impl ScrollPositions {
    pub(crate) fn handle(&self, element_id: &SharedString) -> ScrollHandle {
        self.0
            .borrow_mut()
            .entry(element_id.clone())
            .or_default()
            .clone()
    }
}

/// The top left of what is visible, measured from the top left of the content. The wheel can
/// overshoot until GPUI's next layout, so the limits of the last one apply here too.
pub(crate) fn visible_origin(handle: &ScrollHandle) -> Point<Pixels> {
    let (offset, max) = (handle.offset(), handle.max_offset());
    point(
        (-offset.x).clamp(px(0.), max.x.abs()),
        (-offset.y).clamp(px(0.), max.y.abs()),
    )
}
