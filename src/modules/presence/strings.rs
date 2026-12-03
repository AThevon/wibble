//! The presence module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("presence.title", "Away and back"),
        (
            "presence.away",
            "Doze off when I step away, wake when I'm back",
        ),
        (
            "presence.away_about",
            "From how long the keyboard and pointer were still; never what you type.",
        ),
        ("presence.late", "Yawn late at night"),
        (
            "presence.late_about",
            "Between 23:00 and 05:00, while you keep working.",
        ),
        (
            "presence.remark_late",
            "Getting late, isn't it? I'm a little sleepy.",
        ),
        (
            "presence.unreadable",
            "The away and back settings could not be read, so the defaults apply ({why}).",
        ),
        ("presence.unsaved", "A change could not be saved ({why})."),
    ],
    fr: &[
        ("presence.title", "Absence et retour"),
        (
            "presence.away",
            "Somnoler quand je m’éloigne, se réveiller à mon retour",
        ),
        (
            "presence.away_about",
            "D’après le temps depuis lequel le clavier et le pointeur n’ont pas bougé\u{a0}; \
             jamais ce que vous tapez.",
        ),
        ("presence.late", "Bâiller tard le soir"),
        (
            "presence.late_about",
            "Entre 23\u{a0}h et 5\u{a0}h, tant que vous travaillez encore.",
        ),
        (
            "presence.remark_late",
            "Il se fait tard, non\u{a0}? Je pique un peu du nez.",
        ),
        (
            "presence.unreadable",
            "Les réglages d’absence et de retour n’ont pas pu être lus\u{a0}: ceux par défaut \
             s’appliquent ({why}).",
        ),
        (
            "presence.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
    ],
};
