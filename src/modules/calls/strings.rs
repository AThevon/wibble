//! The calls module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("calls.title", "Calls"),
        ("calls.on", "Quiet during calls"),
        (
            "calls.on_about",
            "Whenever a microphone or camera is in use, in any app.",
        ),
        ("calls.leave", "Out of sight meanwhile"),
        (
            "calls.leave_about",
            "Off, it stays in sight, still and quiet.",
        ),
        ("calls.since", "In a call since {time}: {what}."),
        ("calls.mic_by", "the microphone is used by {apps}"),
        (
            "calls.mic_by_and_camera",
            "the microphone is used by {apps}, and a camera",
        ),
        ("calls.camera", "a camera is in use"),
        ("calls.mic", "a microphone is in use"),
        ("calls.an_app", "an app"),
        ("calls.ignore", "Not a call: ignore {app}"),
        ("calls.ignored", "The microphone of {apps} does not count."),
        ("calls.count_all", "Count every app again"),
        (
            "calls.unreadable",
            "The calls settings could not be read, so the defaults apply ({why}).",
        ),
        ("calls.unsaved", "A change could not be saved ({why})."),
    ],
    fr: &[
        ("calls.title", "Appels"),
        ("calls.on", "Calme pendant les appels"),
        (
            "calls.on_about",
            "Dès qu’un micro ou une caméra sert, quelle que soit l’app.",
        ),
        ("calls.leave", "Hors de vue pendant ce temps"),
        (
            "calls.leave_about",
            "Éteint, il reste en vue, immobile et silencieux.",
        ),
        ("calls.since", "En appel depuis {time}\u{a0}: {what}."),
        ("calls.mic_by", "le micro sert à {apps}"),
        (
            "calls.mic_by_and_camera",
            "le micro sert à {apps}, et une caméra",
        ),
        ("calls.camera", "une caméra sert"),
        ("calls.mic", "un micro sert"),
        ("calls.an_app", "une app"),
        ("calls.ignore", "Pas un appel\u{a0}: ignorer {app}"),
        ("calls.ignored", "Le micro de {apps} ne compte pas."),
        ("calls.count_all", "Compter de nouveau toutes les apps"),
        (
            "calls.unreadable",
            "Les réglages des appels n’ont pas pu être lus\u{a0}: ceux par défaut s’appliquent ({why}).",
        ),
        (
            "calls.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
    ],
};
