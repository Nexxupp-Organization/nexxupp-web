//! Live calendar WebSocket client (nexxupp-backend `/calendar/calendars/{id}/ws`).
//!
//! Auth: short-lived `POST /me/ws-ticket` then `?ticket=` (never put the OAuth JWT in the URL).

use std::collections::HashMap;

use leptos::prelude::*;
use leptos::task::spawn_local;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{MessageEvent, WebSocket};

use crate::api::{
    ApiClient, WsInboundMessage, WsOutboundMessage, calendar_ws_url_with_ticket, ws_api_base_url,
};
use crate::oauth;

/// Presence + realtime refresh state shared across the calendar page.
#[derive(Clone, Copy)]
pub struct CalendarRealtime {
    /// User IDs currently online on the focused calendar (merged across sockets).
    pub online_user_ids: RwSignal<Vec<String>>,
    /// Bumped when a remote calendar notification arrives (reload events).
    pub remote_tick: RwSignal<u32>,
    /// Last human-readable realtime status (for tools / debug).
    pub status: RwSignal<String>,
    /// True when at least one socket is open.
    pub connected: RwSignal<bool>,
}

impl CalendarRealtime {
    pub fn provide() -> Self {
        let ctx = Self {
            online_user_ids: RwSignal::new(Vec::new()),
            remote_tick: RwSignal::new(0),
            status: RwSignal::new(String::new()),
            connected: RwSignal::new(false),
        };
        provide_context(ctx);
        ctx
    }
}

struct LiveSockets {
    sockets: HashMap<String, WebSocket>,
    /// Keep closures alive for the lifetime of each socket.
    #[allow(clippy::type_complexity)]
    guards: Vec<Closure<dyn FnMut(MessageEvent)>>,
    open_guards: Vec<Closure<dyn FnMut(web_sys::Event)>>,
    close_guards: Vec<Closure<dyn FnMut(web_sys::CloseEvent)>>,
}

impl LiveSockets {
    fn new() -> Self {
        Self {
            sockets: HashMap::new(),
            guards: Vec::new(),
            open_guards: Vec::new(),
            close_guards: Vec::new(),
        }
    }

    fn clear(&mut self) {
        for (_, ws) in self.sockets.drain() {
            let _ = ws.close();
        }
        self.guards.clear();
        self.open_guards.clear();
        self.close_guards.clear();
    }
}

impl Drop for LiveSockets {
    fn drop(&mut self) {
        self.clear();
    }
}

/// Keep WebSocket rooms open for every visible calendar while live (not demo).
pub fn mount_calendar_realtime(
    rt: CalendarRealtime,
    visible_calendars: ReadSignal<Vec<String>>,
    is_demo: Memo<bool>,
    logged_in: ReadSignal<bool>,
) {
    // Local storage: WebSocket + Closure are !Send (browser main thread only).
    let bag = StoredValue::new_local(LiveSockets::new());
    // Bump generation so stale async ticket fetches don't open sockets after teardown.
    let generation = StoredValue::new(0u64);

    Effect::new(move |_| {
        let demo = is_demo.get();
        let logged = logged_in.get();
        let ids = visible_calendars.get();

        // Tear down previous sockets before opening new ones.
        bag.update_value(|b| b.clear());
        rt.connected.set(false);
        rt.online_user_ids.set(Vec::new());

        let run_id = generation.get_value().wrapping_add(1);
        generation.set_value(run_id);

        if demo || !logged || ids.is_empty() {
            rt.status.set(if demo {
                "Realtime off (demo)".to_string()
            } else if !logged {
                "Realtime off (signed out)".to_string()
            } else {
                "Realtime off (no calendar)".to_string()
            });
            return;
        }

        if oauth::load_tokens().is_none() {
            rt.status.set("Realtime off (no token)".to_string());
            return;
        }

        rt.status.set("Realtime requesting tickets…".to_string());

        // Direct backend base (not Trunk `/api` proxy — WS upgrade fails there).
        let base = ws_api_base_url();
        let api = ApiClient::new();

        spawn_local(async move {
            let mut next = LiveSockets::new();
            let mut opened = 0usize;
            let mut last_err: Option<String> = None;

            for cal_id in ids {
                // Drop if a newer effect run replaced us.
                if generation.get_value() != run_id {
                    next.clear();
                    return;
                }

                // One single-use ticket per socket (each WS upgrade is a separate request).
                let ticket = match api.me_ws_ticket().await {
                    Ok(t) => t.ticket,
                    Err(e) => {
                        last_err = Some(format!("{e}"));
                        continue;
                    }
                };

                if generation.get_value() != run_id {
                    next.clear();
                    return;
                }

                let url = calendar_ws_url_with_ticket(&base, &cal_id, Some(&ticket));
                let Ok(ws) = WebSocket::new(&url) else {
                    last_err = Some("WebSocket constructor failed".to_string());
                    continue;
                };
                ws.set_binary_type(web_sys::BinaryType::Arraybuffer);

                let rt_msg = rt;
                let ws_for_msg = ws.clone();
                let on_message = Closure::wrap(Box::new(move |ev: MessageEvent| {
                    let Some(text) = ev.data().as_string() else {
                        return;
                    };
                    handle_ws_text(&text, rt_msg, &ws_for_msg);
                }) as Box<dyn FnMut(MessageEvent)>);
                ws.set_onmessage(Some(on_message.as_ref().unchecked_ref()));

                let rt_open = rt;
                let cal_open = cal_id.clone();
                let ws_open = ws.clone();
                let on_open = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
                    rt_open.connected.set(true);
                    rt_open
                        .status
                        .set(format!("Realtime connected ({cal_open})"));
                    if let Ok(payload) = serde_json::to_string(&WsInboundMessage::Subscribe) {
                        let _ = ws_open.send_with_str(&payload);
                    }
                }) as Box<dyn FnMut(web_sys::Event)>);
                ws.set_onopen(Some(on_open.as_ref().unchecked_ref()));

                let rt_close = rt;
                let on_close = Closure::wrap(Box::new(move |_ev: web_sys::CloseEvent| {
                    rt_close.status.set("Realtime disconnected".to_string());
                })
                    as Box<dyn FnMut(web_sys::CloseEvent)>);
                ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));

                next.guards.push(on_message);
                next.open_guards.push(on_open);
                next.close_guards.push(on_close);
                next.sockets.insert(cal_id, ws);
                opened += 1;
            }

            if generation.get_value() != run_id {
                next.clear();
                return;
            }

            bag.set_value(next);

            if opened == 0 {
                rt.status.set(match last_err {
                    Some(e) => format!("Realtime failed: {e}"),
                    None => "Realtime failed to open sockets".to_string(),
                });
            } else {
                rt.status
                    .set(format!("Realtime connecting ({opened} calendar(s))…"));
            }
        });
    });
}

fn handle_ws_text(text: &str, rt: CalendarRealtime, ws: &WebSocket) {
    if let Ok(msg) = serde_json::from_str::<WsOutboundMessage>(text) {
        match msg {
            WsOutboundMessage::Notification(n) => {
                rt.remote_tick.update(|t| *t = t.wrapping_add(1));
                let who = if n.actor_email.is_empty() {
                    "someone".to_string()
                } else {
                    n.actor_email
                };
                rt.status
                    .set(format!("{}: {} ({})", n.notification_type, n.message, who));
            }
            WsOutboundMessage::OnlineMembers { user_ids } => {
                rt.online_user_ids.set(user_ids);
            }
            WsOutboundMessage::Ping { timestamp } => {
                let pong = WsInboundMessage::Pong {
                    timestamp: Some(timestamp),
                };
                if let Ok(payload) = serde_json::to_string(&pong) {
                    let _ = ws.send_with_str(&payload);
                }
            }
            WsOutboundMessage::Subscribed { calendar_id } => {
                rt.status.set(format!("Subscribed to {calendar_id}"));
            }
            WsOutboundMessage::Typing { user_id, active } => {
                rt.status.set(format!(
                    "Typing {} ({})",
                    user_id,
                    if active { "start" } else { "stop" }
                ));
            }
            WsOutboundMessage::Error { code, message } => {
                rt.status.set(format!("WS error {code}: {message}"));
            }
        }
        return;
    }

    // Fallback: any non-empty payload still triggers a soft refresh.
    if !text.is_empty() {
        rt.remote_tick.update(|t| *t = t.wrapping_add(1));
    }
}
