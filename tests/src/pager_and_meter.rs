// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use slint::{
    ComponentHandle,
    platform::{Key, PointerEventButton, WindowEvent},
};
use std::{cell::RefCell, rc::Rc};

fn pager() -> (PagerFixture, Rc<RefCell<Vec<i32>>>) {
    i_slint_backend_testing::init_no_event_loop();
    let window = PagerFixture::new().unwrap();
    slint_kit::install(&window);
    let mut theme = window.get_theme();
    theme.reduced_motion = true;
    window.set_theme(theme);
    let pages = Rc::new(RefCell::new(Vec::new()));
    let observed = pages.clone();
    window.on_activated(move |page| observed.borrow_mut().push(page));
    window.show().unwrap();
    (window, pages)
}

fn elements(window: &impl ComponentHandle, name: &'static str) -> Vec<ElementHandle> {
    ElementQuery::from_root(window)
        .match_type_name(name)
        .find_all()
}

fn press(window: &PagerFixture, element: &ElementHandle) {
    let origin = element.absolute_position();
    let size = element.size();
    let position =
        slint::LogicalPosition::new(origin.x + size.width / 2., origin.y + size.height / 2.);
    window.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased {
            position,
            button: PointerEventButton::Left,
        });
}

fn settle() {
    slint::platform::update_timers_and_animations();
}

#[test]
fn the_current_page_is_a_wider_pill_and_a_static_pager_has_no_controls() {
    let (window, pages) = pager();
    settle();
    let marks = elements(&window, "PagerMark");
    assert_eq!(marks.len(), 4);
    let widths: Vec<f32> = marks.iter().map(|mark| mark.size().width).collect();
    assert_eq!(widths, [8., 22., 8., 8.]);
    assert!(marks.iter().all(|mark| mark.size().height == 8.));
    assert!(elements(&window, "PagerButton").is_empty());
    assert_eq!(window.get_pager_height(), 8.);
    assert_eq!(window.get_pager_width(), 480. - 32.);
    let root = ElementQuery::from_root(&window)
        .match_inherits("KitPager")
        .find_first()
        .unwrap();
    assert_eq!(root.accessible_label().as_deref(), Some("Setup progress"));
    assert_eq!(
        root.accessible_description().as_deref(),
        Some("Page 2 of 4")
    );
    assert_eq!(root.accessible_role(), Some(AccessibleRole::Groupbox));
    assert!(pages.borrow().is_empty());
}

#[test]
fn the_pill_follows_the_index_and_the_index_is_clamped() {
    let (window, _) = pager();
    window.set_index(3);
    settle();
    settle();
    let widths: Vec<f32> = elements(&window, "PagerMark")
        .iter()
        .map(|mark| mark.size().width)
        .collect();
    assert_eq!(widths, [8., 8., 8., 22.]);
    window.set_index(40);
    window.set_count(3);
    settle();
    settle();
    let widths: Vec<f32> = elements(&window, "PagerMark")
        .iter()
        .map(|mark| mark.size().width)
        .collect();
    assert_eq!(widths, [8., 8., 22.]);
    window.set_count(0);
    settle();
    assert!(elements(&window, "PagerMark").is_empty());
}

#[test]
fn an_interactive_pager_asks_for_the_pressed_page_and_ignores_the_current_one() {
    let (window, pages) = pager();
    window.set_interactive(true);
    settle();
    let buttons = elements(&window, "PagerButton");
    assert_eq!(buttons.len(), 4);
    let names: Vec<_> = buttons
        .iter()
        .map(|button| button.accessible_label().unwrap().to_string())
        .collect();
    assert_eq!(
        names,
        ["Page 1 of 4", "Page 2 of 4", "Page 3 of 4", "Page 4 of 4"]
    );
    assert_eq!(
        buttons[1].accessible_description().as_deref(),
        Some("Current page")
    );
    assert_eq!(buttons[1].size().height, 24.);
    press(&window, &buttons[2]);
    press(&window, &buttons[1]);
    press(&window, &buttons[0]);
    assert_eq!(&*pages.borrow(), &[2, 0]);
}

#[test]
fn an_interactive_pager_is_reachable_and_operable_from_the_keyboard() {
    let (window, pages) = pager();
    window.set_interactive(true);
    settle();
    for key in [Key::Tab, Key::Tab, Key::Tab, Key::Space] {
        window
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: key.into() });
        window
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: key.into() });
    }
    assert_eq!(&*pages.borrow(), &[2]);
}

fn meter() -> LevelMeterFixture {
    i_slint_backend_testing::init_no_event_loop();
    let window = LevelMeterFixture::new().unwrap();
    slint_kit::install(&window);
    window.show().unwrap();
    window
}

#[test]
fn a_meter_draws_its_bars_with_the_level_lighting_a_leading_share() {
    let window = meter();
    let bars = elements(&window, "MeterBar");
    assert_eq!(bars.len(), 27);
    assert_eq!(window.get_lit_count(), 17);
    assert_eq!(window.get_meter_width(), 27. * 3. + 26. * 2.);
    assert_eq!(window.get_meter_height(), 25.);
    assert!(bars.iter().all(|bar| bar.size().width == 3.));
    let root = ElementQuery::from_root(&window)
        .match_inherits("KitLevelMeter")
        .find_first()
        .unwrap();
    assert_eq!(root.accessible_label().as_deref(), Some("Input level"));
    assert_eq!(root.accessible_value().as_deref(), Some("63%"));
    assert_eq!(
        root.accessible_role(),
        Some(AccessibleRole::ProgressIndicator)
    );
}

#[test]
fn bar_heights_follow_the_levels_and_are_clamped() {
    let window = meter();
    let heights: Vec<f32> = elements(&window, "MeterBar")
        .iter()
        .take(6)
        .map(|bar| bar.size().height)
        .collect();
    assert_eq!(heights, [10., 17.5, 25., 25., 10., 10.]);
}

#[test]
fn the_level_and_bar_count_are_clamped() {
    let window = meter();
    window.set_level(4.);
    assert_eq!(window.get_lit_count(), 27);
    window.set_level(-1.);
    assert_eq!(window.get_lit_count(), 0);
    window.set_level(0.5);
    window.set_bar_count(5);
    assert_eq!(window.get_lit_count(), 3);
    assert_eq!(elements(&window, "MeterBar").len(), 5);
    assert_eq!(window.get_meter_width(), 5. * 3. + 4. * 2.);
    window.set_bar_count(0);
    assert_eq!(window.get_lit_count(), 0);
    assert!(elements(&window, "MeterBar").is_empty());
}
