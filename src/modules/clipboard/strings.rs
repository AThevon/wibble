//! The clipboard module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("clipboard.title", "Clipboard history"),
        ("clipboard.card", "Clipboard"),
        ("clipboard.on", "Keep what I copy"),
        (
            "clipboard.on_about",
            "The last 20 texts copied, never passwords, on this Mac only.",
        ),
        ("clipboard.keep", "Keep the history after Wibble quits"),
        (
            "clipboard.keep_about",
            "Off, it is forgotten when Wibble quits. On, it stays on this Mac.",
        ),
        ("clipboard.clear", "Clear the history"),
        ("clipboard.menu_clear", "Clear clipboard history"),
        ("clipboard.open_privacy", "Open Privacy & Security"),
        (
            "clipboard.refused",
            "macOS did not let Wibble read what you copied: allow it in System Settings › \
             Privacy & Security › Paste from Other Apps.",
        ),
        ("clipboard.cannot_read", "Cannot read what you copy"),
        ("clipboard.cannot_detail", "Allow it in Settings"),
        ("clipboard.nothing", "Nothing copied yet"),
        (
            "clipboard.nothing_detail",
            "Copy some text and it shows here",
        ),
        ("clipboard.more", "{n} more"),
        ("clipboard.more_one", "1 more"),
        ("clipboard.again", "Copy again"),
        ("clipboard.copy", "Copy"),
        ("clipboard.last", "Last copy"),
        ("clipboard.kept", "{n} of {max} kept"),
        ("clipboard.now", "just now"),
        ("clipboard.minutes", "{n} min ago"),
        ("clipboard.hours", "{n} h ago"),
        ("clipboard.yesterday", "yesterday"),
        ("clipboard.days", "{n} days ago"),
        ("clipboard.show_card", "Show copied text on the card"),
        (
            "clipboard.show_card_about",
            "Off, the card shows dots. Always dots during a call.",
        ),
        (
            "clipboard.hidden_call",
            "Kept from view during a call or a screen share. Copy still works.",
        ),
        (
            "clipboard.unreadable",
            "The clipboard settings could not be read, so the defaults apply ({why}).",
        ),
        ("clipboard.unsaved", "A change could not be saved ({why})."),
        (
            "clipboard.card_about",
            "What you copied last, to copy it again.",
        ),
    ],
    fr: &[
        ("clipboard.title", "Historique du presse-papiers"),
        ("clipboard.card", "Presse-papiers"),
        ("clipboard.on", "Garder ce que je copie"),
        (
            "clipboard.on_about",
            "Les 20 derniers textes copiés, jamais les mots de passe, sur ce Mac seulement.",
        ),
        ("clipboard.keep", "Garder l’historique quand Wibble quitte"),
        (
            "clipboard.keep_about",
            "Désactivé, il est oublié quand Wibble quitte. Activé, il reste sur ce Mac.",
        ),
        ("clipboard.clear", "Effacer l’historique"),
        (
            "clipboard.menu_clear",
            "Effacer l’historique du presse-papiers",
        ),
        (
            "clipboard.open_privacy",
            "Ouvrir Confidentialité et sécurité",
        ),
        (
            "clipboard.refused",
            "macOS n’a pas laissé Wibble lire ce que vous avez copié\u{a0}: autorisez-le dans \
             Réglages Système › Confidentialité et sécurité › Coller depuis d’autres apps.",
        ),
        (
            "clipboard.cannot_read",
            "Ne peut pas lire ce que vous copiez",
        ),
        ("clipboard.cannot_detail", "Autorisez-le dans les réglages"),
        ("clipboard.nothing", "Rien de copié pour l’instant"),
        (
            "clipboard.nothing_detail",
            "Copiez un texte et il s’affiche ici",
        ),
        ("clipboard.more", "{n} autres"),
        ("clipboard.more_one", "1 autre"),
        ("clipboard.again", "Recopier"),
        ("clipboard.copy", "Copier"),
        ("clipboard.last", "Dernière copie"),
        ("clipboard.kept", "{n} sur {max} gardées"),
        ("clipboard.now", "à l’instant"),
        ("clipboard.minutes", "il y a {n}\u{a0}min"),
        ("clipboard.hours", "il y a {n}\u{a0}h"),
        ("clipboard.yesterday", "hier"),
        ("clipboard.days", "il y a {n}\u{a0}j"),
        (
            "clipboard.show_card",
            "Afficher le texte copié sur la carte",
        ),
        (
            "clipboard.show_card_about",
            "Éteint, la carte montre des points. Toujours des points pendant un appel.",
        ),
        (
            "clipboard.hidden_call",
            "Masqués pendant un appel ou un partage d’écran. Copier marche toujours.",
        ),
        (
            "clipboard.unreadable",
            "Les réglages du presse-papiers n’ont pas pu être lus\u{a0}: ceux par défaut \
             s’appliquent ({why}).",
        ),
        (
            "clipboard.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
        (
            "clipboard.card_about",
            "Ce que vous avez copié en dernier, à recopier.",
        ),
    ],
};
