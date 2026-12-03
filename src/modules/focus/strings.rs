//! The focus module's texts. macOS calls a Focus "Concentration" in French.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("focus.title", "Focus"),
        ("focus.follow", "Quiet during a Focus"),
        (
            "focus.follow_about",
            "While any macOS Focus is on (Do Not Disturb, Work…), {name} keeps calm.",
        ),
        (
            "focus.seen_signal",
            "Wibble follows the Focus through your Shortcuts automations.",
        ),
        (
            "focus.seen_database",
            "Wibble reads the Focus macOS keeps (Full Disk Access).",
        ),
        (
            "focus.seen_both",
            "Wibble reads the Focus macOS keeps (Full Disk Access) and follows your Shortcuts \
             automations.",
        ),
        (
            "focus.seen_nothing",
            "Wibble can’t see Focus: Full Disk Access, or the two Shortcuts automations on the Focus page.",
        ),
        ("focus.menu", "Stay calm"),
        (
            "focus.unreadable",
            "The Focus settings could not be read, so the defaults apply ({why}).",
        ),
        ("focus.unsaved", "A change could not be saved ({why})."),
    ],
    fr: &[
        ("focus.title", "Concentration"),
        ("focus.follow", "Calme pendant une Concentration"),
        (
            "focus.follow_about",
            "Tant qu’une Concentration de macOS est activée (Ne pas déranger, Travail…), \
             {name} reste calme.",
        ),
        (
            "focus.seen_signal",
            "Wibble suit la Concentration grâce à vos automatisations Raccourcis.",
        ),
        (
            "focus.seen_database",
            "Wibble lit la Concentration que macOS tient à jour (accès complet au disque).",
        ),
        (
            "focus.seen_both",
            "Wibble lit la Concentration que macOS tient à jour (accès complet au disque) et \
             suit vos automatisations Raccourcis.",
        ),
        (
            "focus.seen_nothing",
            "Wibble ne voit pas la Concentration\u{a0}: accès complet au disque, ou les deux automatisations Raccourcis de la page Concentration.",
        ),
        ("focus.menu", "Rester calme"),
        (
            "focus.unreadable",
            "Les réglages de Concentration n’ont pas pu être lus\u{a0}: ceux par défaut \
             s’appliquent ({why}).",
        ),
        (
            "focus.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
    ],
};
