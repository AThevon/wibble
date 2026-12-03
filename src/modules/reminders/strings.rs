//! The reminders module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("reminders.title", "Reminders"),
        ("reminders.on", "Show what is due"),
        (
            "reminders.on_about",
            "From the Reminders app. Nothing leaves your Mac.",
        ),
        ("reminders.nudge", "Nudge me when one is due"),
        (
            "reminders.nudge_about",
            "{name} gives you a little nudge when a reminder's time comes.",
        ),
        ("reminders.open_privacy", "Open Privacy & Security"),
        (
            "reminders.refused",
            "macOS does not let Wibble see your reminders: allow it in System Settings › \
             Privacy & Security › Reminders.",
        ),
        (
            "reminders.no_app",
            "Only the Wibble app can ask to see your reminders, not a build run from its source.",
        ),
        (
            "reminders.not_done",
            "That reminder could not be marked done ({why}).",
        ),
        ("reminders.cannot_see", "Cannot see your reminders"),
        ("reminders.cannot_detail", "Allow it in Settings"),
        ("reminders.asking", "Waiting for your answer"),
        (
            "reminders.asking_detail",
            "macOS asks if {name} may see your reminders",
        ),
        ("reminders.looking", "Looking at your lists"),
        ("reminders.nothing_due", "Nothing due today"),
        ("reminders.more_today", "{n} more today"),
        ("reminders.later", "{n} for later"),
        ("reminders.due_at", "{title}, due {time}"),
        ("reminders.was_due", "{title}, was due {time}"),
        ("reminders.today", "{title}, today"),
        ("reminders.since_yesterday", "{title}, since yesterday"),
        ("reminders.still_to_do", "{title}, still to do"),
        ("reminders.untitled", "A reminder"),
        ("reminders.done", "Done"),
        ("reminders.row_due_at", "Due {time}"),
        ("reminders.row_was_due", "Was due {time}"),
        ("reminders.row_today", "Today"),
        ("reminders.row_yesterday", "Since yesterday"),
        ("reminders.row_late", "Still to do"),
        ("reminders.check_yesterday", "yesterday"),
        ("reminders.check_late", "late"),
        ("reminders.panel_later", "{n} more for later, in Reminders"),
        ("reminders.am", "{h}\u{a0}am"),
        ("reminders.am_minutes", "{h}:{m}\u{a0}am"),
        ("reminders.pm", "{h}\u{a0}pm"),
        ("reminders.pm_minutes", "{h}:{m}\u{a0}pm"),
        (
            "reminders.unreadable",
            "The reminders settings could not be read, so the defaults apply ({why}).",
        ),
        ("reminders.unsaved", "A change could not be saved ({why})."),
        ("reminders.card_about", "The next thing to do, to tick off."),
    ],
    fr: &[
        ("reminders.title", "Rappels"),
        ("reminders.on", "Afficher ce qui est à faire"),
        (
            "reminders.on_about",
            "Depuis l’app Rappels. Rien ne quitte votre Mac.",
        ),
        ("reminders.nudge", "Me faire signe à l’heure d’un rappel"),
        (
            "reminders.nudge_about",
            "{name} vous fait un petit signe quand l’heure d’un rappel arrive.",
        ),
        (
            "reminders.open_privacy",
            "Ouvrir Confidentialité et sécurité",
        ),
        (
            "reminders.refused",
            "macOS ne laisse pas Wibble voir vos rappels\u{a0}: autorisez-le dans Réglages \
             Système › Confidentialité et sécurité › Rappels.",
        ),
        (
            "reminders.no_app",
            "Seule l’app Wibble peut demander à voir vos rappels, pas une version lancée depuis \
             son code.",
        ),
        (
            "reminders.not_done",
            "Ce rappel n’a pas pu être marqué comme fait ({why}).",
        ),
        ("reminders.cannot_see", "Ne voit pas vos rappels"),
        ("reminders.cannot_detail", "Autorisez-le dans les réglages"),
        ("reminders.asking", "En attente de votre réponse"),
        (
            "reminders.asking_detail",
            "macOS demande si {name} peut voir vos rappels",
        ),
        ("reminders.looking", "Regarde vos listes"),
        ("reminders.nothing_due", "Rien de prévu aujourd’hui"),
        ("reminders.more_today", "Encore {n} aujourd’hui"),
        ("reminders.later", "{n} pour plus tard"),
        ("reminders.due_at", "{title}, à {time}"),
        ("reminders.was_due", "{title}, prévu à {time}"),
        ("reminders.today", "{title}, aujourd’hui"),
        ("reminders.since_yesterday", "{title}, depuis hier"),
        ("reminders.still_to_do", "{title}, encore à faire"),
        ("reminders.untitled", "Un rappel"),
        ("reminders.done", "Fait"),
        ("reminders.row_due_at", "À {time}"),
        ("reminders.row_was_due", "Prévu à {time}"),
        ("reminders.row_today", "Aujourd’hui"),
        ("reminders.row_yesterday", "Depuis hier"),
        ("reminders.row_late", "Encore à faire"),
        ("reminders.check_yesterday", "hier"),
        ("reminders.check_late", "en retard"),
        (
            "reminders.panel_later",
            "Encore {n} pour plus tard, dans Rappels",
        ),
        ("reminders.am", "{h}\u{a0}h"),
        ("reminders.am_minutes", "{h}\u{a0}h\u{a0}{m}"),
        ("reminders.pm", "{h}\u{a0}h"),
        ("reminders.pm_minutes", "{h}\u{a0}h\u{a0}{m}"),
        (
            "reminders.unreadable",
            "Les réglages des rappels n’ont pas pu être lus\u{a0}: ceux par défaut \
             s’appliquent ({why}).",
        ),
        (
            "reminders.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
        (
            "reminders.card_about",
            "La prochaine chose à faire, à cocher.",
        ),
    ],
};
