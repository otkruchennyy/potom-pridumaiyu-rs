mod application;
mod error;
mod log;

fn main() {
    let (guard, log_error) = match log::init() {
        Ok(guard) => (Some(guard), None),
        Err(e) => (None, Some(e)),
    };
    let _guard = guard;

    application::app::run(log_error);
}
