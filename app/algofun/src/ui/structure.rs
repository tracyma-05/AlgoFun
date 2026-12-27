//! Data structures: commands with an argument, each played step by step.

use super::scenes::{Mouse, SceneView, Start};
use super::stage::{problem, toolbar};
use super::{TipExt, primary_button, text_button};
use crate::app::AlgoFun;
use crate::theme::Palette;
use algo_structure::{Command, Demo, Structure};
use gpui_kit::component::Sizable;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::menu::{DropdownMenu, PopupMenuItem};
use gpui_kit::prelude::*;
use gpui_kit::*;

pub struct StructurePage {
    structure: Box<dyn Structure>,
    input: Entity<InputState>,
    error: Option<String>,
    view: Entity<SceneView>,
    _sub: Subscription,
}

impl StructurePage {
    pub fn new(app: Entity<AlgoFun>, structure: Box<dyn Structure>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let main = main_command(&*structure);
        let input = cx.new(|cx| InputState::new(window, cx).placeholder(main.map_or("", |c| c.hint)));
        let sub = cx.subscribe_in(&input, window, move |this: &mut Self, _, e: &InputEvent, window, cx| {
            if matches!(e, InputEvent::PressEnter { .. })
                && let Some(command) = main
            {
                this.run(command, window, cx);
            }
        });
        let view = cx.new(|cx| {
            let mut view = SceneView::new(app, Mouse::Look, "数据结构的图。空格播放或暂停，左右方向键一步步看，加减号缩放，0 显示全部", cx);
            view.set_legend(structure.legend());
            view
        });
        let mut page = Self { structure, input, error: None, view, _sub: sub };
        if let Some(demo) = page.structure.demos().first() {
            page.play(demo, Start::AtEnd, cx);
        }
        page
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.view.read(cx).focus_handle().focus(window, cx);
    }

    fn show(&mut self, frames: Result<Vec<algo_steps::scene::Frame>, String>, start: Start, cx: &mut Context<Self>) -> bool {
        let summary = self.structure.summary();
        let done = frames.is_ok();
        self.error = frames
            .map(|frames| {
                self.view.update(cx, |view, cx| {
                    view.set_aside(summary);
                    view.load_frames(frames, start, cx);
                })
            })
            .err();
        cx.notify();
        done
    }

    fn play(&mut self, demo: &Demo, start: Start, cx: &mut Context<Self>) {
        let frames = algo_structure::play(&mut *self.structure, demo);
        self.show(frames, start, cx);
    }

    fn run(&mut self, command: &Command, window: &mut Window, cx: &mut Context<Self>) {
        let argument = self.input.read(cx).value();
        let frames = self.structure.run(command.id, argument.trim());
        if self.show(frames, Start::Playing, cx) && !command.hint.is_empty() {
            self.input.update(cx, |input, cx| input.set_value("", window, cx));
        }
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        self.structure.clear();
        let frame = algo_steps::scene::Frame { scene: self.structure.scene(), note: "已清空".into() };
        self.show(Ok(vec![frame]), Start::AtEnd, cx);
    }
}

/// The one that Enter runs.
fn main_command(structure: &dyn Structure) -> Option<&'static Command> {
    structure.commands().iter().find(|c| !c.hint.is_empty())
}

impl Render for StructurePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = *Palette::get(cx);
        let main = main_command(&*self.structure).map(|c| c.id);
        let buttons = self.structure.commands().iter().map(|command| {
            let button = if Some(command.id) == main { primary_button(command.id, command.label, &p) } else { text_button(command.id, command.label, &p) };
            let button = if command.hint.is_empty() { button } else { button.tip(command.hint) };
            button.on_click(cx.listener(move |this, _, window, cx| this.run(command, window, cx)))
        });
        let buttons: Vec<_> = buttons.collect();
        let this = cx.entity();
        let demos = self.structure.demos();
        let demos = Button::new("demos").small().outline().dropdown_caret(true).label("示例").dropdown_menu(move |menu, _, _| {
            demos.iter().fold(menu, |menu, demo| {
                let this = this.clone();
                menu.item(PopupMenuItem::new(demo.label).on_click(move |_, _, cx| this.update(cx, |this, cx| this.play(demo, Start::Playing, cx))))
            })
        });
        let hint = main_command(&*self.structure).map_or("", |c| c.hint);
        let controls = toolbar(&p)
            .when(!hint.is_empty(), |d| d.child(div().w(px(210.)).child(Input::new(&self.input).aria_label(hint))))
            .child(div().flex().flex_wrap().gap_2().children(buttons))
            .child(div().flex().items_center().gap_2().child(demos).child(text_button("clear", "清空", &p).on_click(cx.listener(|this, _, _, cx| this.clear(cx)))))
            .children(self.error.clone().map(|why| problem(why, &p)));
        div().size_full().flex().flex_col().child(controls).child(div().flex_1().min_h_0().child(self.view.clone()))
    }
}
