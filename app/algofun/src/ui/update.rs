//! The update dialog (new version, up to date, or why the check failed) and the update block of the settings. The
//! state is in `updater.rs`.

use super::{KeyboardExt, Outline, icon, primary_button, revealed, text_button};
use crate::theme::Palette;
use crate::update::{Progress, Version};
use crate::updater::{Dialog, Updater};
use gpui_kit::component::FocusTrapElement;
use gpui_kit::prelude::*;
use gpui_kit::*;

actions!(update, [CloseDialog]);

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", CloseDialog, Some("UpdateDialog"))]);
}

/// Repaints the view with every change, and moves the keyboard focus into the dialog and back.
pub fn watch<V: 'static>(updater: &Entity<Updater>, window: &mut Window, cx: &mut Context<V>) -> Subscription {
    let mut open = false;
    let mut before: Option<WeakFocusHandle> = None;
    cx.observe_in(updater, window, move |_, updater, window, cx| {
        let dialog = updater.read(cx).dialog_focus().cloned();
        if dialog.is_some() != open {
            open = dialog.is_some();
            let target = match dialog {
                // The dialog itself, not its main button: it can come up while the user is typing.
                Some(dialog) => {
                    before = window.focused(cx).map(|f| f.downgrade());
                    Some(dialog)
                }
                None => before.take().and_then(|f| f.upgrade()),
            };
            if let Some(target) = target {
                target.focus(window, cx);
            }
        }
        cx.notify();
    })
}

/// Covers the window; `None` while there is nothing to show.
pub fn dialog(updater: &Entity<Updater>, p: &Palette, cx: &App) -> Option<AnyElement> {
    let state = updater.read(cx);
    let (dialog, focus) = (state.dialog()?, state.dialog_focus()?);
    let current = Version::current();
    let progress = state.progress();

    let (glyph, title, message, offer) = match dialog {
        Dialog::Available(offer) => {
            let version = offer.release.version;
            let message = if state.installs_in_place(offer) {
                format!("AlgoFun {version} 已发布。点「更新并重启」会自动下载安装，完成后重新打开程序。")
            } else {
                format!("AlgoFun {version} 已发布。点「下载」在浏览器里下载，退出本程序后再替换。")
            };
            ("icons/circle-arrow-up.svg", "发现新版本", message, Some(offer))
        }
        Dialog::UpToDate => ("icons/circle-check.svg", "已是最新版本", format!("当前版本 {current} 已是最新。"), None),
        Dialog::Failed(e) => ("icons/cloud-off.svg", "检查更新失败", e.to_string(), None),
    };

    let versions = offer.map(|offer| {
        let date = offer.release.published_at.map(|d| d.with_timezone(&chrono::Local).format(" · 发布于 %Y-%m-%d").to_string());
        format!("{current} → {}{}", offer.release.version, date.unwrap_or_default())
    });
    let header = div()
        .flex()
        .items_center()
        .gap_3()
        .child(
            div()
                .size(px(36.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_lg()
                .bg(p.accent_soft)
                .child(icon(glyph, 18., p.accent_text)),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().text_base().font_weight(FontWeight::SEMIBOLD).child(title))
                .children(versions.map(|v| div().text_xs().text_color(p.muted).child(v))),
        );

    let notes = offer.and_then(|offer| offer.release.notes.clone()).map(|notes| {
        div()
            .flex()
            .flex_col()
            .gap_1p5()
            .child(div().text_xs().font_weight(FontWeight::SEMIBOLD).text_color(p.muted).child("更新内容"))
            .child(
                div()
                    .id("update-notes")
                    // Tab stop, so the arrow keys and screen readers get to it.
                    .keyboard(Outline::Around, p)
                    .role(Role::Document)
                    .aria_label("更新内容")
                    .max_h(px(220.))
                    .overflow_y_scroll()
                    .p_3()
                    .rounded_lg()
                    .bg(p.surface_alt)
                    .border_1()
                    .border_color(p.border)
                    .child(notes),
            )
    });

    let on = |act: fn(&mut Updater, &mut Context<Updater>)| {
        let updater = updater.clone();
        move |_: &ClickEvent, _: &mut Window, cx: &mut App| updater.update(cx, act)
    };
    let footer = div().flex().items_center().justify_end().gap_2();
    let footer = match offer {
        Some(_) if progress.is_some_and(Progress::is_installing) => footer,
        Some(_) if progress.is_some() => footer.child(text_button("update-cancel", "取消", p).on_click(on(Updater::dismiss))),
        Some(offer) => {
            let install = if state.installs_in_place(offer) { "更新并重启" } else { "下载" };
            footer
                .child(text_button("update-skip", "忽略此版本", p).on_click(on(Updater::skip)))
                .child(div().flex_1())
                .child(text_button("update-later", "稍后", p).on_click(on(Updater::dismiss)))
                .child(primary_button("update-install", install, p).on_click(on(Updater::install)))
        }
        None => footer.child(primary_button("update-ok", "好", p).on_click(on(Updater::dismiss))),
    };

    // Not while downloading: that needs an explicit 取消.
    let close = {
        let (updater, busy) = (updater.clone(), progress.is_some());
        move |cx: &mut App| {
            if !busy {
                updater.update(cx, |u, cx| u.dismiss(cx));
            }
        }
    };
    let card = div()
        .id("update-dialog")
        .key_context("UpdateDialog")
        .role(Role::Dialog)
        .aria_label(title)
        .aria_description(message.clone())
        .on_action({
            let close = close.clone();
            move |_: &CloseDialog, _, cx| close(cx)
        })
        .w(px(480.))
        .max_w_full()
        .max_h_full()
        .flex()
        .flex_col()
        .gap_4()
        .p_6()
        .rounded_2xl()
        .bg(p.elevated)
        .border_1()
        .border_color(p.border)
        .shadow_2xl()
        .text_sm()
        .text_color(p.text)
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .child(header)
        .child(message)
        .children(notes)
        .children(state.install_error().map(|e| div().text_color(p.danger).child(e.clone())))
        .children(progress.map(|progress| progress_bar(progress, p)))
        .child(footer)
        .focus_trap("update-dialog", focus);

    Some(
        div()
            .id("update-backdrop")
            .absolute()
            .inset_0()
            .p_4()
            .flex()
            .items_center()
            .justify_center()
            .bg(p.overlay)
            .occlude()
            .on_mouse_down(MouseButton::Left, move |_, _, cx| close(cx))
            .child(card)
            .into_any_element(),
    )
}

fn progress_bar(progress: &Progress, p: &Palette) -> impl IntoElement + use<> {
    let (received, total) = progress.get();
    let fraction = total.map_or(0., |total| received as f32 / total as f32);
    let text = match total {
        _ if progress.is_installing() => "正在安装并重启…".to_string(),
        Some(total) => format!("正在下载… {:.0}%（{} / {}）", fraction * 100., format_size(received), format_size(total)),
        None => format!("正在下载… {}", format_size(received)),
    };
    div()
        .flex()
        .flex_col()
        .gap_1p5()
        .child(
            div()
                .id("update-progress")
                .role(Role::ProgressIndicator)
                .aria_label(text.clone())
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value(100.)
                .when(total.is_some(), |d| d.aria_numeric_value((fraction * 100.).round() as f64))
                .h(px(6.))
                .w_full()
                .rounded_full()
                .bg(p.hover)
                .child(div().h_full().rounded_full().bg(p.accent).w(relative(fraction.clamp(0.02, 1.)))),
        )
        .child(div().text_xs().text_color(p.muted).child(text))
}

fn format_size(bytes: u64) -> String {
    let mb = bytes as f64 / (1024. * 1024.);
    if mb >= 1. { format!("{mb:.1} MB") } else { format!("{} KB", bytes / 1024) }
}

/// For the settings: automatic checks on or off, this version, and a check right now.
pub fn settings_block(updater: &Entity<Updater>, p: &Palette, cx: &App) -> impl IntoElement + use<> {
    let state = updater.read(cx);
    let (auto_check, checking) = (state.auto_check(cx), state.is_checking());
    let (toggle, check) = (updater.clone(), updater.clone());
    let hover = p.hover;
    let switch = div()
        .id("update-auto-check")
        .flex()
        .items_center()
        .gap_3()
        .rounded_md()
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .keyboard(Outline::Inside, p)
        .role(Role::Switch)
        .aria_label("自动检查更新")
        .aria_description("启动后和之后每 12 小时检查一次，有新版本才提示")
        .aria_toggled(if auto_check { Toggled::True } else { Toggled::False })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().text_sm().text_color(p.text).child("自动检查更新"))
                .child(div().text_xs().text_color(p.faint).child("每 12 小时一次，有新版本才提示")),
        )
        .child(
            div()
                .w(px(36.))
                .h(px(20.))
                .flex_none()
                .p(px(2.))
                .flex()
                .rounded_full()
                .bg(if auto_check { p.accent } else { p.border_strong })
                .when(auto_check, |d| d.justify_end())
                .child(div().size(px(16.)).rounded_full().bg(if auto_check { p.on_accent } else { p.surface })),
        )
        .on_click(move |_, _, cx| toggle.update(cx, |u, cx| u.set_auto_check(!auto_check, cx)));
    let button = text_button("update-check", if checking { "正在检查…" } else { "检查更新" }, p)
        .on_click(move |_, _, cx| check.update(cx, |u, cx| u.check(true, cx)));
    div().flex().flex_col().gap_2().child(revealed(switch)).child(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .min_w_0()
                    .text_xs()
                    .text_color(p.muted)
                    .child(concat!("当前版本 ", env!("CARGO_PKG_VERSION")))
                    .children(state.status().map(|status| div().text_color(p.accent_text).child(status))),
            )
            .child(revealed(button)),
    )
}
