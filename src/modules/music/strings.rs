//! The music module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("music.title", "Music"),
        ("music.on", "Dance to the music"),
        ("music.listen", "Listen to what Music plays"),
        (
            "music.on_about",
            "When Music or Spotify plays, from the notices they post: no permission.",
        ),
        ("music.ask_tempo", "Ask Music the tempo"),
        (
            "music.tempo_on",
            "Wibble asks Music each new song's tempo; macOS asks you once whether it may.",
        ),
        (
            "music.tempo_off",
            "Off: the dance keeps {bpm} beats per minute, and Wibble never asks Music anything.",
        ),
        (
            "music.refused",
            "Music did not let Wibble ask: allow it in System Settings › Privacy & Security › \
             Automation, then turn “Ask Music the tempo” off and on.",
        ),
        (
            "music.unreadable",
            "The music settings could not be read, so the defaults apply ({why}).",
        ),
        ("music.unsaved", "A change could not be saved ({why})."),
    ],
    fr: &[
        ("music.title", "Musique"),
        ("music.on", "Danser sur la musique"),
        ("music.listen", "Écouter ce que joue Musique"),
        (
            "music.on_about",
            "Quand Musique ou Spotify joue, d’après les avis qu’ils diffusent\u{a0}: aucune \
             autorisation.",
        ),
        ("music.ask_tempo", "Demander le tempo à Musique"),
        (
            "music.tempo_on",
            "Wibble demande à Musique le tempo de chaque nouveau morceau\u{a0}; macOS vous \
             demande une fois s’il le peut.",
        ),
        (
            "music.tempo_off",
            "Désactivé\u{a0}: la danse garde {bpm} battements par minute, et Wibble ne demande \
             jamais rien à Musique.",
        ),
        (
            "music.refused",
            "Musique n’a pas laissé Wibble demander\u{a0}: autorisez-le dans Réglages Système › \
             Confidentialité et sécurité › Automatisation, puis désactivez et réactivez \
             «\u{a0}Demander le tempo à Musique\u{a0}».",
        ),
        (
            "music.unreadable",
            "Les réglages de la musique n’ont pas pu être lus\u{a0}: ceux par défaut \
             s’appliquent ({why}).",
        ),
        (
            "music.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
    ],
};
