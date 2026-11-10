// SPDX-License-Identifier: GPL-3.0-or-later
mod registration;
slint::include_modules!();
fn main() -> Result<(), slint::PlatformError> {
    let app = App::new()?;
    slint_kit::install(&app);
    let form = registration::Registration::bind(&app);
    app.on_send_form(slint_kit::action(&app, move |app| {
        if let Ok(submission) = form.submit() {
            app.set_result(submission.payload.receipt().into());
            form.finish(submission.ticket, vec![]);
        }
    }));
    slint::ComponentHandle::run(&app)
}
