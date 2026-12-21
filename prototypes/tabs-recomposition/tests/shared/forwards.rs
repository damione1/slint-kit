// SPDX-License-Identifier: GPL-3.0-or-later
//! The two forwards an application writes on each tab and that no kit suite
//! reaches: a pressed tab proposing itself, and a focused tab handing its
//! navigation keys back to the list. Each test fails when its forward is removed.
use crate::TabsPanelsFixture;
use i_slint_backend_testing::{
    AccessibleRole, ElementQuery, TestingBackend, TestingBackendOptions,
};
use slint::{
    ComponentHandle, LogicalPosition,
    platform::{Key, PointerEventButton, WindowEvent},
};
use slint_kit::{Choices, SelectOption};
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Destination {
    Profile,
    Settings,
}

fn fixture() -> (TabsPanelsFixture, Rc<Choices<Destination>>) {
    slint::platform::set_platform(Box::new(TestingBackend::new(TestingBackendOptions {
        mock_time: true,
        renderer_name: Some("software".into()),
        ..Default::default()
    })))
    .unwrap();
    let app = TabsPanelsFixture::new().unwrap();
    slint_kit::install(&app);
    let choices = Rc::new(
        Choices::from_options(vec![
            SelectOption::new(Destination::Profile, "Profile"),
            SelectOption::new(Destination::Settings, "Settings"),
        ])
        .unwrap(),
    );
    app.set_options(choices.model());
    app.set_profile(choices.selection(&Destination::Profile).unwrap());
    app.set_settings(choices.selection(&Destination::Settings).unwrap());
    app.set_selected(choices.selection(&Destination::Profile).unwrap());
    app.show().unwrap();
    settle(&app);
    (app, choices)
}

fn settle(app: &TabsPanelsFixture) {
    slint::platform::update_timers_and_animations();
    app.window().take_snapshot().unwrap();
}

fn tab_center(app: &TabsPanelsFixture, label: &str) -> LogicalPosition {
    let tab = ElementQuery::from_root(app)
        .match_accessible_role(AccessibleRole::Tab)
        .find_all()
        .into_iter()
        .find(|tab| tab.accessible_label().as_deref() == Some(label))
        .unwrap_or_else(|| panic!("tab {label}"));
    let (position, size) = (tab.absolute_position(), tab.size());
    LogicalPosition::new(position.x + size.width / 2., position.y + size.height / 2.)
}

fn press(app: &TabsPanelsFixture, position: LogicalPosition) {
    app.window()
        .dispatch_event(WindowEvent::PointerMoved { position });
    app.window().dispatch_event(WindowEvent::PointerPressed {
        position,
        button: PointerEventButton::Left,
    });
    settle(app);
}

fn release(app: &TabsPanelsFixture, position: LogicalPosition) {
    app.window().dispatch_event(WindowEvent::PointerReleased {
        position,
        button: PointerEventButton::Left,
    });
    settle(app);
}

#[test]
fn a_clicked_tab_proposes_itself_and_returns_focus_to_the_list() {
    let (app, choices) = fixture();
    let settings = choices.selection(&Destination::Settings).unwrap();
    let target = tab_center(&app, "Settings");
    press(&app, target);
    release(&app, target);
    assert_eq!(
        app.get_tabs_state().selected.token,
        settings.token,
        "the click selects the tab"
    );
    assert!(app.get_settings_active(), "its panel becomes active");
    assert!(app.get_tabs_focused(), "focus returns to the list");
}

#[test]
fn a_focused_tab_hands_its_navigation_keys_back_to_the_list() {
    let (app, choices) = fixture();
    let settings = choices.selection(&Destination::Settings).unwrap();
    let target = tab_center(&app, "Profile");
    // A held press leaves the focus on the tab itself.
    press(&app, target);
    assert!(!app.get_tabs_focused(), "the pressed tab holds the focus");
    app.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::RightArrow.into(),
    });
    app.window().dispatch_event(WindowEvent::KeyReleased {
        text: Key::RightArrow.into(),
    });
    settle(&app);
    assert!(app.get_tabs_focused(), "the key returns focus to the list");
    assert_eq!(
        app.get_tabs_state().active.token,
        settings.token,
        "and the list navigates"
    );
    release(&app, target);
}
