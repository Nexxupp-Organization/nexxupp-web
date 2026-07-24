use gloo_timers::future::TimeoutFuture;
use js_sys::Date;

/// Minimum skeleton display time so fast API responses do not flash.
pub const MIN_SKELETON_MS: u32 = 340;

pub fn loading_started() -> f64 {
    Date::now()
}

pub async fn await_min_skeleton(started: f64) {
    let elapsed = (Date::now() - started) as u32;
    if elapsed < MIN_SKELETON_MS {
        TimeoutFuture::new(MIN_SKELETON_MS - elapsed).await;
    }
}
