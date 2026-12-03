//! The report module's texts, and the sheet's (the core draws it).

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("report.title", "Report a problem"),
        ("report.menu", "Report a problem…"),
        ("report.open_title", "Something went wrong?"),
        (
            "report.open_about",
            "Wibble writes a short report you can read, copy and send. Nothing is sent by \
             itself.",
        ),
        ("report.open", "See the report"),
        (
            "report.crashed",
            "Wibble stopped without warning the last time it ran. The report says where.",
        ),
        (
            "report.say_crashed",
            "Something tripped me up last time. “Report a problem”, in my menu, shows what.",
        ),
        ("report.sheet_title", "Report a problem"),
        (
            "report.sheet_intro",
            "Read it, copy it, send it yourself. Wibble sends nothing.",
        ),
        (
            "report.sheet_none",
            "No name, no file, no calendar or reminder title, nothing you copied or wrote.",
        ),
        (
            "report.sheet_to",
            "Paste it in a message to {address}, with a word about what you were doing.",
        ),
        (
            "report.sheet_to_nobody",
            "Paste it in a message to the person who gave you Wibble, with a word about what \
             you were doing.",
        ),
        ("report.copy", "Copy the report"),
        ("report.copied", "Copied"),
        ("report.show_log", "Show the log in Finder"),
        ("report.close", "Close"),
        ("report.text_label", "The report"),
    ],
    fr: &[
        ("report.title", "Signaler un problème"),
        ("report.menu", "Signaler un problème…"),
        ("report.open_title", "Quelque chose s’est mal passé\u{a0}?"),
        (
            "report.open_about",
            "Wibble écrit un court rapport que vous pouvez lire, copier et envoyer. Rien ne \
             part tout seul.",
        ),
        ("report.open", "Voir le rapport"),
        (
            "report.crashed",
            "Wibble s’est arrêté sans prévenir la dernière fois. Le rapport dit où.",
        ),
        (
            "report.say_crashed",
            "Quelque chose m’a fait tomber la dernière fois. «\u{a0}Signaler un \
             problème\u{a0}», dans mon menu, montre quoi.",
        ),
        ("report.sheet_title", "Signaler un problème"),
        (
            "report.sheet_intro",
            "Lisez-le, copiez-le, envoyez-le vous-même. Wibble n’envoie rien.",
        ),
        (
            "report.sheet_none",
            "Aucun nom, aucun fichier, aucun titre d’agenda ou de rappel, rien de copié ni \
             d’écrit.",
        ),
        (
            "report.sheet_to",
            "À coller dans un message à {address}, avec un mot sur ce qui se passait.",
        ),
        (
            "report.sheet_to_nobody",
            "À coller dans un message à la personne qui a donné Wibble, avec un mot sur ce \
             qui se passait.",
        ),
        ("report.copy", "Copier le rapport"),
        ("report.copied", "Copié"),
        ("report.show_log", "Afficher le journal dans le Finder"),
        ("report.close", "Fermer"),
        ("report.text_label", "Le rapport"),
    ],
};
