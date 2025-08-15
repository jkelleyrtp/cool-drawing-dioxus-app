use dioxus::{html::geometry::ElementPoint, prelude::*};

const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        head {
            meta { charset: "UTF-8" }
            meta {
                name: "viewport",
                content: "width=device-width, initial-scale=1.0, viewport-fit=cover",
            }
            link { rel: "preload", href: TAILWIND_CSS, r#as: "style" }
            document::Link { rel: "stylesheet", href: TAILWIND_CSS }
                // style { "{critical_css}" }
        }

        div {
            class: "h-screen w-full bg-[rgb(250,250,255)] dark:bg-black transition-colors duration-300",
            style: "position: relative; overflow: hidden;",

            DrawingMobileSvg {}


        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Line {
    pub start: (f64, f64),
    pub end: (f64, f64),
}

#[component]
fn DrawingMobileSvg() -> Element {
    const TAKEOFF_IMAGE: Asset = asset!("/assets/header.svg");

    // keep state local (no parent signals)
    let mut completed = use_signal(|| Vec::<Line>::new());
    let mut current = use_signal(|| None::<Line>);
    let mut drawing = use_signal(|| false);

    // handlers
    let mut start = move |p: ElementPoint| {
        drawing.set(true);
        current.set(Some(Line {
            start: (p.x, p.y),
            end: (p.x, p.y),
        }));
    };
    let mut drag = move |p: ElementPoint| {
        if drawing() {
            if let Some(mut l) = current() {
                l.end = (p.x, p.y);
                current.set(Some(l));
            }
        }
    };
    let mut finish = move || {
        if drawing() {
            if let Some(l) = current() {
                completed.with_mut(|v| v.push(l));
            }
            current.set(None);
            drawing.set(false);
        }
    };

    rsx! {
        // Fullscreen — ignores parent height issues
        div { style: "
                position: fixed; inset: 0;
                background: #0b0b10;
                overflow: hidden;
                touch-action: none; -webkit-user-select: none; user-select: none;
            ",

            // plan image underneath (never eats touches)
            img {
                src: TAKEOFF_IMAGE,
                style: "
                    position: absolute; inset: 0;
                    width: 100%; height: 100%;
                    object-fit: contain; object-position: center;
                    opacity: .55; pointer-events: none; z-index: 1;
                ",
            }

            // SVG overlay
            svg {
                xmlns: "http://www.w3.org/2000/svg",
                style: "
                    position: absolute; inset: 0;
                    width: 100%; height: 100%;
                    z-index: 2; pointer-events: all;
                    touch-action: none; -webkit-user-select: none; user-select: none;
                    background: rgba(0,120,255,0.05); /* faint so you SEE it */
                ",

                // Full-size *painted* rect so iOS dispatches events across empty areas
                rect {
                    width: "100%",
                    height: "100%",
                    fill: "white",
                    fill_opacity: "0.001",
                    style: "pointer-events: all;",

                    onpointerdown: move |e| {
                        e.prevent_default();
                        start(e.element_coordinates());
                    },
                    ontouchstart: move |e| {
                        e.prevent_default();
                        for t in e.touches() {
                            start(ElementPoint { x: t.page_coordinates().x, y: t.client_coordinates().y, _unit: std::marker::PhantomData });
                        }
                    },
                    onpointermove: move |e| {
                        e.prevent_default();
                        drag(e.element_coordinates());
                    },
                    ontouchmove: move |e| {
                        e.prevent_default();
                        for t in e.touches() {
                            drag(ElementPoint { x: t.page_coordinates().x, y: t.client_coordinates().y, _unit: std::marker::PhantomData });
                        }
                    },
                    onpointerup: move |_| {
                        finish();
                    },
                    onpointercancel: move |_| {
                        finish();
                    },
                    onpointerleave: move |_| {
                        finish();
                    },
                }

                // Always-visible test line (proves drawing is happening)
                line {
                    x1: "20",
                    y1: "40",
                    x2: "95%",
                    y2: "40",
                    stroke: "red",
                    stroke_width: "8",
                    stroke_linecap: "round",
                    style: "pointer-events:none;",
                }

                // committed lines
                g { style: "pointer-events: none;",
                    for (i , l) in completed().iter().enumerate() {
                        line {
                            key: "{i}",
                            x1: "{l.start.0}",
                            y1: "{l.start.1}",
                            x2: "{l.end.0}",
                            y2: "{l.end.1}",
                            stroke: "cyan",
                            stroke_width: "6",
                            stroke_linecap: "round",
                        }
                    }
                }

                // live preview
                if let Some(l) = current() {
                    line {
                        x1: "{l.start.0}",
                        y1: "{l.start.1}",
                        x2: "{l.end.0}",
                        y2: "{l.end.1}",
                        stroke: "cyan",
                        stroke_width: "6",
                        stroke_dasharray: "12 12",
                        stroke_linecap: "round",
                        style: "pointer-events:none;",
                    }
                }
            }
        }
    }
}
