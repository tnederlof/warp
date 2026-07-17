use std::collections::HashSet;

use pathfinder_geometry::rect::RectF;
use warp_core::ui::appearance::Appearance;
use warpui::platform::WindowStyle;
use warpui::{App, Presenter, WindowInvalidation};

use super::*;

// Pre-order traversal correctness for the descendant walker is exercised in
// `app/src/ai/blocklist/orchestration_topology_tests.rs`. These tests stay
// focused on the pill bar's own dispatch behavior.

#[test]
fn navigation_action_for_child_pill_reveals_existing_child_pane() {
    let conversation_id = AIConversationId::new();

    assert!(matches!(
        navigation_action_for_pill(PillKind::Child, conversation_id),
        TerminalAction::RevealChildAgent {
            conversation_id: actual_id,
        } if actual_id == conversation_id
    ));
}

#[test]
fn navigation_action_for_orchestrator_pill_switches_in_place() {
    let conversation_id = AIConversationId::new();

    assert!(matches!(
        navigation_action_for_pill(PillKind::Orchestrator, conversation_id),
        TerminalAction::SwitchAgentViewToConversation {
            conversation_id: actual_id,
        } if actual_id == conversation_id
    ));
}

#[test]
fn pill_status_sort_key_orders_attention_then_in_progress_then_done() {
    let blocked = ConversationStatus::Blocked {
        blocked_action: String::new(),
    };
    let blocked_key = pill_status_sort_key(Some(&blocked));
    let error_key = pill_status_sort_key(Some(&ConversationStatus::Error));
    let in_progress_key = pill_status_sort_key(Some(&ConversationStatus::InProgress));
    let cancelled_key = pill_status_sort_key(Some(&ConversationStatus::Cancelled));
    let success_key = pill_status_sort_key(Some(&ConversationStatus::Success));

    assert!(blocked_key < error_key);
    assert!(error_key < in_progress_key);
    assert!(in_progress_key < cancelled_key);
    // Cancelled and Success share the done bucket; recency decides within it.
    assert_eq!(cancelled_key, success_key);
}

#[test]
fn pill_status_sort_key_treats_none_as_in_progress() {
    // Safety default for the orchestrator path (never sorted in practice).
    assert_eq!(
        pill_status_sort_key(None),
        pill_status_sort_key(Some(&ConversationStatus::InProgress)),
    );
}

#[test]
fn pill_done_recency_key_puts_most_recent_first_and_unknown_last() {
    let older = pill_done_recency_key(Some(1_000));
    let newer = pill_done_recency_key(Some(2_000));
    let unknown = pill_done_recency_key(None);
    assert!(newer < older);
    assert!(older < unknown);
}

#[test]
fn sort_pills_bubbles_attention_in_progress_keeps_spawn_done_uses_recency() {
    let blocked = ConversationStatus::Blocked {
        blocked_action: String::new(),
    };
    // (status, finish time) per spawn index.
    let inputs: Vec<(ConversationStatus, Option<i64>)> = vec![
        (ConversationStatus::Success, Some(100)),
        (ConversationStatus::InProgress, None),
        (blocked.clone(), None),
        (ConversationStatus::Cancelled, Some(300)),
        (ConversationStatus::InProgress, None),
        (ConversationStatus::Error, None),
        (ConversationStatus::Success, Some(200)),
    ];
    let mut sortable: Vec<(u8, i64, usize)> = inputs
        .iter()
        .enumerate()
        .map(|(idx, (status, ms))| {
            let status_key = pill_status_sort_key(Some(status));
            (status_key, pill_secondary_sort_key(status_key, *ms), idx)
        })
        .collect();
    sortable.sort_by_key(|(k, s, idx)| (*k, *s, *idx));
    let spawn_order: Vec<usize> = sortable.iter().map(|(_, _, idx)| *idx).collect();
    // Blocked, Error, InProgress (spawn order), then done by recency desc.
    assert_eq!(spawn_order, vec![2, 5, 1, 4, 3, 6, 0]);
}

#[test]
fn sort_pills_is_stable_within_in_progress_bucket() {
    let in_progress_key = pill_status_sort_key(Some(&ConversationStatus::InProgress));
    let mut entries: Vec<(u8, i64, usize)> = vec![(in_progress_key, 0, 7), (in_progress_key, 0, 3)];
    entries.sort_by_key(|(k, s, idx)| (*k, *s, *idx));
    let spawn_order: Vec<usize> = entries.iter().map(|(_, _, idx)| *idx).collect();
    assert_eq!(spawn_order, vec![3, 7]);
}

#[test]
fn sort_pills_done_bucket_orders_by_recency_regardless_of_completion_type() {
    // Old Cancelled sinks behind a fresh Success.
    let cancelled_old = pill_secondary_sort_key(DONE_STATUS_KEY, Some(100));
    let success_new = pill_secondary_sort_key(DONE_STATUS_KEY, Some(500));
    let mut entries: Vec<(u8, i64, usize)> = vec![
        (DONE_STATUS_KEY, cancelled_old, 0),
        (DONE_STATUS_KEY, success_new, 1),
    ];
    entries.sort_by_key(|(k, s, idx)| (*k, *s, *idx));
    let spawn_order: Vec<usize> = entries.iter().map(|(_, _, idx)| *idx).collect();
    assert_eq!(spawn_order, vec![1, 0]);
}

/// Root view for the layout regression test below: it renders the
/// orchestration breadcrumb bar (with long enough labels to overflow a normal
/// title slot) inside a `MainAxisSize::Min` row. A `Min` row lays out its
/// non-flex child under an *infinite* main-axis (width) constraint, which is
/// exactly the unbounded width a floating pane drag preview hands the pane
/// header. This is the geometry that previously produced infinite/NaN paint
/// rects and panicked during scene validation.
struct OverflowingBreadcrumbHeaderView;

impl Entity for OverflowingBreadcrumbHeaderView {
    type Event = ();
}

impl View for OverflowingBreadcrumbHeaderView {
    fn ui_name() -> &'static str {
        "OverflowingBreadcrumbHeaderView"
    }

    fn render(&self, app: &AppContext) -> Box<dyn Element> {
        let appearance = Appearance::as_ref(app);
        let theme = appearance.theme();

        let long_label =
            "orchestrator with an extremely long conversation title that overflows".to_string();
        let parent_spec = CrumbSpec {
            conversation_id: AIConversationId::new(),
            label: long_label.clone(),
            avatar_color: theme.ansi_fg_cyan(),
            avatar_glyph: AvatarGlyph::Icon(Icon::Oz),
            is_active: false,
        };
        let child_spec = CrumbSpec {
            conversation_id: AIConversationId::new(),
            label: long_label,
            avatar_color: theme.ansi_fg_cyan(),
            avatar_glyph: AvatarGlyph::Letter('A'),
            is_active: true,
        };

        let bar = render_breadcrumb_bar(
            parent_spec,
            child_spec,
            MouseStateHandle::default(),
            ClippedScrollStateHandle::default(),
            EntityId::new(),
            theme,
            appearance,
        );

        // Record the header's laid-out bounds so the test can read them back
        // via the position cache. This is font/asset-independent (the crumb
        // labels and icons need providers this minimal harness doesn't
        // register), and it directly captures the dimension the fix is about:
        // the header must resolve to a finite size. `SavePosition` only commits
        // its writes when painted inside a `Stack`, so the tree is wrapped in
        // one.
        let bar = SavePosition::new(bar, BREADCRUMB_BAR_POSITION_ID).finish();

        Stack::new()
            .with_child(
                Flex::row()
                    .with_main_axis_size(MainAxisSize::Min)
                    .with_child(bar)
                    .finish(),
            )
            .finish()
    }
}

const BREADCRUMB_BAR_POSITION_ID: &str = "test_breadcrumb_bar";

impl TypedActionView for OverflowingBreadcrumbHeaderView {
    type Action = ();
}

fn assert_bounds_finite(kind: &str, bounds: RectF) {
    assert!(
        bounds.origin().x().is_finite()
            && bounds.origin().y().is_finite()
            && bounds.size().x().is_finite()
            && bounds.size().y().is_finite(),
        "{kind} painted with non-finite bounds: {bounds:?}"
    );
}

/// Regression test for the "keep pane drag previews finite" fix: rendering the
/// overflowing orchestration breadcrumb header under an unbounded parent
/// width must resolve to finite painted geometry rather than emitting
/// infinite/NaN paint rects (which panic during scene validation).
#[test]
fn breadcrumb_header_stays_finite_under_unbounded_width() {
    App::test((), |mut app| async move {
        app.add_singleton_model(|_| Appearance::mock());

        let (window_id, _view) = app.add_window(WindowStyle::NotStealFocus, |_| {
            OverflowingBreadcrumbHeaderView
        });

        // Drive layout through a dedicated presenter so `SavePosition` records
        // the header's bounds into the position cache (mirrors the element test
        // harness in `warpui_core`).
        let mut presenter = Presenter::new(window_id);
        let mut updated = HashSet::new();
        updated.insert(app.root_view_id(window_id).expect("root view should exist"));
        let invalidation = WindowInvalidation {
            updated,
            ..Default::default()
        };

        app.update(move |ctx| {
            // Build a frame at a finite window size. The `MainAxisSize::Min`
            // wrapper still hands the breadcrumb bar an unbounded width, which
            // is the drag-preview scenario under test.
            presenter.invalidate(invalidation.clone(), ctx);
            presenter.build_scene(vec2f(1000., 700.), 1., None, ctx);

            // Primary check: the header laid out to a finite, positive-width
            // rect. Before the fix, the centering row's `MainAxisSize::Max`
            // reported an infinite width under the unbounded parent, which
            // panics scene validation in debug builds; it now resolves to the
            // crumbs' intrinsic width. Read from the position cache (recorded
            // by `SavePosition` during paint) rather than the painted rects,
            // since the crumb labels/icons need font + asset providers this
            // minimal harness doesn't register.
            let bounds = presenter
                .position_cache()
                .get_position(BREADCRUMB_BAR_POSITION_ID)
                .expect("breadcrumb header should have a cached position after layout");
            assert_bounds_finite("breadcrumb header", bounds);
            assert!(
                bounds.size().x() > 0.0 && bounds.size().x().is_finite(),
                "breadcrumb header should have a finite, positive width, got {bounds:?}"
            );

            // Defensive check: nothing else in the painted scene has
            // infinite/NaN geometry either.
            let scene = presenter
                .scene()
                .expect("presenter should have rendered a scene");
            for layer in scene.layers() {
                for rect in &layer.rects {
                    assert_bounds_finite("rect", rect.bounds);
                }
                for icon in &layer.icons {
                    assert_bounds_finite("icon", icon.bounds);
                }
                for image in &layer.images {
                    assert_bounds_finite("image", image.bounds);
                }
                for glyph in &layer.glyphs {
                    assert!(
                        glyph.position.x().is_finite() && glyph.position.y().is_finite(),
                        "glyph painted with non-finite position: {:?}",
                        glyph.position
                    );
                }
            }
        });
    })
}
