// SPDX-License-Identifier: GPL-3.0-or-later
use slint::ComponentHandle;
use slint_kit::action;
mod registration;
use registration::Registration;
slint::include_modules!();
fn main() -> Result<(), slint::PlatformError> {
    let app = App::new()?;
    slint_kit::install(&app);
    let form = Registration::bind(&app);
    app.on_send_form(action(&app, move |app| {
        if let Ok(submission) = form.submit() {
            app.set_result(submission.payload.receipt().into());
            form.finish(submission.ticket, vec![]);
        }
    }));
    app.run()
}
