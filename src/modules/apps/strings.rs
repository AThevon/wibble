//! The apps module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("apps.title", "Apps"),
        ("apps.on", "Look up when I switch apps"),
        ("apps.on_about", "Never for calls, slides or videos."),
        (
            "apps.unreadable",
            "The apps settings could not be read, so the defaults apply ({why}).",
        ),
        ("apps.unsaved", "A change could not be saved ({why})."),
    ],
    fr: &[
        ("apps.title", "Apps"),
        ("apps.on", "Lever les yeux quand je change d’app"),
        (
            "apps.on_about",
            "Jamais pour les appels, les présentations ou les vidéos.",
        ),
        (
            "apps.unreadable",
            "Les réglages des apps n’ont pas pu être lus\u{a0}: ceux par défaut s’appliquent \
             ({why}).",
        ),
        (
            "apps.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
    ],
};
