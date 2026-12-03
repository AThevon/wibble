//! The updates module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("updates.title", "Updates"),
        ("updates.automatic", "Check for updates automatically"),
        (
            "updates.automatic_about",
            "Once a day, Wibble asks wibble.pet whether a new version is out. Nothing about you goes with it.",
        ),
        ("updates.say_running", "This is Wibble {version}."),
        (
            "updates.say_safe_boot",
            "A safe boot: no update check until Wibble starts again.",
        ),
        (
            "updates.say_no_key",
            "This build cannot update itself: it carries no update key.",
        ),
        (
            "updates.say_missing",
            "This build cannot update itself: it was made without the updater. The app from \
             Wibble's releases can.",
        ),
        ("updates.say_broken", "This launch cannot update itself."),
        ("updates.check_now", "Check now"),
        ("updates.move_title", "Not in Applications yet"),
        (
            "updates.move_about",
            "An update can’t install from here: move Wibble to Applications first.",
        ),
        ("updates.move", "Move to Applications…"),
        ("updates.menu", "Check for updates…"),
        ("updates.broken", "The updater could not start ({why})."),
        (
            "updates.unreadable",
            "The update settings could not be read, so the defaults apply ({why}).",
        ),
        ("updates.unsaved", "A change could not be saved ({why})."),
    ],
    fr: &[
        ("updates.title", "Mises à jour"),
        (
            "updates.automatic",
            "Rechercher les mises à jour automatiquement",
        ),
        (
            "updates.automatic_about",
            "Une fois par jour, Wibble demande à wibble.pet s’il y a une nouvelle version. Rien sur vous n’est envoyé.",
        ),
        ("updates.say_running", "Voici Wibble {version}."),
        (
            "updates.say_safe_boot",
            "Un démarrage sans échec\u{a0}: pas de recherche de mise à jour avant le prochain \
             lancement de Wibble.",
        ),
        (
            "updates.say_no_key",
            "Cette version ne peut pas se mettre à jour\u{a0}: elle n’a pas de clé de mise à jour.",
        ),
        (
            "updates.say_missing",
            "Cette version ne peut pas se mettre à jour\u{a0}: elle a été construite sans l’outil \
             de mise à jour. L’app des versions publiées de Wibble le peut.",
        ),
        (
            "updates.say_broken",
            "Ce lancement ne peut pas se mettre à jour.",
        ),
        ("updates.check_now", "Rechercher maintenant"),
        ("updates.move_title", "Pas encore dans Applications"),
        (
            "updates.move_about",
            "Une mise à jour ne s’installe pas d’ici\u{a0}: déplacez d’abord Wibble dans Applications.",
        ),
        ("updates.move", "Déplacer dans Applications…"),
        ("updates.menu", "Rechercher les mises à jour…"),
        (
            "updates.broken",
            "L’outil de mise à jour n’a pas pu démarrer ({why}).",
        ),
        (
            "updates.unreadable",
            "Les réglages des mises à jour n’ont pas pu être lus\u{a0}: ceux par défaut s’appliquent ({why}).",
        ),
        (
            "updates.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
    ],
};
