//! HTML5 drag-and-drop list reordering (adapted from [rust-ui](https://rust-ui.com/docs/components/drag-and-drop)).

use leptos::prelude::*;
use leptos::wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::{DragEvent, Element, HtmlElement};

/// Outer wrapper — delegates drag events on `document` after hydration.
#[component]
pub fn Draggable(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    Effect::new(move |_| {
        let Some(document) = window().document() else {
            return;
        };

        let dragstart = Closure::<dyn Fn(DragEvent)>::new(|e: DragEvent| {
            let Some(target) = e.target() else {
                return;
            };
            let Some(el) = target.dyn_ref::<HtmlElement>() else {
                return;
            };
            if el.class_list().contains("draggable") {
                let _ = el.class_list().add_1("dragging");
                if let Some(id) = el.get_attribute("data-drag-id") {
                    let _ = e.data_transfer().and_then(|dt| {
                        let _ = dt.set_data("text/plain", &id);
                        Some(())
                    });
                }
            }
        });
        let _ = document.add_event_listener_with_callback(
            "dragstart",
            dragstart.as_ref().unchecked_ref(),
        );
        dragstart.forget();

        let dragend = Closure::<dyn Fn(DragEvent)>::new(|e: DragEvent| {
            let Some(target) = e.target() else {
                return;
            };
            let Some(el) = target.dyn_ref::<HtmlElement>() else {
                return;
            };
            if el.class_list().contains("draggable") {
                let _ = el.class_list().remove_1("dragging");
            }
        });
        let _ = document.add_event_listener_with_callback(
            "dragend",
            dragend.as_ref().unchecked_ref(),
        );
        dragend.forget();

        let dragover = Closure::<dyn Fn(DragEvent)>::new(move |e: DragEvent| {
            let Some(target) = e.target() else {
                return;
            };
            let Some(el) = target.dyn_ref::<Element>() else {
                return;
            };
            let Ok(Some(container)) = el.closest(".draggable__container") else {
                return;
            };
            e.prevent_default();

            let Some(doc) = window().document() else {
                return;
            };
            let Ok(Some(dragging)) = doc.query_selector(".dragging") else {
                return;
            };

            let after = get_drag_after_element(&container, f64::from(e.client_y()));
            if let Some(after_el) = after {
                let _ = container.insert_before(
                    dragging.unchecked_ref(),
                    Some(after_el.unchecked_ref()),
                );
            } else {
                let _ = container.append_child(dragging.unchecked_ref());
            }
        });
        let _ = document.add_event_listener_with_callback(
            "dragover",
            dragover.as_ref().unchecked_ref(),
        );
        dragover.forget();
    });

    let merged = if class.is_empty() {
        "flex flex-col gap-2 w-full".to_string()
    } else {
        format!("flex flex-col gap-2 w-full {class}")
    };

    view! {
        <div class=merged data-name="Draggable">
            {children()}
        </div>
    }
}

/// Drop zone for [`DraggableItem`] children.
#[component]
pub fn DraggableZone(#[prop(into, optional)] class: String, children: Children) -> impl IntoView {
    let merged = if class.is_empty() {
        "draggable__container flex flex-col gap-2".to_string()
    } else {
        format!("draggable__container flex flex-col gap-2 {class}")
    };
    view! {
        <div class=merged data-name="DraggableZone">
            {children()}
        </div>
    }
}

#[component]
pub fn DraggableItem(
    #[prop(into)] drag_id: String,
    #[prop(into, optional)] class: String,
    children: Children,
) -> impl IntoView {
    let merged = if class.is_empty() {
        "draggable cursor-grab active:cursor-grabbing rounded-xl border border-line bg-canvas px-3 py-2.5 transition-opacity [&.dragging]:opacity-50".to_string()
    } else {
        format!(
            "draggable cursor-grab active:cursor-grabbing rounded-xl border border-line bg-canvas px-3 py-2.5 transition-opacity [&.dragging]:opacity-50 {class}"
        )
    };
    view! {
        <div
            class=merged
            draggable="true"
            tabindex="0"
            data-drag-id=drag_id
            data-name="DraggableItem"
        >
            {children()}
        </div>
    }
}

fn get_drag_after_element(container: &Element, y: f64) -> Option<HtmlElement> {
    let items = container.query_selector_all(".draggable:not(.dragging)").ok()?;

    let mut closest_offset = f64::NEG_INFINITY;
    let mut closest: Option<HtmlElement> = None;

    for i in 0..items.length() {
        let Some(node) = items.get(i) else {
            continue;
        };
        let Ok(el) = node.dyn_into::<HtmlElement>() else {
            continue;
        };
        let rect = el.get_bounding_client_rect();
        let offset = y - rect.top() - rect.height() / 2.0;
        if offset < 0.0 && offset > closest_offset {
            closest_offset = offset;
            closest = Some(el);
        }
    }

    closest
}