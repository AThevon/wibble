//! The disk space module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("disk.title", "Disk space"),
        ("disk.on", "Keep an eye on the free space"),
        ("disk.on_about", "Nothing leaves your Mac."),
        ("disk.warn", "Warn me below"),
        (
            "disk.warn_about",
            "Below this, {name} gives you a sign, once.",
        ),
        ("disk.plenty", "Plenty of room"),
        ("disk.filling", "Getting full"),
        ("disk.almost_full", "Almost full"),
        ("disk.free", "{free} free of {total}"),
        (
            "disk.glance_full",
            "Your disk is nearly full: {free} left. A little tidy-up?",
        ),
        ("disk.percent", "{n}%"),
        ("disk.mb", "{n}\u{a0}MB"),
        ("disk.gb", "{n}\u{a0}GB"),
        ("disk.tb", "{n}\u{a0}TB"),
        (
            "disk.unreadable",
            "The disk space settings could not be read, so the defaults apply ({why}).",
        ),
        ("disk.unsaved", "A change could not be saved ({why})."),
        ("disk.card_about", "The space left on your disk."),
        ("disk.more_free", "Free"),
        ("disk.more_size", "Size"),
        ("disk.more_used", "Used"),
        ("disk.sheet_marks", "{filling} · {full}"),
        ("disk.sheet_used", "Used {used}"),
    ],
    fr: &[
        ("disk.title", "Espace disque"),
        ("disk.on", "Garder un œil sur l’espace libre"),
        ("disk.on_about", "Rien ne quitte votre Mac."),
        ("disk.warn", "Me prévenir en dessous de"),
        (
            "disk.warn_about",
            "Sous ce seuil, {name} vous fait signe une fois.",
        ),
        ("disk.plenty", "Largement de la place"),
        ("disk.filling", "Se remplit"),
        ("disk.almost_full", "Presque plein"),
        ("disk.free", "{free} libres sur {total}"),
        (
            "disk.glance_full",
            "Votre disque est presque plein\u{a0}: il reste {free}. Un petit rangement\u{a0}?",
        ),
        ("disk.percent", "{n}\u{a0}%"),
        ("disk.mb", "{n}\u{a0}Mo"),
        ("disk.gb", "{n}\u{a0}Go"),
        ("disk.tb", "{n}\u{a0}To"),
        (
            "disk.unreadable",
            "Les réglages de l’espace disque n’ont pas pu être lus\u{a0}: ceux par défaut s’appliquent ({why}).",
        ),
        (
            "disk.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
        ("disk.card_about", "La place qui reste sur votre disque."),
        ("disk.more_free", "Libre"),
        ("disk.more_size", "Taille"),
        ("disk.more_used", "Occupé"),
        ("disk.sheet_marks", "{filling} · {full}"),
        ("disk.sheet_used", "Utilisé {used}"),
    ],
};
