// SPDX-License-Identifier: GPL-3.0-or-later
use super::{App, RegistrationField};
use slint_kit::{
    CivilDate, EmailAddress, FieldSpec, FormBinding, FormFieldPorts, TextValue, TypedFormBinding,
    ui::CheckState,
};
pub struct Registration {
    pub name: TextValue,
    pub email: EmailAddress,
    pub birth: CivilDate,
    pub consent: bool,
}
impl Registration {
    pub fn receipt(&self) -> String {
        format!(
            "Registered {} ({}, {}, {})",
            self.email.as_str(),
            self.name.as_str(),
            self.birth.iso_string(),
            self.consent
        )
    }
    pub fn bind(app: &App) -> TypedFormBinding<App, RegistrationField, Self> {
        let form = FormBinding::new(app, |app: &App, view| {
            app.set_valid(view.valid);
            app.set_dirty(view.dirty);
            app.set_submitting(view.submitting);
            app.set_errors(view.errors);
        });
        let name = form
            .bind_required(
                RegistrationField::Name,
                FieldSpec::text(),
                App::get_name_candidate,
                FormFieldPorts {
                    snapshot: App::get_name_field,
                    report: App::invoke_report_name,
                    focus: App::invoke_focus_name,
                    reset: App::invoke_reset_name,
                    set_error: App::set_name_error,
                },
                |_| "Check name".into(),
            )
            .unwrap();
        let email = form
            .bind_required(
                RegistrationField::Email,
                FieldSpec::email(),
                App::get_email_candidate,
                FormFieldPorts {
                    snapshot: App::get_email_field,
                    report: App::invoke_report_email,
                    focus: App::invoke_focus_email,
                    reset: App::invoke_reset_email,
                    set_error: App::set_email_error,
                },
                |_| "Check email".into(),
            )
            .unwrap();
        let birth = form
            .bind_required(
                RegistrationField::Birth,
                FieldSpec::date(),
                App::get_birth_candidate,
                FormFieldPorts {
                    snapshot: App::get_birth_field,
                    report: App::invoke_report_birth,
                    focus: App::invoke_focus_birth,
                    reset: App::invoke_reset_birth,
                    set_error: App::set_birth_error,
                },
                |_| "Check birth".into(),
            )
            .unwrap();
        let consent = form
            .bind_value(
                RegistrationField::Consent,
                FormFieldPorts {
                    snapshot: App::get_consent_field,
                    report: App::invoke_report_consent,
                    focus: App::invoke_focus_consent,
                    reset: App::invoke_reset_consent,
                    set_error: App::set_consent_error,
                },
                |app| match app.get_consent_state() {
                    CheckState::Checked => true,
                    CheckState::Unchecked | CheckState::Mixed => false,
                },
            )
            .unwrap();
        form.set_focus_fallback(App::invoke_focus_form);
        let validate = form.clone();
        app.on_validate_form(move || validate.report_validity());
        let edited = form.clone();
        app.on_field_edited(move |field| edited.field_edited(&field));
        let reset = form.clone();
        app.on_reset_form(move || reset.reset());
        let focus = form.clone();
        app.on_focus_error(move |target| {
            focus.focus_target(&target);
        });
        form.with_schema(name.zip(email).zip(birth.zip(consent)).map(
            |((name, email), (birth, consent))| Self {
                name,
                email,
                birth,
                consent,
            },
        ))
    }
}
