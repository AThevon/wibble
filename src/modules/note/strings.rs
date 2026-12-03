//! The sticky note's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("note.title", "Sticky note"),
        ("note.on", "Keep a sticky note"),
        ("note.on_about", "Up to 280 characters."),
        ("note.hint", "Water the basil"),
        ("note.clear", "Clear"),
        ("note.empty", "Nothing noted yet"),
        ("note.invite", "Click to write one"),
        (
            "note.unreadable",
            "The sticky note could not be read, so it starts empty ({why}).",
        ),
        ("note.unsaved", "The note could not be saved ({why})."),
        ("note.card_about", "A sticky note you write in the pocket."),
    ],
    fr: &[
        ("note.title", "Pense-bête"),
        ("note.on", "Garder un pense-bête"),
        ("note.on_about", "Jusqu’à 280 caractères."),
        ("note.hint", "Arroser le basilic"),
        ("note.clear", "Effacer"),
        ("note.empty", "Rien de noté"),
        ("note.invite", "Cliquez pour noter"),
        (
            "note.unreadable",
            "Le pense-bête n’a pas pu être lu\u{a0}: il repart vide ({why}).",
        ),
        (
            "note.unsaved",
            "La note n’a pas pu être enregistrée ({why}).",
        ),
        (
            "note.card_about",
            "Un pense-bête que vous écrivez dans la poche.",
        ),
    ],
};
