// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use slint::{
    ComponentHandle,
    platform::{Key, PointerEventButton, WindowEvent},
};
use std::{cell::RefCell, rc::Rc, time::Duration};

fn bars(window: &impl ComponentHandle) -> Vec<ElementHandle> {
    ElementQuery::from_root(window)
        .match_type_name("WaveformBar")
        .find_all()
}

fn tick(times: u32) {
    for _ in 0..times {
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(33));
        slint::platform::update_timers_and_animations();
    }
}

fn heights(window: &impl ComponentHandle) -> Vec<f32> {
    bars(window).iter().map(|bar| bar.size().height).collect()
}

fn init() {
    thread_local!(static READY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });
    if !READY.replace(true) {
        i_slint_backend_testing::init_no_event_loop();
    }
}

fn waveform(reduced_motion: bool) -> WaveformFixture {
    init();
    let window = WaveformFixture::new().unwrap();
    slint_kit::install(&window);
    let mut theme = window.get_theme();
    theme.reduced_motion = reduced_motion;
    window.set_theme(theme);
    window.show().unwrap();
    window
}

#[test]
fn the_waveform_draws_one_bar_per_count_centred_and_hidden_from_assistive_technology() {
    let window = waveform(false);
    let drawn = bars(&window);
    assert_eq!(drawn.len(), 52);
    assert!(drawn.iter().all(|bar| bar.size().width == 3.));
    assert_eq!(window.get_waveform_height(), 32.);
    let strip = 52. * 3. + 51. * 2.;
    let root = ElementQuery::from_root(&window)
        .match_inherits("KitLevelWaveform")
        .find_first()
        .unwrap();
    assert_eq!(root.accessible_role(), Some(AccessibleRole::None));
    let first = drawn[0].absolute_position().x - root.absolute_position().x;
    assert_eq!(first, (window.get_waveform_width() - strip) / 2.);
    window.set_bar_count(0);
    assert!(bars(&window).is_empty());
}

#[test]
fn the_shown_level_eases_toward_the_input_level_while_running() {
    let window = waveform(false);
    assert_eq!(window.get_shown_level(), 0.);
    tick(1);
    assert!((window.get_shown_level() - 0.15).abs() < 1e-4);
    tick(40);
    assert!((window.get_shown_level() - 0.5).abs() < 0.01);
    window.set_level(4.);
    tick(60);
    assert!((window.get_shown_level() - 1.).abs() < 0.01);
}

#[test]
fn a_stopped_waveform_is_inert() {
    let window = waveform(false);
    tick(5);
    window.set_running(false);
    slint::platform::update_timers_and_animations();
    let level = window.get_shown_level();
    let shape = heights(&window);
    window.set_level(1.);
    tick(30);
    assert_eq!(window.get_shown_level(), level);
    assert_eq!(heights(&window), shape);
    window.set_running(true);
    tick(2);
    assert!(window.get_shown_level() > level);
}

#[test]
fn bars_travel_unless_motion_is_reduced() {
    let window = waveform(false);
    tick(4);
    let before = heights(&window);
    tick(6);
    assert_ne!(heights(&window), before);
    assert!(
        heights(&window)
            .iter()
            .all(|height| (1.6..=28.0).contains(height))
    );

    let still = waveform(true);
    tick(80);
    let settled = heights(&still);
    tick(7);
    assert!(
        heights(&still)
            .iter()
            .zip(&settled)
            .all(|(now, then)| (now - then).abs() < 0.01)
    );
    assert!(
        settled
            .iter()
            .all(|height| (height - settled[0]).abs() < 0.01)
    );
}

type Seeks = Rc<RefCell<Vec<f32>>>;

fn seek() -> (SeekFixture, Seeks, Seeks) {
    i_slint_backend_testing::init_no_event_loop();
    let window = SeekFixture::new().unwrap();
    slint_kit::install(&window);
    let requested = Seeks::default();
    let previewed = Seeks::default();
    window.on_seek_requested({
        let requested = requested.clone();
        move |fraction| requested.borrow_mut().push(fraction)
    });
    window.on_seek_preview({
        let previewed = previewed.clone();
        move |fraction| previewed.borrow_mut().push(fraction)
    });
    window.show().unwrap();
    (window, requested, previewed)
}

fn pointer(
    window: &SeekFixture,
    event: impl FnOnce(slint::LogicalPosition) -> WindowEvent,
    x: f32,
) {
    window
        .window()
        .dispatch_event(event(slint::LogicalPosition::new(x, 24.)));
}

fn press(window: &SeekFixture, x: f32) {
    pointer(
        window,
        |position| WindowEvent::PointerPressed {
            position,
            button: PointerEventButton::Left,
        },
        x,
    );
}

fn drag(window: &SeekFixture, x: f32) {
    pointer(window, |position| WindowEvent::PointerMoved { position }, x);
}

fn release(window: &SeekFixture, x: f32) {
    pointer(
        window,
        |position| WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        },
        x,
    );
}

fn key(window: &SeekFixture, key: Key) {
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: key.into() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: key.into() });
}

#[test]
fn the_overview_is_a_named_slider_with_a_position_value() {
    let (window, ..) = seek();
    let root = ElementQuery::from_root(&window)
        .match_inherits("KitWaveformSeek")
        .find_first()
        .unwrap();
    assert_eq!(root.accessible_role(), Some(AccessibleRole::Slider));
    assert_eq!(
        root.accessible_label().as_deref(),
        Some("Playback position")
    );
    assert_eq!(root.accessible_value().as_deref(), Some("0:10"));
    assert_eq!(root.accessible_value_maximum(), Some(100.));
    assert_eq!(root.accessible_value_step(), Some(5.));
    assert_eq!(window.get_seek_height(), 48.);
    assert_eq!(window.get_shown_progress(), 0.25);
}

#[test]
fn the_played_and_unplayed_bars_split_at_the_progress_without_overlap() {
    let (window, ..) = seek();
    let strip = || {
        ElementQuery::from_root(&window)
            .match_type_name("BarStrip")
            .find_all()
    };
    let root = ElementQuery::from_root(&window)
        .match_inherits("KitWaveformSeek")
        .find_first()
        .unwrap();
    let spans = || -> Vec<(f32, f32)> {
        strip()
            .iter()
            .map(|part| {
                (
                    part.absolute_position().x - root.absolute_position().x,
                    part.size().width,
                )
            })
            .collect()
    };
    assert_eq!(spans(), [(0., 100.), (100., 300.)]);
    window.set_progress(1.);
    assert_eq!(spans(), [(0., 400.), (400., 0.)]);
    window.set_progress(0.);
    assert_eq!(spans(), [(0., 0.), (0., 400.)]);
}

#[test]
fn a_click_asks_for_the_clicked_fraction_once() {
    let (window, requested, previewed) = seek();
    press(&window, 100.);
    assert!(window.get_dragging());
    assert!(window.get_has_focus());
    release(&window, 100.);
    assert!(!window.get_dragging());
    assert_eq!(&*requested.borrow(), &[0.25]);
    assert_eq!(&*previewed.borrow(), &[0.25]);
}

#[test]
fn dragging_previews_each_position_and_commits_the_release_point() {
    let (window, requested, previewed) = seek();
    press(&window, 40.);
    drag(&window, 200.);
    assert_eq!(window.get_shown_progress(), 0.5);
    drag(&window, 600.);
    assert_eq!(window.get_shown_progress(), 1.);
    assert!(requested.borrow().is_empty());
    release(&window, 300.);
    assert_eq!(&*previewed.borrow(), &[0.1, 0.5, 1.]);
    assert_eq!(&*requested.borrow(), &[0.75]);
    assert_eq!(window.get_shown_progress(), 0.25);
}

#[test]
fn without_drag_seeking_only_a_release_inside_requests_a_seek() {
    let (window, requested, previewed) = seek();
    window.set_drag_seeking(false);
    press(&window, 100.);
    drag(&window, 300.);
    assert_eq!(window.get_shown_progress(), 0.25);
    release(&window, 300.);
    assert_eq!(&*requested.borrow(), &[0.75]);
    press(&window, 100.);
    release(&window, 900.);
    assert_eq!(requested.borrow().len(), 1);
    assert!(previewed.borrow().is_empty());
}

#[test]
fn arrow_home_and_end_keys_step_the_position() {
    let (window, requested, _) = seek();
    press(&window, 100.);
    release(&window, 100.);
    requested.borrow_mut().clear();
    key(&window, Key::RightArrow);
    key(&window, Key::LeftArrow);
    key(&window, Key::Home);
    key(&window, Key::End);
    let seen = requested.borrow().clone();
    assert_eq!(seen.len(), 4);
    assert!((seen[0] - 0.30).abs() < 1e-6);
    assert!((seen[1] - 0.20).abs() < 1e-6);
    assert_eq!(&seen[2..], &[0., 1.]);
    window.set_progress(0.99);
    requested.borrow_mut().clear();
    key(&window, Key::RightArrow);
    assert_eq!(&*requested.borrow(), &[1.]);
}

#[test]
fn a_disabled_overview_ignores_pointer_and_keyboard() {
    let (window, requested, previewed) = seek();
    window.set_disabled(true);
    press(&window, 100.);
    release(&window, 100.);
    key(&window, Key::RightArrow);
    assert!(requested.borrow().is_empty());
    assert!(previewed.borrow().is_empty());
    assert!(!window.get_has_focus());
}

#[test]
fn another_modal_layer_makes_the_overview_inert() {
    let (window, requested, _) = seek();
    window.invoke_open_modal();
    press(&window, 100.);
    release(&window, 100.);
    assert!(requested.borrow().is_empty());
    window.set_modal_layer(7);
    press(&window, 100.);
    release(&window, 100.);
    assert_eq!(requested.borrow().len(), 1);
    window.invoke_close_modal();
}

#[test]
fn the_overview_without_bars_draws_a_baseline_and_still_seeks() {
    let (window, requested, _) = seek();
    window.set_bars(0);
    press(&window, 200.);
    release(&window, 200.);
    assert_eq!(&*requested.borrow(), &[0.5]);
}

#[test]
fn a_pressed_seek_strip_shows_its_focus_ring_only_for_keyboard_input() {
    slint::platform::set_platform(Box::new(i_slint_backend_testing::TestingBackend::new(
        i_slint_backend_testing::TestingBackendOptions {
            mock_time: true,
            threading: false,
            renderer_name: Some("software".into()),
        },
    )))
    .unwrap();
    let window = SeekFixture::new().unwrap();
    slint_kit::install(&window);
    window.show().unwrap();
    // The ring is the strip's own border, so its top left pixels tell it apart.
    let edge = || {
        let frame = window.window().take_snapshot().expect("rendered frame");
        frame.as_slice()[..frame.width() as usize * 2].to_vec()
    };
    let unfocused = edge();
    press(&window, 100.);
    release(&window, 100.);
    assert!(window.get_has_focus());
    assert!(edge() == unfocused, "a pointer press paints no ring");
    key(&window, Key::RightArrow);
    assert!(edge() != unfocused, "a key paints the ring");
}
