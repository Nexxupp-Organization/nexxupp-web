//! Calendar API — `/calendar/*` (requires calendar product + auth cookie).

mod ai;
mod attendees;
mod calendars;
mod events;
mod exceptions;
mod ics;
mod invites;
mod members;
mod reminders;
mod share;
mod types;

pub use ics::calendar_ws_url;
pub use types::*;