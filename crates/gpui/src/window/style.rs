#[cfg(debug_assertions)]
use crate::BorderStyle;
use std::borrow::Cow;

use crate::{
    App, Bounds, BoxShadow, Edges, Fill, Hsla, Pixels, Style, Window, color::BackgroundTag, quad,
};

/// Use this struct for interfacing with the 'debug_below' styling from your own elements.
/// If a parent element has this style set on it, then this struct will be set as a global in
/// GPUI.
#[cfg(debug_assertions)]
pub struct DebugBelow;

#[cfg(debug_assertions)]
impl crate::Global for DebugBelow {}

impl Style {
    /// Paints the background of an element styled with this style.
    pub fn paint(
        &self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
        continuation: impl FnOnce(&mut Window, &mut App),
    ) {
        #[cfg(debug_assertions)]
        if self.debug_below {
            cx.set_global(DebugBelow)
        }

        #[cfg(debug_assertions)]
        if self.debug || cx.has_global::<DebugBelow>() {
            window.paint_quad(crate::outline(bounds, crate::red(), BorderStyle::default()));
        }

        let rem_size = window.rem_size();
        let element_scale = window.element_scale();

        let mut corner_radii = self.corner_radii.to_pixels(rem_size);
        if element_scale != 1.0 {
            corner_radii *= element_scale;
        }
        let corner_radii = corner_radii.clamp_radii_for_quad_size(bounds.size);

        // Corner radii, border widths, and shadows are resolved at paint time
        // rather than by layout, so they have to be scaled by hand.
        let box_shadows: Cow<[BoxShadow]> = if element_scale == 1.0 {
            Cow::Borrowed(&self.box_shadow)
        } else {
            self.box_shadow
                .iter()
                .map(|shadow| BoxShadow {
                    color: shadow.color,
                    offset: shadow
                        .offset
                        .map(|component| Pixels(component.0 * element_scale)),
                    blur_radius: Pixels(shadow.blur_radius.0 * element_scale),
                    spread_radius: Pixels(shadow.spread_radius.0 * element_scale),
                    inset: shadow.inset,
                })
                .collect()
        };

        window.paint_drop_shadows(bounds, corner_radii, &box_shadows);

        let background_color = self.background.as_ref().and_then(Fill::color);
        if background_color.is_some_and(|color| !color.is_transparent()) {
            let mut border_color = match background_color {
                Some(color) => match color.tag {
                    BackgroundTag::Solid
                    | BackgroundTag::PatternSlash
                    | BackgroundTag::Checkerboard => color.solid,

                    BackgroundTag::LinearGradient => color
                        .colors
                        .first()
                        .map(|stop| stop.color)
                        .unwrap_or_default(),
                },
                None => Hsla::default(),
            };
            border_color.a = 0.;
            window.paint_quad(quad(
                bounds,
                corner_radii,
                background_color.unwrap_or_default(),
                Edges::default(),
                border_color,
                self.border_style,
            ));
        }

        window.paint_inset_shadows(bounds, corner_radii, &box_shadows);

        continuation(window, cx);

        if self.is_border_visible() {
            let mut border_widths = self.border_widths.to_pixels(rem_size);
            if element_scale != 1.0 {
                border_widths *= element_scale;
            }
            let mut background = self.border_color.unwrap_or_default();
            background.a = 0.;
            window.paint_quad(quad(
                bounds,
                corner_radii,
                background,
                border_widths,
                self.border_color.unwrap_or_default(),
                self.border_style,
            ));
        }

        #[cfg(debug_assertions)]
        if self.debug_below {
            cx.remove_global::<DebugBelow>();
        }
    }

    fn is_border_visible(&self) -> bool {
        self.border_color
            .is_some_and(|color| !color.is_transparent())
            && self.border_widths.any(|length| !length.is_zero())
    }
}
