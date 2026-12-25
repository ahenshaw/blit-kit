//! Empty room in a row or column.
#![doc = ""]
#![doc = include_str!("../../docs/widgets/space.md")]

use blit_widget::layout::flex;

use crate::{Flex, KitContext};

/// A gap of `size` along `parent`'s axis.
pub fn space<C: KitContext>(parent: &mut Flex<'_, C>, size: f32) {
    parent
        .child()
        .item(flex::item().width(size).height(size))
        .insert(());
}

/// What takes up the rest of `parent`, pushing whatever follows to its end.
pub fn spring<C: KitContext>(parent: &mut Flex<'_, C>) {
    parent.child().item(flex::item().grow()).insert(());
}
