//! The "check for a new version" button. Nothing is sent until it is clicked; the line next to it
//! says who is contacted. The request (`polytabletop_core::update`) runs on its own thread.

use crate::{gui_i18n, share};
use eframe::egui;
use polytabletop_core::i18n::tr_in;
use polytabletop_core::update::{self, Outcome};
use std::sync::mpsc::{channel, Receiver};

#[derive(Default)]
pub(crate) struct UpdateCheck {
    waiting: Option<Receiver<Outcome>>,
    answer: Option<Outcome>,
}

impl UpdateCheck {
    pub(crate) fn ui(&mut self, ui: &mut egui::Ui) {
        let lang = gui_i18n::lang();
        // egui does not reorder right-to-left text itself
        let shown = |s: String| {
            if lang.is_rtl() {
                gui_i18n::visual_rtl(&s)
            } else {
                s
            }
        };
        let current = env!("PT_VERSION");
        if let Some(outcome) = self.waiting.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.answer = Some(outcome);
            self.waiting = None;
        }
        ui.horizontal_wrapped(|ui| {
            let button = egui::Button::new(shown(tr_in(lang.core(), "upd.button").into()));
            if ui.add_enabled(self.waiting.is_none(), button).clicked() {
                let (tx, rx) = channel();
                let ctx = ui.ctx().clone();
                std::thread::spawn(move || {
                    let _ = tx.send(update::check(current));
                    ctx.request_repaint();
                });
                self.waiting = Some(rx);
                self.answer = None;
            }
            ui.small(shown(update::notice(lang.core())));
        });
        if self.waiting.is_some() {
            ui.label(shown(tr_in(lang.core(), "upd.checking").into()));
        }
        if let Some(outcome) = &self.answer {
            ui.label(shown(update::message(outcome, current, lang.core())));
            if outcome.wants_link() && ui.link(update::RELEASES_PAGE).clicked() {
                // if no browser opens, the address stays on screen
                let _ = share::open_url(update::RELEASES_PAGE);
            }
        }
    }
}
