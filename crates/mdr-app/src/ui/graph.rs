//! The graph of the open folder's notes, drawn from their links.

use super::Icon;
use crate::state::{AppState, MainView};
use dioxus::prelude::*;
use mdr_core::graph::{Graph, layout};
use mdr_core::reads::ReadState;
use mdr_core::{T, i18n::fill};
use std::collections::BTreeSet;
use std::rc::Rc;

const W: f32 = 1000.0;
const H: f32 = 640.0;
/// Above this many notes the layout is not simulated (it would take too long).
const MAX_LAYOUT: usize = 600;

#[derive(Clone, Copy, PartialEq)]
enum Scope {
    Folder,
    Around,
}

#[component]
pub fn GraphView() -> Element {
    let app = use_context::<AppState>();
    let mut scope = use_signal(|| Scope::Folder);
    let mut depth = use_signal(|| 1usize);
    let mut show_missing = use_signal(|| true);
    let mut show_orphans = use_signal(|| false);
    let mut tag = use_signal(|| None::<String>);
    let mut search = use_signal(String::new);
    let mut selected = use_signal(|| None::<usize>);
    let mut zoom = use_signal(|| 1.0f32);
    // Middle of the view, in graph units; the wheel zooms towards the pointer and dragging moves.
    let mut center = use_signal(|| (W / 2.0, H / 2.0));
    let mut svg_el = use_signal(|| None::<Rc<MountedData>>);
    let mut svg_rect = use_signal(|| None::<(f64, f64, f64, f64)>);
    let mut drag = use_signal(|| None::<(f64, f64, f32, f32)>);
    let mut dragged = use_signal(|| false);

    // The graph and the folder-wide layout, again only when the link index changes.
    let graph = use_memo(move || {
        let links = app.links.read().clone()?;
        let files = app.folder.read().as_ref()?.tree.files.clone();
        let g = Graph::build(&links, &files);
        let pos = if g.nodes.len() <= MAX_LAYOUT {
            layout(g.nodes.len(), &g.edges)
        } else {
            circle(g.nodes.len())
        };
        Some(Rc::new((g, pos)))
    });
    let Some(data) = graph() else {
        return rsx! {
            main { class: "main graph-view",
                div { class: "empty", style: "margin: 80px auto; max-width: 420px; text-align: center",
                    {app.t(T::GraphNeedsFolder)}
                }
            }
        };
    };
    let (g, folder_pos) = (&data.0, &data.1);
    let active = app.active_tab().map(|t| t.path);
    let active_idx = active
        .as_ref()
        .and_then(|p| g.nodes.iter().position(|n| n.path.as_ref() == Some(p)));

    // Which nodes are shown.
    let mut visible: BTreeSet<usize> = match (scope(), active_idx) {
        (Scope::Around, Some(c)) => g.around(c, depth()),
        _ => (0..g.nodes.len()).collect(),
    };
    let degree = |i: usize| g.nodes[i].backlinks + g.nodes[i].outgoing;
    if !show_missing() {
        visible.retain(|&i| g.nodes[i].path.is_some());
    }
    if !show_orphans() {
        visible.retain(|&i| degree(i) > 0 || Some(i) == active_idx);
    }
    if let Some(t) = tag() {
        visible.retain(|&i| g.nodes[i].tags.contains(&t) || Some(i) == active_idx);
    }
    // A local graph gets its own layout.
    let local_pos: Option<Vec<(f32, f32)>> = (scope() == Scope::Around).then(|| {
        let order: Vec<usize> = visible.iter().copied().collect();
        let edges: Vec<(usize, usize)> = g
            .edges
            .iter()
            .filter_map(|&(a, b)| {
                Some((
                    order.iter().position(|&x| x == a)?,
                    order.iter().position(|&x| x == b)?,
                ))
            })
            .collect();
        let p = layout(order.len(), &edges);
        let mut all = vec![(0.5, 0.5); g.nodes.len()];
        for (k, &i) in order.iter().enumerate() {
            all[i] = p[k];
        }
        all
    });
    let pos = |i: usize| {
        let (x, y) = local_pos.as_ref().map(|p| p[i]).unwrap_or(folder_pos[i]);
        (x * W, y * H)
    };

    let q = search().trim().to_lowercase();
    let matches: BTreeSet<usize> = if q.is_empty() {
        BTreeSet::new()
    } else {
        visible
            .iter()
            .copied()
            .filter(|&i| g.nodes[i].name.to_lowercase().contains(&q))
            .collect()
    };
    let focus = selected().filter(|i| visible.contains(i)).or(active_idx);
    let near: BTreeSet<usize> = focus
        .map(|f| {
            let mut s: BTreeSet<usize> = g.neighbours(f).into_iter().collect();
            s.insert(f);
            s
        })
        .unwrap_or_default();
    let dim = |i: usize| {
        if !q.is_empty() {
            !matches.contains(&i)
        } else {
            focus.is_some() && !near.contains(&i)
        }
    };

    let mut tags: Vec<String> = g.nodes.iter().flat_map(|n| n.tags.clone()).collect();
    tags.sort();
    tags.dedup();
    let shown_edges: Vec<(usize, usize)> = g
        .edges
        .iter()
        .copied()
        .filter(|(a, b)| visible.contains(a) && visible.contains(b))
        .collect();
    let missing_count = visible
        .iter()
        .filter(|&&i| g.nodes[i].path.is_none())
        .count();
    let status = fill(
        app.t(T::GraphStatus),
        &[
            ("notes", &(visible.len() - missing_count)),
            ("links", &shown_edges.len()),
            ("missing", &missing_count),
        ],
    );
    let z = zoom();
    let (cx, cy) = center();
    let (vw, vh) = ((W + 40.0) / z, (H + 40.0) / z);
    let view_box = format!(
        "{:.1} {:.1} {:.1} {:.1}",
        cx - vw / 2.0,
        cy - vh / 2.0,
        vw,
        vh
    );
    // Screen pixels per graph unit, and where the view starts on screen (the SVG keeps its
    // proportions and centres the view).
    let fit = move |vw: f32, vh: f32| {
        svg_rect().map(|(rx, ry, rw, rh)| {
            let s = (rw / vw as f64).min(rh / vh as f64);
            let ox = rx + (rw - vw as f64 * s) / 2.0;
            let oy = ry + (rh - vh as f64 * s) / 2.0;
            (s, ox, oy)
        })
    };
    let refresh_rect = move || {
        if let Some(el) = svg_el() {
            spawn(async move {
                match el.get_client_rect().await {
                    Ok(r) => {
                        svg_rect.set(Some((r.origin.x, r.origin.y, r.size.width, r.size.height)))
                    }
                    Err(_) => svg_rect.set(None),
                }
            });
        }
    };
    let root_name = app
        .folder
        .read()
        .as_ref()
        .map(|f| mdr_core::document::file_name(&f.tree.root))
        .unwrap_or_default();
    let card = selected().or(active_idx).map(|i| {
        let n = g.nodes[i].clone();
        let state = n.path.as_ref().map(|p| app.read_state(p));
        let neigh: Vec<(usize, String)> = g
            .neighbours(i)
            .into_iter()
            .map(|k| (k, g.nodes[k].name.clone()))
            .collect();
        (i, n, state, neigh)
    });

    rsx! {
        main { class: "main graph-view",
            div { class: "toolbar",
                div { class: "crumbs", span { class: "cur", {fill(app.t(T::GraphTitle), &[("folder", &root_name)])} } }
                div { class: "spacer" }
                label { class: "graph-search",
                    Icon { name: "search" }
                    input {
                        placeholder: app.t(T::GraphSearch),
                        "aria-label": app.t(T::GraphSearch),
                        initial_value: "{search}",
                        spellcheck: "false",
                        oninput: move |e| search.set(e.value()),
                    }
                }
                button { class: "ib", title: app.t(T::ZoomOutLabel), "aria-label": app.t(T::ZoomOutLabel), onclick: move |_| zoom.set((z / 1.25).max(0.3)), Icon { name: "zoom-out" } }
                span { class: "zoom-pct", "{(z * 100.0).round()} %" }
                button { class: "ib", title: app.t(T::ZoomInLabel), "aria-label": app.t(T::ZoomInLabel), onclick: move |_| zoom.set((z * 1.25).min(6.0)), Icon { name: "zoom-in" } }
                button {
                    class: "btn sm",
                    onclick: move |_| {
                        zoom.set(1.0);
                        center.set((W / 2.0, H / 2.0));
                    },
                    {app.t(T::GraphFit)}
                }
                button {
                    class: "ib",
                    title: app.t(T::CloseView),
                    "aria-label": app.t(T::CloseView),
                    onclick: move |_| app.show_main(MainView::Doc),
                    Icon { name: "x" }
                }
            }
            div { class: "graph-controls",
                div { class: "scope",
                    button { class: if scope() == Scope::Folder { "on" } else { "" }, onclick: move |_| scope.set(Scope::Folder), {app.t(T::GraphWhole)} }
                    button {
                        class: if scope() == Scope::Around { "on" } else { "" },
                        disabled: active_idx.is_none(),
                        onclick: move |_| scope.set(Scope::Around),
                        {app.t(T::GraphAround)}
                    }
                }
                if scope() == Scope::Around {
                    span { class: "depth",
                        {app.t(T::GraphDepth)}
                        button { class: if depth() == 1 { "chip on" } else { "chip" }, onclick: move |_| depth.set(1), "1" }
                        button { class: if depth() == 2 { "chip on" } else { "chip" }, onclick: move |_| depth.set(2), "2" }
                    }
                }
                label { class: "check",
                    input { r#type: "checkbox", checked: show_missing(), onchange: move |e| show_missing.set(e.checked()) }
                    {app.t(T::GraphMissing)}
                }
                label { class: "check",
                    input { r#type: "checkbox", checked: show_orphans(), onchange: move |e| show_orphans.set(e.checked()) }
                    {app.t(T::GraphOrphans)}
                }
                if !tags.is_empty() {
                    span { class: "tags",
                        for t in tags {
                            {
                                let on = tag().as_deref() == Some(t.as_str());
                                let t2 = t.clone();
                                rsx! {
                                    button {
                                        key: "{t}",
                                        class: if on { "chip on" } else { "chip" },
                                        onclick: move |_| tag.set(if on { None } else { Some(t2.clone()) }),
                                        "#{t}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "graph-body",
                div {
                    class: "graph-canvas",
                    // The SVG's own box cannot be queried; its wrapper's can.
                    onmounted: move |e| {
                        svg_el.set(Some(e.data()));
                        refresh_rect();
                    },
                    onmouseenter: move |_| refresh_rect(),
                svg {
                    class: if drag().is_some() { "graph dragging" } else { "graph" },
                    view_box: "{view_box}",
                    role: "img",
                    "aria-label": "{status}",
                    onwheel: move |e| {
                        e.prevent_default();
                        let dy = e.delta().strip_units().y;
                        if dy == 0.0 {
                            return;
                        }
                        let z0 = zoom();
                        let z1 = if dy < 0.0 { z0 * 1.15 } else { z0 / 1.15 }.clamp(0.3, 6.0);
                        let (c0x, c0y) = center();
                        let (vw0, vh0) = ((W + 40.0) / z0, (H + 40.0) / z0);
                        // The graph point under the pointer stays under it.
                        let p = e.client_coordinates();
                        let (px, py) = match fit(vw0, vh0) {
                            Some((s, ox, oy)) => (
                                c0x - vw0 / 2.0 + ((p.x - ox) / s) as f32,
                                c0y - vh0 / 2.0 + ((p.y - oy) / s) as f32,
                            ),
                            None => (c0x, c0y),
                        };
                        let k = z0 / z1;
                        center.set((px - (px - c0x) * k, py - (py - c0y) * k));
                        zoom.set(z1);
                    },
                    onmousedown: move |e| {
                        // Dragging moves the graph; it must not select its labels.
                        e.prevent_default();
                        let p = e.client_coordinates();
                        let (c0x, c0y) = center();
                        drag.set(Some((p.x, p.y, c0x, c0y)));
                        dragged.set(false);
                    },
                    onmousemove: move |e| {
                        let Some((sx, sy, c0x, c0y)) = drag() else { return };
                        let p = e.client_coordinates();
                        let (dx, dy) = (p.x - sx, p.y - sy);
                        if dx.abs() + dy.abs() > 3.0 {
                            dragged.set(true);
                        }
                        if let Some((s, _, _)) = fit(vw, vh) {
                            center.set((c0x - (dx / s) as f32, c0y - (dy / s) as f32));
                        }
                    },
                    onmouseup: move |_| drag.set(None),
                    onmouseleave: move |_| drag.set(None),
                    for (a, b) in shown_edges.iter().copied() {
                        {
                            let (x1, y1) = pos(a);
                            let (x2, y2) = pos(b);
                            let ghost = g.nodes[a].path.is_none() || g.nodes[b].path.is_none();
                            let lit = focus.is_some_and(|f| f == a || f == b);
                            let mut class = String::from("edge");
                            if ghost { class.push_str(" ghost"); }
                            if lit { class.push_str(" lit"); }
                            if dim(a) || dim(b) { class.push_str(" dim"); }
                            rsx! { line { key: "{a}-{b}", class, x1: "{x1:.1}", y1: "{y1:.1}", x2: "{x2:.1}", y2: "{y2:.1}" } }
                        }
                    }
                    for i in visible.iter().copied() {
                        {
                            let n = &g.nodes[i];
                            let (x, y) = pos(i);
                            let r = 6.0 + (n.backlinks as f32).sqrt() * 4.0;
                            let r = r.min(24.0);
                            let mut class = String::from("node");
                            if n.path.is_none() { class.push_str(" ghost"); }
                            if Some(i) == active_idx { class.push_str(" active"); }
                            if selected() == Some(i) { class.push_str(" selected"); }
                            if matches.contains(&i) { class.push_str(" match"); }
                            if dim(i) { class.push_str(" dim"); }
                            match n.path.as_ref().map(|p| app.read_state(p)) {
                                Some(ReadState::Read) => class.push_str(" read"),
                                Some(ReadState::Partial(_)) => class.push_str(" partial"),
                                Some(ReadState::Changed) => class.push_str(" changed"),
                                _ => {}
                            }
                            let label = n.name.clone();
                            let ly = y + r + 15.0;
                            rsx! {
                                g {
                                    key: "{i}",
                                    class,
                                    onclick: move |_| {
                                        if !dragged() {
                                            selected.set(Some(i));
                                        }
                                    },
                                    circle { cx: "{x:.1}", cy: "{y:.1}", r: "{r:.1}" }
                                    text { x: "{x:.1}", y: "{ly:.1}", "text-anchor": "middle", "{label}" }
                                }
                            }
                        }
                    }
                }
                }
                if let Some((i, n, state, neigh)) = card {
                    aside { class: "graph-card",
                        b { "{n.name}" }
                        if let Some(p) = n.path.as_ref() {
                            small { class: "file", "{mdr_core::document::file_name(p)}" }
                        } else {
                            small { class: "file missing", {app.t(T::WikiMissing)} }
                        }
                        if !n.tags.is_empty() {
                            div { class: "tags", for t in n.tags.iter() { span { key: "{t}", class: "tag", "#{t}" } } }
                        }
                        div { class: "counts",
                            {fill(app.t(T::GraphCounts), &[("back", &n.backlinks), ("out", &n.outgoing)])}
                        }
                        if let Some(s) = state {
                            div { class: "state",
                                {match s {
                                    ReadState::Read => app.t(T::FilterRead).to_string(),
                                    ReadState::Partial(p) => format!("{} · {p} %", app.t(T::FilterPartial)),
                                    ReadState::Changed => app.t(T::ChangedSinceRead).to_string(),
                                    ReadState::Unread => app.t(T::FilterUnread).to_string(),
                                }}
                            }
                        }
                        if !neigh.is_empty() {
                            div { class: "neigh-label", {app.t(T::GraphConnected)} }
                            div { class: "neigh",
                                for (k, name) in neigh {
                                    button { key: "{k}", class: "chip", onclick: move |_| selected.set(Some(k)), "{name}" }
                                }
                            }
                        }
                        if let Some(p) = n.path.clone() {
                            div { class: "acts",
                                button {
                                    class: "btn primary",
                                    onclick: move |_| {
                                        app.open(p.clone(), None);
                                        app.show_main(MainView::Doc);
                                    },
                                    {app.t(T::GraphOpen)}
                                }
                                if Some(i) != active_idx {
                                    button {
                                        class: "btn",
                                        onclick: {
                                            let p = n.path.clone();
                                            move |_| {
                                                if let Some(p) = p.clone() {
                                                    app.open(p, None);
                                                    scope.set(Scope::Around);
                                                    selected.set(None);
                                                }
                                            }
                                        },
                                        {app.t(T::GraphCenter)}
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div { class: "graph-foot", "{status} · {app.t(T::GraphZoomHint)}" }
        }
    }
}

fn circle(n: usize) -> Vec<(f32, f32)> {
    (0..n)
        .map(|i| {
            let a = i as f32 / n.max(1) as f32 * std::f32::consts::TAU;
            (0.5 + 0.42 * a.cos(), 0.5 + 0.42 * a.sin())
        })
        .collect()
}
