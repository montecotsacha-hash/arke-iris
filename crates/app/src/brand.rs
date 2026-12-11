//! Arke's mark in the UI: 16 px at the top of the sidebar and a larger one on the About page.
//!
//! The mark is one minimalist stroke (the `Brand` icon), drawn as a mask in the signal color, so
//! it follows the accent and stays crisp at every size.

use gpui::{AnyElement, IntoElement, ParentElement, Styled, div, svg};

use crate::assets::Icon;
use crate::theme;

/// Sidebar mark: 16 px, centered on the sidebar's icon column (the Home row and the tree icons
/// below it), with a little more room before the back button than between the nav buttons.
pub(crate) fn sidebar_mark() -> impl IntoElement {
    div().flex_none().ml(theme::s_4()).mr(theme::s_8()).child(
        svg()
            .path(Icon::Brand.path())
            .size(theme::icon())
            .text_color(theme::signal()),
    )
}

/// About page mark, shown next to the app name and version.
pub(crate) fn about_mark() -> AnyElement {
    svg()
        .path(Icon::Brand.path())
        .size(crate::theme::scaled_px(56.))
        .flex_none()
        .text_color(theme::signal())
        .into_any_element()
}
