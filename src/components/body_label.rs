use gtk::prelude::*;
use whatsapp::markup::Mention;

use crate::integrations::summary;

pub fn has_markers(text: &str) -> bool {
    summary::has_spoilers(text)
}

pub fn set(label: &gtk::Label, text: &str, mentions: &[Mention], revealed: bool) {
    if summary::is_big_emoji(text) {
        set_big(label, true);
        label.set_label(&summary::strip_spoilers(text));
    } else {
        set_big(label, false);
        label.set_label(&summary::pango_markup(text, mentions, revealed));
    }
}

pub fn reveal(label: &gtk::Label, text: &str, mentions: &[Mention]) {
    label.set_label(&summary::pango_markup(text, mentions, true));
}

fn set_big(label: &gtk::Label, big: bool) {
    label.set_use_markup(!big);
    if big {
        label.add_css_class("title-1");
    } else {
        label.remove_css_class("title-1");
    }
}
