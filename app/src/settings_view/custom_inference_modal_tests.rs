use ai::api_keys::{CustomEndpointModel, CustomEndpointSchema};
use pathfinder_geometry::vector::vec2f;
use warpui::platform::WindowStyle;
use warpui::scene::Scene;
use warpui::units::Pixels;
use warpui::{App, EntityIdSet, Presenter, WindowInvalidation};

use super::*;
use crate::test_util::terminal::initialize_app_for_terminal_view;
use crate::view_components::DropdownAction;

fn endpoint_with_models(model_count: usize) -> CustomEndpoint {
    CustomEndpoint {
        name: "Test endpoint".to_string(),
        url: "https://api.example.com/v1".to_string(),
        api_key: "key".to_string(),
        schema: CustomEndpointSchema::default(),
        models: (0..model_count)
            .map(|index| CustomEndpointModel {
                name: format!("model-{index}"),
                alias: None,
                config_key: format!("config-{index}"),
            })
            .collect(),
    }
}

fn init_modal_test_models(app: &mut App) {
    initialize_app_for_terminal_view(app);
}
fn custom_endpoint_modal_height(scene: &Scene) -> f32 {
    let rects = scene
        .layers()
        .flat_map(|layer| &layer.rects)
        .map(|rect| (rect.bounds.width(), rect.bounds.height(), rect.border.width))
        .collect::<Vec<_>>();
    rects
        .iter()
        .filter(|(width, _, _)| *width > INPUT_WIDTH && *width <= 560.)
        .map(|(_, height, _)| *height)
        .max_by(f32::total_cmp)
        .unwrap_or_else(|| panic!("custom endpoint modal rect should exist: {rects:?}"))
}

#[test]
fn modal_resizes_with_window_and_added_models() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let endpoint = endpoint_with_models(1);
        let (window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            let body = ctx.add_typed_action_view(|ctx| {
                CustomEndpointModal::new(Some(&endpoint), Some(0), ctx)
            });
            Modal::new(Some("Edit custom endpoint".to_string()), body, ctx)
                .with_modal_style(UiComponentStyles {
                    width: Some(560.),
                    ..Default::default()
                })
                .with_max_height_percentage(0.8)
        });
        let body = modal.read(&app, |modal, _| modal.body().clone());
        let mut presenter = Presenter::new(window_id);
        let invalidation = WindowInvalidation {
            updated: EntityIdSet::from_iter([
                app.root_view_id(window_id).expect("root view should exist"),
                body.id(),
            ]),
            ..Default::default()
        };

        app.update(move |ctx| {
            presenter.invalidate(invalidation.clone(), ctx);
            let initial_modal_height = {
                let scene = presenter.build_scene(vec2f(800., 1000.), 1., None, ctx);
                custom_endpoint_modal_height(&scene)
            };
            body.update(ctx, |body, ctx| {
                for _ in 0..20 {
                    body.add_model(ctx);
                }
            });
            presenter.invalidate(invalidation, ctx);
            let expanded_modal_height = {
                let scene = presenter.build_scene(vec2f(800., 1000.), 1., None, ctx);
                custom_endpoint_modal_height(&scene)
            };
            let small_window_height = {
                let scene = presenter.build_scene(vec2f(800., 500.), 1., None, ctx);
                custom_endpoint_modal_height(&scene)
            };

            assert!(
                expanded_modal_height > initial_modal_height,
                "expanded modal height {expanded_modal_height} should be greater than initial modal height {initial_modal_height}"
            );
            assert!(
                (expanded_modal_height - 765.).abs() < 0.1,
                "expanded modal height {expanded_modal_height} should reach the 80% window-height cap"
            );
            assert!(
                small_window_height < expanded_modal_height,
                "small modal height {small_window_height} should be less than expanded modal height {expanded_modal_height}"
            );
            assert!(
                (small_window_height - 365.).abs() < 0.1,
                "small modal height {small_window_height} should reach the 80% window-height cap"
            );
        });
    })
}

#[test]
fn modal_with_many_models_lays_out() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let endpoint = endpoint_with_models(20);
        let (window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(Some(&endpoint), Some(0), ctx)
        });

        app.update(|ctx| {
            ctx.presenter(window_id)
                .expect("presenter should exist")
                .borrow_mut()
                .build_scene(vec2f(560., 600.), 1., None, ctx);

            assert_eq!(modal.as_ref(ctx).model_rows.len(), 20);
        });
    })
}

#[test]
fn model_row_inputs_align_and_controls_fit_gutter() {
    assert_eq!(MODEL_INPUT_WIDTH * 2. + MODEL_ROW_SPACING, INPUT_WIDTH);
    // SCROLL_CONTENT_RIGHT_MARGIN already includes MODAL_SCROLLBAR_WIDTH, so the
    // right gutter (button spacing + remove-button column + content right margin)
    // is 56 without adding the scrollbar width again.
    assert_eq!(
        REMOVE_MODEL_BUTTON_SPACING + REMOVE_MODEL_BUTTON_COL_WIDTH + SCROLL_CONTENT_RIGHT_MARGIN,
        56.
    );
}

#[test]
fn action_row_remains_fixed_when_form_scrolls() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let endpoint = endpoint_with_models(20);
        let (window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            let body = ctx.add_typed_action_view(|ctx| {
                CustomEndpointModal::new(Some(&endpoint), Some(0), ctx)
            });
            Modal::new(Some("Edit custom endpoint".to_string()), body, ctx)
                .with_modal_style(UiComponentStyles {
                    width: Some(560.),
                    ..Default::default()
                })
                .with_max_height_percentage(0.8)
        });
        let body = modal.read(&app, |modal, _| modal.body().clone());
        let invalidation = WindowInvalidation {
            updated: EntityIdSet::from_iter([
                app.root_view_id(window_id).expect("root view should exist"),
                body.id(),
            ]),
            ..Default::default()
        };

        let action_row_position = app.update(|ctx| {
            let presenter = ctx.presenter(window_id).expect("presenter should exist");
            let mut presenter = presenter.borrow_mut();
            presenter.invalidate(invalidation.clone(), ctx);
            presenter.build_scene(vec2f(560., 600.), 1., None, ctx);
            presenter
                .position_cache()
                .get_position(ACTIONS_POSITION_ID)
                .expect("action row position should exist")
        });
        body.update(&mut app, |body, ctx| {
            body.scroll_state.scroll_to(Pixels::new(f32::MAX));
            ctx.notify();
        });

        let scrolled_action_row_position = app.update(|ctx| {
            let presenter = ctx.presenter(window_id).expect("presenter should exist");
            let mut presenter = presenter.borrow_mut();
            presenter.invalidate(invalidation, ctx);
            presenter.build_scene(vec2f(560., 600.), 1., None, ctx);
            presenter
                .position_cache()
                .get_position(ACTIONS_POSITION_ID)
                .expect("action row position should exist")
        });
        assert!(body.read(&app, |body, _| body.scroll_state.scroll_start()) > Pixels::zero());
        assert_eq!(
            action_row_position, scrolled_action_row_position,
            "action row should remain fixed while form content scrolls"
        );
    })
}
#[test]
fn focus_editor_scrolls_whole_form_to_field() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let endpoint = endpoint_with_models(20);
        let (window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(Some(&endpoint), Some(0), ctx)
        });

        app.update(|ctx| {
            ctx.presenter(window_id)
                .expect("presenter should exist")
                .borrow_mut()
                .build_scene(vec2f(560., 600.), 1., None, ctx);
        });
        modal.update(&mut app, |modal, ctx| {
            let editor = modal
                .model_rows
                .last()
                .expect("model row should exist")
                .name_editor
                .clone();
            modal.focus_editor(&editor, ctx);
        });
        app.update(|ctx| {
            ctx.presenter(window_id)
                .expect("presenter should exist")
                .borrow_mut()
                .build_scene(vec2f(560., 600.), 1., None, ctx);
            assert!(modal.as_ref(ctx).scroll_state.scroll_start() > Pixels::zero());
        });
        let model_scroll_start = modal.read(&app, |modal, _| modal.scroll_state.scroll_start());
        modal.update(&mut app, |modal, ctx| {
            modal.focus_editor(&modal.endpoint_name_editor.clone(), ctx);
        });
        app.update(|ctx| {
            ctx.presenter(window_id)
                .expect("presenter should exist")
                .borrow_mut()
                .build_scene(vec2f(560., 600.), 1., None, ctx);
            assert!(modal.as_ref(ctx).scroll_state.scroll_start() < model_scroll_start);
        });
    })
}

#[test]
fn add_model_scrolls_only_after_form_is_full() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let endpoint = endpoint_with_models(1);
        let (window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(Some(&endpoint), Some(0), ctx)
        });

        modal.update(&mut app, |modal, ctx| modal.add_model(ctx));
        app.update(|ctx| {
            ctx.presenter(window_id)
                .expect("presenter should exist")
                .borrow_mut()
                .build_scene(vec2f(560., 600.), 1., None, ctx);

            assert_eq!(
                modal.as_ref(ctx).scroll_state.scroll_start(),
                Pixels::zero()
            );
        });

        modal.update(&mut app, |modal, ctx| {
            for _ in 0..20 {
                modal.add_model(ctx);
            }
            assert_eq!(modal.scroll_state.scroll_start(), Pixels::new(f32::MAX));
        });
        app.update(|ctx| {
            ctx.presenter(window_id)
                .expect("presenter should exist")
                .borrow_mut()
                .build_scene(vec2f(560., 600.), 1., None, ctx);
            let scroll_start = modal.as_ref(ctx).scroll_state.scroll_start();
            assert!(scroll_start > Pixels::zero());
            assert!(scroll_start < Pixels::new(f32::MAX));
        });
    })
}

#[test]
fn prefill_resets_form_scroll_position() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let endpoint = endpoint_with_models(20);
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(Some(&endpoint), Some(0), ctx)
        });

        modal.update(&mut app, |modal, ctx| {
            modal.scroll_state.scroll_to(Pixels::new(100.));
            assert_eq!(modal.scroll_state.scroll_start(), Pixels::new(100.));

            modal.prefill(None, None, ctx);

            assert_eq!(modal.scroll_state.scroll_start(), Pixels::zero());
        });
    })
}

#[test]
fn selecting_schema_is_reflected_in_saved_schema() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(None, None, ctx)
        });

        modal.update(&mut app, |modal, ctx| {
            // Before any selection, save() would persist the default schema.
            assert_eq!(modal.selected_schema(ctx), CustomEndpointSchema::default());

            // Simulate the user picking a different schema. Selecting by index
            // mirrors the runtime click path (menu emits ItemSelected, which the
            // dropdown mirrors into its selected item). AnthropicMessages is the
            // third item.
            modal.schema_dropdown.update(ctx, |dropdown, ctx| {
                dropdown.set_selected_by_index(2, ctx);
            });

            // The dropdown's mirrored selection carries the concrete action even
            // though the popup is rendered externally.
            assert_eq!(
                modal.schema_dropdown.as_ref(ctx).selected_action(),
                Some(CustomEndpointModalAction::SetSchema(
                    CustomEndpointSchema::AnthropicMessages
                )),
            );
            assert_eq!(
                modal.selected_schema(ctx),
                CustomEndpointSchema::AnthropicMessages,
                "schema chosen in the dropdown should be what save() persists"
            );
        });
    })
}

#[test]
fn validate_url_accepts_https_with_host() {
    assert!(validate_url("https://api.example.com/v1").is_ok());
    assert!(validate_url("https://example.com").is_ok());
    assert!(validate_url("https://8.8.8.8/v1").is_ok());
}

#[test]
fn validate_url_rejects_http() {
    assert_eq!(
        validate_url("http://api.example.com/v1"),
        Err("URL must use HTTPS")
    );
    assert_eq!(
        validate_url("http://example.com"),
        Err("URL must use HTTPS")
    );
}

#[test]
fn validate_url_rejects_ftp_and_other_schemes() {
    assert_eq!(
        validate_url("ftp://files.example.com"),
        Err("URL must use HTTPS")
    );
    assert_eq!(
        validate_url("file:///etc/passwd"),
        Err("URL must use HTTPS")
    );
    assert_eq!(
        validate_url("ws://socket.example.com"),
        Err("URL must use HTTPS")
    );
}

#[test]
fn validate_url_rejects_malformed_strings() {
    assert_eq!(validate_url("not a url"), Err("Invalid URL"));
    assert_eq!(validate_url("https://"), Err("Invalid URL"));
}

#[test]
fn validate_url_rejects_empty_host() {
    assert_eq!(validate_url("https://?query=1"), Err("Invalid URL"));
}

#[test]
fn validate_url_allows_empty_string() {
    assert!(validate_url("").is_ok());
}

#[test]
fn validate_url_allows_whitespace_only() {
    assert!(validate_url("   ").is_ok());
}

#[test]
fn validate_url_rejects_localhost_and_private_ips() {
    let error = Err(
        "Warp's servers call this endpoint, so local or private addresses can't be reached. Expose it over public HTTPS (e.g. a tunnel).",
    );
    assert_eq!(validate_url("https://localhost:8080"), error);
    assert_eq!(validate_url("https://127.0.0.1/v1"), error);
    assert_eq!(validate_url("https://0.0.0.0/v1"), error);
    assert_eq!(validate_url("https://10.0.0.1/v1"), error);
    assert_eq!(validate_url("https://172.16.0.1/v1"), error);
    assert_eq!(validate_url("https://192.168.0.1/v1"), error);
    assert_eq!(validate_url("https://169.254.0.1/v1"), error);
    assert_eq!(validate_url("https://[::1]/v1"), error);
    assert_eq!(validate_url("https://[::]/v1"), error);
    assert_eq!(validate_url("https://[fc00::1]/v1"), error);
    assert_eq!(validate_url("https://[fe80::1]/v1"), error);
    assert_eq!(validate_url("https://[::ffff:192.168.0.1]/v1"), error);
}

#[test]
fn endpoint_form_valid_rejects_invalid_current_url() {
    assert!(!is_endpoint_form_valid(
        "Endpoint",
        "http://api.example.com/v1",
        "key",
        true,
        true
    ));
}

#[test]
fn endpoint_form_valid_requires_non_empty_url() {
    assert!(!is_endpoint_form_valid("Endpoint", "", "key", true, true));
    assert!(!is_endpoint_form_valid(
        "Endpoint", "   ", "key", true, true
    ));
}

#[test]
fn endpoint_form_valid_accepts_complete_valid_form() {
    assert!(is_endpoint_form_valid(
        "Endpoint",
        "https://api.example.com/v1",
        "key",
        true,
        true
    ));
}

fn type_into(
    editor: &ViewHandle<EditorView>,
    text: &str,
    ctx: &mut ViewContext<CustomEndpointModal>,
) {
    editor.update(ctx, |editor, ctx| editor.set_buffer_text(text, ctx));
}

fn capture_events(
    app: &mut App,
    modal: &ViewHandle<CustomEndpointModal>,
) -> std::rc::Rc<std::cell::RefCell<Vec<CustomEndpointModalEvent>>> {
    let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let sink = events.clone();
    app.update(|ctx| {
        ctx.subscribe_to_view(modal, move |_, event, _| {
            sink.borrow_mut().push(event.clone());
        });
    });
    events
}

#[test]
fn selecting_open_webui_normalizes_saved_url() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(None, None, ctx)
        });
        let events = capture_events(&mut app, &modal);

        modal.update(&mut app, |modal, ctx| {
            type_into(&modal.endpoint_name_editor, "n", ctx);
            type_into(&modal.endpoint_url_editor, "https://ai.etna.io/v1", ctx);
            type_into(&modal.api_key_editor, "k", ctx);
            type_into(&modal.model_rows[0].name_editor, "m", ctx);
            modal.handle_action(
                &CustomEndpointModalAction::SetPreset(SelfHostedPreset::OpenWebUi),
                ctx,
            );
            assert_eq!(
                modal.selected_schema(ctx),
                CustomEndpointSchema::OpenaiChatCompletions
            );
            modal.handle_action(&CustomEndpointModalAction::Save, ctx);
        });

        match events.borrow().as_slice() {
            [CustomEndpointModalEvent::AddEndpoint { url, schema, .. }] => {
                assert_eq!(url, "https://ai.etna.io/api/v1");
                assert_eq!(*schema, CustomEndpointSchema::OpenaiChatCompletions);
            }
            other => panic!("unexpected events: {other:?}"),
        }
    })
}

#[test]
fn ollama_preset_allows_empty_key_and_saves_placeholder() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(None, None, ctx)
        });
        let events = capture_events(&mut app, &modal);

        modal.update(&mut app, |modal, ctx| {
            type_into(&modal.endpoint_name_editor, "n", ctx);
            type_into(
                &modal.endpoint_url_editor,
                "https://ollama.example.com",
                ctx,
            );
            type_into(&modal.model_rows[0].name_editor, "m", ctx);
            modal.handle_action(
                &CustomEndpointModalAction::SetPreset(SelfHostedPreset::Ollama),
                ctx,
            );
            assert!(modal.is_valid(ctx));
            modal.handle_action(&CustomEndpointModalAction::Save, ctx);
        });

        match events.borrow().as_slice() {
            [CustomEndpointModalEvent::AddEndpoint { api_key, .. }] => {
                assert_eq!(api_key, "ollama");
            }
            other => panic!("unexpected events: {other:?}"),
        }
    })
}

#[test]
fn switching_preset_keeps_model_rows() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(None, None, ctx)
        });

        modal.update(&mut app, |modal, ctx| {
            modal.handle_action(&CustomEndpointModalAction::AddModel, ctx);
            type_into(&modal.model_rows[0].name_editor, "a", ctx);
            type_into(&modal.model_rows[1].name_editor, "b", ctx);
            modal.handle_action(
                &CustomEndpointModalAction::SetPreset(SelfHostedPreset::LiteLlm),
                ctx,
            );
            let names: Vec<String> = modal
                .model_rows
                .iter()
                .map(|row| row.name_editor.as_ref(ctx).buffer_text(ctx))
                .collect();
            assert_eq!(names, ["a", "b"]);
        });
    })
}

#[test]
fn form_requires_key_for_custom() {
    assert!(!is_endpoint_form_valid("n", "https://x.io", "", true, true));
    assert!(is_endpoint_form_valid("n", "https://x.io", "", true, false));
}

fn row_pairs(modal: &CustomEndpointModal, ctx: &AppContext) -> Vec<(String, Option<String>)> {
    modal
        .model_rows
        .iter()
        .map(|row| {
            let alias = row.alias_editor.as_ref(ctx).buffer_text(ctx);
            (
                row.name_editor.as_ref(ctx).buffer_text(ctx),
                (!alias.is_empty()).then_some(alias),
            )
        })
        .collect()
}

#[test]
fn apply_fetched_models_appends_only_new_ids() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(None, None, ctx)
        });

        modal.update(&mut app, |modal, ctx| {
            type_into(&modal.model_rows[0].name_editor, "a", ctx);
            type_into(&modal.model_rows[0].alias_editor, "A", ctx);
            modal.apply_fetched_models(vec!["a".to_string(), "b".to_string()], ctx);
            assert_eq!(
                row_pairs(modal, ctx),
                [
                    ("a".to_string(), Some("A".to_string())),
                    ("b".to_string(), None)
                ]
            );
            assert_eq!(modal.discovery_status, DiscoveryStatus::Found(1));
        });
    })
}

#[test]
fn apply_fetched_models_replaces_single_empty_row() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(None, None, ctx)
        });

        modal.update(&mut app, |modal, ctx| {
            modal.apply_fetched_models(vec!["x".to_string()], ctx);
            assert_eq!(row_pairs(modal, ctx), [("x".to_string(), None)]);
        });
    })
}

#[test]
fn prefill_resets_discovery_status() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(None, None, ctx)
        });

        modal.update(&mut app, |modal, ctx| {
            modal.apply_fetched_models(vec!["x".to_string()], ctx);
            assert_eq!(modal.discovery_status, DiscoveryStatus::Found(1));
            let request_id = modal.discovery_request_id;
            modal.prefill(None, None, ctx);
            assert_eq!(modal.discovery_status, DiscoveryStatus::Idle);
            assert_ne!(modal.discovery_request_id, request_id);
        });
    })
}

#[test]
fn superseded_fetch_result_is_ignored() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(None, None, ctx)
        });

        modal.update(&mut app, |modal, ctx| {
            modal.discovery_request_id = 5;
            modal.discovery_status = DiscoveryStatus::Loading;
            modal.reset_discovery();
            modal.finish_fetch(5, Ok(vec!["stale".to_string()]), ctx);
            modal.finish_fetch(5, Err("boom".to_string()), ctx);
            assert_eq!(modal.discovery_status, DiscoveryStatus::Idle);
            assert_eq!(row_pairs(modal, ctx), [(String::new(), None)]);

            let current = modal.discovery_request_id;
            modal.finish_fetch(current, Ok(vec![" fresh ".to_string()]), ctx);
            assert_eq!(row_pairs(modal, ctx), [("fresh".to_string(), None)]);
        });
    })
}

#[test]
fn selecting_preset_through_dropdown_applies_preset() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(None, None, ctx)
        });
        let preset_dropdown = modal.read(&app, |modal, _| modal.preset_dropdown.clone());
        modal.update(&mut app, |modal, ctx| {
            type_into(&modal.endpoint_url_editor, "https://ai.etna.io/v1", ctx);
        });

        // Mirrors a click on the externally rendered popup: the menu selects the item, then
        // the dropdown closes, without the item action reaching the modal.
        preset_dropdown.update(&mut app, |dropdown, ctx| {
            dropdown.set_selected_by_index(0, ctx);
            dropdown.handle_action(&DropdownAction::Close, ctx);
        });

        modal.read(&app, |modal, ctx| {
            assert_eq!(modal.preset, SelfHostedPreset::OpenWebUi);
            assert_eq!(modal.resolved_url(ctx), "https://ai.etna.io/api/v1");
        });
    })
}

#[test]
fn selecting_custom_preset_keeps_existing_schema() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let mut endpoint = endpoint_with_models(1);
        endpoint.schema = CustomEndpointSchema::AnthropicMessages;
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(Some(&endpoint), Some(0), ctx)
        });
        let events = capture_events(&mut app, &modal);

        modal.update(&mut app, |modal, ctx| {
            modal.handle_action(
                &CustomEndpointModalAction::SetPreset(SelfHostedPreset::Ollama),
                ctx,
            );
            modal.handle_action(
                &CustomEndpointModalAction::SetPreset(SelfHostedPreset::Custom),
                ctx,
            );
            modal.handle_action(&CustomEndpointModalAction::Save, ctx);
        });

        match events.borrow().as_slice() {
            [CustomEndpointModalEvent::SaveEndpoint { schema, .. }] => {
                assert_eq!(*schema, CustomEndpointSchema::OpenaiChatCompletions);
            }
            other => panic!("unexpected events: {other:?}"),
        }
    })
}

#[test]
fn selecting_custom_directly_from_anthropic_keeps_schema() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let mut endpoint = endpoint_with_models(1);
        endpoint.schema = CustomEndpointSchema::AnthropicMessages;
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(Some(&endpoint), Some(0), ctx)
        });
        let events = capture_events(&mut app, &modal);

        modal.update(&mut app, |modal, ctx| {
            modal.handle_action(
                &CustomEndpointModalAction::SetPreset(SelfHostedPreset::Custom),
                ctx,
            );
            modal.handle_action(&CustomEndpointModalAction::Save, ctx);
        });

        match events.borrow().as_slice() {
            [CustomEndpointModalEvent::SaveEndpoint { schema, .. }] => {
                assert_eq!(*schema, CustomEndpointSchema::AnthropicMessages);
            }
            other => panic!("unexpected events: {other:?}"),
        }
    })
}

#[test]
fn fetch_is_blocked_while_required_key_is_blank() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(None, None, ctx)
        });

        modal.update(&mut app, |modal, ctx| {
            type_into(&modal.endpoint_url_editor, "https://ai.etna.io", ctx);
            assert!(!modal.can_fetch_models(ctx));
            type_into(&modal.api_key_editor, "k", ctx);
            assert!(modal.can_fetch_models(ctx));
            modal.handle_action(
                &CustomEndpointModalAction::SetPreset(SelfHostedPreset::Ollama),
                ctx,
            );
            type_into(&modal.api_key_editor, "", ctx);
            assert!(modal.can_fetch_models(ctx));
        });
    })
}

#[test]
fn apply_fetched_models_keeps_rows_with_alias_only() {
    App::test((), |mut app| async move {
        init_modal_test_models(&mut app);
        let (_window_id, modal) = app.add_window(WindowStyle::NotStealFocus, move |ctx| {
            CustomEndpointModal::new(None, None, ctx)
        });

        modal.update(&mut app, |modal, ctx| {
            type_into(&modal.model_rows[0].alias_editor, "Mine", ctx);
            modal.apply_fetched_models(vec!["b".to_string()], ctx);
            assert_eq!(
                row_pairs(modal, ctx),
                [
                    (String::new(), Some("Mine".to_string())),
                    ("b".to_string(), None)
                ]
            );
        });
    })
}
