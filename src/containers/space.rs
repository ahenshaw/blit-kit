//! Fixed and flexible gaps in a row or column.
#![doc = ""]
#![doc = include_str!("../../docs/widgets/space.md")]

use blit_widget::layout::flex;

use crate::{Flex, KitContext};

/// Add a gap of `size` along `parent`'s axis.
pub fn space<C: KitContext>(parent: &mut Flex<'_, C>, size: f32) {
    parent
        .child()
        .item(flex::item().width(size).height(size))
        .insert(());
}

/// Add a gap that fills the remaining space in `parent`.
pub fn spring<C: KitContext>(parent: &mut Flex<'_, C>) {
    parent.child().item(flex::item().grow()).insert(());
}
