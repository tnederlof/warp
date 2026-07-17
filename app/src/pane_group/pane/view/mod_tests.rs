use pathfinder_geometry::rect::RectF;
use warpui::elements::new_scrollable::{NewScrollable, ScrollableAppearance, SingleAxisConfig};
use warpui::elements::{
    ClippedScrollStateHandle, ConstrainedBox, CrossAxisAlignment, Fill, Flex, MainAxisSize,
    ParentElement, Rect, ScrollbarWidth,
};
use warpui::platform::WindowStyle;
use warpui::{App, AppContext, Element, Entity, TypedActionView, View};

use super::render_pane_drag_preview;

struct UnboundedPaneDragPreview;

impl Entity for UnboundedPaneDragPreview {
    type Event = ();
}

impl View for UnboundedPaneDragPreview {
    fn ui_name() -> &'static str {
        "UnboundedPaneDragPreview"
    }

    fn render(&self, _app: &AppContext) -> Box<dyn Element> {
        let mut pills = Flex::row()
            .with_cross_axis_alignment(CrossAxisAlignment::Center)
            .with_main_axis_size(MainAxisSize::Min)
            .with_spacing(8.);
        for _ in 0..12 {
            pills.add_child(
                ConstrainedBox::new(Rect::new().finish())
                    .with_width(100.)
                    .with_height(22.)
                    .finish(),
            );
        }

        let pill_bar = NewScrollable::horizontal(
            SingleAxisConfig::Clipped {
                handle: ClippedScrollStateHandle::default(),
                child: pills.finish(),
            },
            Fill::None,
            Fill::None,
            Fill::None,
        )
        .with_horizontal_scrollbar(ScrollableAppearance::new(ScrollbarWidth::Custom(4.), true))
        .finish();

        // This matches the orchestration pane header's stretched column and overflowing
        // horizontal pill bar. The outer row deliberately gives the preview an unbounded width.
        let overflowing_header = Flex::column()
            .with_cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_child(
                ConstrainedBox::new(Rect::new().finish())
                    .with_width(100.)
                    .with_height(34.)
                    .finish(),
            )
            .with_child(pill_bar)
            .finish();
        Flex::row()
            .with_child(render_pane_drag_preview(overflowing_header))
            .finish()
    }
}

impl TypedActionView for UnboundedPaneDragPreview {
    type Action = ();
}

fn assert_finite_rect(rect: RectF) {
    assert!(rect.origin().x().is_finite());
    assert!(rect.origin().y().is_finite());
    assert!(rect.size().x().is_finite());
    assert!(rect.size().y().is_finite());
}

#[test]
fn overflowing_orchestration_header_drag_preview_paints_finite_geometry() {
    App::test((), |mut app| async move {
        let (window_id, view) =
            app.add_window(WindowStyle::NotStealFocus, |_| UnboundedPaneDragPreview);
        view.update(&mut app, |_, ctx| ctx.notify());

        let presenter_handle = app
            .presenter(window_id)
            .expect("test window should have a presenter");
        let presenter = presenter_handle.borrow();
        let scene = presenter
            .scene()
            .expect("presenter should render a scene after the view update");
        let mut painted_geometry_count = 0;

        for layer in scene.layers() {
            if let Some(bounds) = layer.clip_bounds {
                painted_geometry_count += 1;
                assert_finite_rect(bounds);
            }
            for rect in &layer.rects {
                painted_geometry_count += 1;
                assert_finite_rect(rect.bounds);
            }
            for image in &layer.images {
                painted_geometry_count += 1;
                assert_finite_rect(image.bounds);
            }
            for icon in &layer.icons {
                painted_geometry_count += 1;
                assert_finite_rect(icon.bounds);
            }
            for glyph in &layer.glyphs {
                painted_geometry_count += 1;
                assert!(glyph.position.x().is_finite());
                assert!(glyph.position.y().is_finite());
            }
        }
        assert!(painted_geometry_count > 0);
    })
}
