//! The licences module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("licences.title", "Licences"),
        ("licences.link", "What Wibble is built with"),
        (
            "licences.link_about",
            "Its code is open, its creatures are not; the fonts and the open-source pieces \
             inside.",
        ),
        ("licences.own", "Wibble"),
        (
            "licences.code",
            "Wibble's code is under the MIT licence: anyone may read it, change it and reuse \
             it.",
        ),
        (
            "licences.creatures",
            "Its creatures (the five wibbles, their shapes, their moves and their voices) and \
             the name Wibble are not: all rights reserved. © 2026 Adrien Thevon.",
        ),
        ("licences.fonts", "Fonts"),
        ("licences.updates", "Updates"),
        ("licences.rust", "Rust"),
        ("licences.item", "{what}: {licence}"),
        ("licences.texts", "The full texts"),
        ("licences.texts_title", "Every licence, word for word"),
        (
            "licences.texts_about",
            "A text file kept inside Wibble. It opens in your text editor.",
        ),
        ("licences.texts_open", "Open"),
        (
            "licences.texts_missing",
            "Every licence, word for word, is in {file}, beside Wibble's source.",
        ),
    ],
    fr: &[
        ("licences.title", "Licences"),
        ("licences.link", "De quoi Wibble est fait"),
        (
            "licences.link_about",
            "Son code est ouvert, ses créatures non\u{a0}; les polices et les briques libres à \
             l’intérieur.",
        ),
        ("licences.own", "Wibble"),
        (
            "licences.code",
            "Le code de Wibble est sous licence MIT\u{a0}: chacun peut le lire, le modifier et \
             le réutiliser.",
        ),
        (
            "licences.creatures",
            "Ses créatures (les cinq wibbles, leurs formes, leurs mouvements et leurs voix) et \
             le nom Wibble ne le sont pas\u{a0}: tous droits réservés. © 2026 Adrien Thevon.",
        ),
        ("licences.fonts", "Polices"),
        ("licences.updates", "Mises à jour"),
        ("licences.rust", "Rust"),
        ("licences.item", "{what}\u{a0}: {licence}"),
        ("licences.texts", "Les textes complets"),
        ("licences.texts_title", "Chaque licence, mot pour mot"),
        (
            "licences.texts_about",
            "Un fichier texte rangé dans Wibble. Il s’ouvre dans votre éditeur de texte.",
        ),
        ("licences.texts_open", "Ouvrir"),
        (
            "licences.texts_missing",
            "Chaque licence, mot pour mot, est dans {file}, à côté du code source de Wibble.",
        ),
    ],
};
