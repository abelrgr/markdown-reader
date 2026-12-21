//! Images (and diagrams) shown large over the window, with the document's others to go through:
//! the wheel zooms towards the pointer, dragging moves the picture, a double click switches between
//! fitting and close up, and the arrows (or the thumbnails) change picture.

use super::Icon;
use crate::state::AppState;
use dioxus::prelude::*;
use mdr_core::T;
use std::rc::Rc;

/// One picture of the document.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct GalleryItem {
    pub src: String,
    #[serde(default)]
    pub caption: String,
}

/// The document's pictures and the one shown first.
#[derive(Clone, Debug, PartialEq)]
pub struct Gallery {
    pub items: Vec<GalleryItem>,
    pub index: usize,
}

const MIN: f64 = 0.5;
const MAX: f64 = 10.0;

#[component]
pub fn Lightbox(gallery: Gallery) -> Element {
    let app = use_context::<AppState>();
    let n = gallery.items.len();
    let mut index = use_signal(|| gallery.index);
    let mut zoom = use_signal(|| 1.0f64);
    let mut pos = use_signal(|| (0.0f64, 0.0f64));
    let mut stage = use_signal(|| None::<Rc<MountedData>>);
    let mut rect = use_signal(|| None::<(f64, f64, f64, f64)>);
    let mut drag = use_signal(|| None::<(f64, f64, f64, f64)>);
    let mut dragged = use_signal(|| false);
    let close = move || {
        let mut l = app.lightbox;
        l.set(None);
    };
    let refresh = move || {
        if let Some(el) = stage() {
            spawn(async move {
                if let Ok(r) = el.get_client_rect().await {
                    rect.set(Some((r.origin.x, r.origin.y, r.size.width, r.size.height)));
                }
            });
        }
    };
    // Zooms to `z1`, keeping the point at (cx, cy) on screen where it is.
    let mut zoom_at = move |z1: f64, cx: f64, cy: f64| {
        let z0 = zoom();
        let z1 = z1.clamp(MIN, MAX);
        let (x, y) = pos();
        let (u, v) = match rect() {
            Some((rx, ry, rw, rh)) => (cx - (rx + rw / 2.0), cy - (ry + rh / 2.0)),
            None => (0.0, 0.0),
        };
        let k = z1 / z0;
        pos.set((u - (u - x) * k, v - (v - y) * k));
        zoom.set(z1);
        if (z1 - 1.0).abs() < 0.001 {
            pos.set((0.0, 0.0));
        }
    };
    let mut center_zoom = move |z1: f64| {
        let (cx, cy) = rect()
            .map(|(rx, ry, rw, rh)| (rx + rw / 2.0, ry + rh / 2.0))
            .unwrap_or_default();
        zoom_at(z1, cx, cy);
    };
    // Another picture starts fitted.
    let mut go = move |i: usize| {
        if i < n && i != index() {
            index.set(i);
            zoom.set(1.0);
            pos.set((0.0, 0.0));
        }
    };
    let i = index().min(n.saturating_sub(1));
    let Some(item) = gallery.items.get(i).cloned() else {
        return rsx! {};
    };
    let src = item.src.clone();
    let caption = if item.caption.is_empty() && src.starts_with("data:image/svg+xml") {
        app.t(T::MermaidDiagram).to_string()
    } else {
        item.caption.clone()
    };
    let z = zoom();
    let (x, y) = pos();
    let is_diagram = src.starts_with("data:image/svg+xml");
    let style = format!("transform: translate({x:.1}px, {y:.1}px) scale({z:.3})");
    rsx! {
        div {
            class: "lightbox",
            tabindex: "0",
            onmounted: move |e| async move {
                let _ = e.set_focus(true).await;
            },
            onkeydown: move |e| {
                match e.key().to_string().as_str() {
                    "ArrowRight" | "PageDown" => go((index() + 1).min(n - 1)),
                    "ArrowLeft" | "PageUp" => go(index().saturating_sub(1)),
                    "Home" => go(0),
                    "End" => go(n - 1),
                    "+" | "=" => center_zoom(zoom() * 1.25),
                    "-" => center_zoom(zoom() / 1.25),
                    "0" => {
                        zoom.set(1.0);
                        pos.set((0.0, 0.0));
                    }
                    _ => {}
                }
            },
            div { class: "lb-top", onclick: move |e| e.stop_propagation(),
                if n > 1 {
                    span { class: "lb-count", "{i + 1} / {n}" }
                }
                if !caption.is_empty() {
                    span { class: "lb-caption", title: "{caption}", "{caption}" }
                }
            }
            div { class: "lb-bar", onclick: move |e| e.stop_propagation(),
                button { class: "ib", title: app.t(T::ZoomOutLabel), "aria-label": app.t(T::ZoomOutLabel), onclick: move |_| center_zoom(zoom() / 1.25), Icon { name: "zoom-out" } }
                span { class: "pct", "{(z * 100.0).round()} %" }
                button { class: "ib", title: app.t(T::ZoomInLabel), "aria-label": app.t(T::ZoomInLabel), onclick: move |_| center_zoom(zoom() * 1.25), Icon { name: "zoom-in" } }
                button {
                    class: "btn sm",
                    onclick: move |_| {
                        zoom.set(1.0);
                        pos.set((0.0, 0.0));
                    },
                    {app.t(T::GraphFit)}
                }
                button { class: "ib", title: app.t(T::FindClose), "aria-label": app.t(T::FindClose), onclick: move |_| close(), Icon { name: "x" } }
            }
            div {
                class: if drag().is_some() { "lb-stage dragging" } else if z > 1.0 { "lb-stage zoomed" } else { "lb-stage" },
                onmounted: move |e| {
                    stage.set(Some(e.data()));
                    refresh();
                },
                onmouseenter: move |_| refresh(),
                onwheel: move |e| {
                    e.prevent_default();
                    let dy = e.delta().strip_units().y;
                    if dy == 0.0 {
                        return;
                    }
                    let p = e.client_coordinates();
                    let z0 = zoom();
                    zoom_at(if dy < 0.0 { z0 * 1.2 } else { z0 / 1.2 }, p.x, p.y);
                },
                onmousedown: move |e| {
                    e.prevent_default();
                    let p = e.client_coordinates();
                    let (x, y) = pos();
                    drag.set(Some((p.x, p.y, x, y)));
                    dragged.set(false);
                },
                onmousemove: move |e| {
                    let Some((sx, sy, x0, y0)) = drag() else { return };
                    let p = e.client_coordinates();
                    let (dx, dy) = (p.x - sx, p.y - sy);
                    if dx.abs() + dy.abs() > 3.0 {
                        dragged.set(true);
                        pos.set((x0 + dx, y0 + dy));
                    }
                },
                onmouseup: move |_| drag.set(None),
                onmouseleave: move |_| drag.set(None),
                ondoubleclick: move |e| {
                    let p = e.client_coordinates();
                    if zoom() > 1.0 {
                        zoom.set(1.0);
                        pos.set((0.0, 0.0));
                    } else {
                        zoom_at(2.5, p.x, p.y);
                    }
                },
                // A click on the dark area (not a drag) closes.
                onclick: move |_| {
                    if !dragged() && zoom() <= 1.0 {
                        close();
                    }
                },
                img {
                    class: if is_diagram { "lb-img diagram" } else { "lb-img" },
                    src: "{src}",
                    alt: "",
                    draggable: "false",
                    style,
                    onclick: move |e| e.stop_propagation(),
                }
            }
            if n > 1 {
                button {
                    class: "lb-nav prev",
                    disabled: i == 0,
                    title: app.t(T::PrevImage),
                    "aria-label": app.t(T::PrevImage),
                    onclick: move |e| {
                        e.stop_propagation();
                        go(index().saturating_sub(1));
                    },
                    Icon { name: "chevron-left" }
                }
                button {
                    class: "lb-nav next",
                    disabled: i + 1 >= n,
                    title: app.t(T::NextImage),
                    "aria-label": app.t(T::NextImage),
                    onclick: move |e| {
                        e.stop_propagation();
                        go((index() + 1).min(n - 1));
                    },
                    Icon { name: "chevron-right" }
                }
                div { class: "lb-thumbs", role: "listbox", "aria-label": app.t(T::DocImages), onclick: move |e| e.stop_propagation(),
                    for (k, it) in gallery.items.iter().enumerate() {
                        button {
                            key: "{k}",
                            role: "option",
                            "aria-selected": "{k == i}",
                            class: if k == i { "lb-thumb on" } else { "lb-thumb" },
                            title: "{it.caption}",
                            onmounted: move |e| async move {
                                if k == i {
                                    let _ = e.scroll_to(ScrollBehavior::Smooth).await;
                                }
                            },
                            onclick: move |_| go(k),
                            img { src: "{it.src}", alt: "", draggable: "false" }
                        }
                    }
                }
            }
            div { class: if n > 1 { "lb-hint above" } else { "lb-hint" }, {app.t(T::LightboxHint)} }
        }
    }
}
