//! The first screen: open a folder as a vault, or pick a recent one.

use std::path::PathBuf;

use crate::ui::type_;
use rune::{Cx, El, SurfaceFit, TextStyle, Tx, col, el, icon, row, spacer, text};

use super::open_folder;
use crate::icons;
use crate::motion::MicroMotion;
use crate::state::{State, Status};
use crate::theme::Palette;

const CRYSTAL: &[u8] = include_bytes!("../../assets/kyanote-crystal.png");

fn logo(s: &State, p: &Palette) -> El {
    let inner = match &s.image_cache {
        Some(cache) => {
            let image = cache.load(CRYSTAL.to_vec());
            el().key("logo-crystal")
                .size(48.0, 48.0)
                .pixels_fit(image.pixels(), SurfaceFit::Fit)
        }
        None => el()
            .key("logo-letter")
            .center()
            .child(text("K").font(TextStyle::new(26.0, 650.0)).color(p.accent)),
    };
    el().key("logo")
        .size(54.0, 54.0)
        .radius(14.0)
        .fill(p.accent_soft)
        .border(1.0, p.accent.alpha(0.35))
        .center()
        .child(inner)
}

pub fn view(s: &State, p: &Palette, cx: &mut Cx<State>) -> El {
    let t = s.t();
    let insets = cx.chrome_insets();
    let inside = s.window_controls_inside && insets.height > 0.0;
    let maximized = cx.is_maximized();
    let leading = if inside { 0.0 } else { insets.leading };
    let trailing = if inside { 0.0 } else { insets.trailing };
    let mut titlebar = row()
        .key("welcome-titlebar")
        .w_full()
        .h(44.0)
        .pl(12.0 + leading)
        .pr(12.0 + trailing)
        .center_y()
        .fill(p.bg)
        .window_drag()
        .micro_chrome()
        .child(text("Kyanote").font(type_::title()).color(p.accent))
        .child(spacer());
    if inside {
        titlebar = titlebar.child(super::window_controls(maximized, p, t));
    }
    let mut recents = col().key("recents").w_full().gap(2.0);
    for path in &s.recent {
        let full = PathBuf::from(path);
        let name = full
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.clone());
        let display = path.clone();
        let target = full.clone();
        recents = recents.child(
            row()
                .key(format!("recent-{path}"))
                .w_full()
                .h(42.0)
                .px(12.0)
                .gap(10.0)
                .center_y()
                .radius(8.0)
                .hover(p.hover)
                .on_press(move |s: &mut State| s.open_vault(target.clone()))
                .child(icon(&icons::FOLDER, 14.0).color(p.accent))
                .child(
                    col()
                        .gap(1.0)
                        .grow(1.0)
                        .min_w(0.0)
                        .child(text(name).font(type_::label()).color(p.text).truncate())
                        .child(
                            text(display)
                                .font(type_::section())
                                .color(p.faint)
                                .truncate(),
                        ),
                )
                .child(text("→").font(type_::label()).color(p.faint)),
        );
    }

    let open = row()
        .key("open-vault")
        .role("button")
        .focusable(true)
        .label(t.open_vault)
        .h(40.0)
        .px(18.0)
        .gap(8.0)
        .center()
        .radius(9.0)
        .fill(p.accent)
        .hover(p.accent.alpha(0.88))
        .on_press_tx(|s: &mut State, tx: &mut Tx| open_folder(tx, s.t().open_vault_title))
        .child(icon(&icons::FOLDER_OPEN, 16.0).color(p.editor))
        .child(text(t.open_vault).font(type_::title()).color(p.editor));

    let status = s.status_text();
    let status = match &s.status {
        Status::OpeningVault | Status::Reloading => status,
        _ => s.error.clone().unwrap_or(status),
    };

    col()
        .key("welcome")
        .w_full()
        .h_full()
        .fill(p.bg)
        .child(titlebar)
        .child(
            col()
                .grow(1.0)
                .center()
                .padding(32.0)
                .gap(18.0)
                .child(
                    col()
                        .key("welcome-card")
                        .w(460.0)
                        .max_w(460.0)
                        .gap(14.0)
                        .padding(28.0)
                        .radius(16.0)
                        .fill(p.card)
                        .border(1.0, p.border)
                        .shadow(18.0, 40.0, rune::Color::BLACK.alpha(0.18))
                        .child(
                            row()
                                .w_full()
                                .gap(14.0)
                                .center_y()
                                .child(logo(s, p))
                                .child(
                                    col()
                                        .gap(0.0)
                                        .child(
                                            text("Kyanote")
                                                .font(TextStyle::new(26.0, 650.0))
                                                .color(p.text),
                                        )
                                        .child(text(t.tagline).font(type_::body()).color(p.muted)),
                                )
                                .child(spacer()),
                        )
                        .child(
                            text(t.welcome_body)
                                .font(type_::body())
                                .color(p.muted)
                                .wrap(),
                        )
                        .child(open)
                        .child(if s.recent.is_empty() {
                            text(t.no_recents)
                                .key("no-recents")
                                .font(type_::section())
                                .color(p.faint)
                                .wrap()
                        } else {
                            col()
                                .key("recent-wrap")
                                .w_full()
                                .gap(4.0)
                                .child(text(t.recent).font(type_::section()).color(p.faint))
                                .child(recents)
                        })
                        .child(if status.is_empty() {
                            text("").font(type_::section())
                        } else {
                            text(status)
                                .key("welcome-status")
                                .font(type_::section())
                                .color(p.accent)
                        }),
                )
                .child(
                    text(t.shortcuts)
                        .key("welcome-keys")
                        .font(type_::section())
                        .color(p.faint),
                ),
        )
}
