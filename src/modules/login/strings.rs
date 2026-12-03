//! The login module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("login.title", "Open at login"),
        ("login.open", "Open Wibble at login"),
        ("login.approval", "macOS is waiting for you"),
        (
            "login.approval_about",
            "Wibble will open at login once you allow it: in System Settings, General, Login \
             Items, turn Wibble on.",
        ),
        ("login.items", "Open Login Items"),
        (
            "login.not_found",
            "macOS does not see Wibble as an app it can open at login. Quit Wibble, check that \
             it is in your Applications folder, open it from there, then try again.",
        ),
        (
            "login.seat_loose",
            "This build runs from the checkout: only the Wibble app in the Applications folder \
             can open at login.",
        ),
        (
            "login.seat_temporary",
            "Wibble is not in your Applications folder yet: it runs from its disk image, or \
             from a temporary copy macOS made. Move it there first, then it can open at login.",
        ),
        (
            "login.seat_elsewhere",
            "Wibble can open at login once it is in your Applications folder: quit it, move it \
             there, and open it again.",
        ),
        (
            "login.quiet",
            "A safe boot, or a run with its own folder: the login item is left as it is until \
             Wibble starts as usual.",
        ),
        ("login.refused", "macOS refused the change ({why})."),
    ],
    fr: &[
        ("login.title", "Ouverture à la connexion"),
        ("login.open", "Ouvrir Wibble à la connexion"),
        ("login.approval", "macOS attend votre accord"),
        (
            "login.approval_about",
            "Wibble s’ouvrira à la connexion une fois autorisé\u{a0}: dans Réglages Système, \
             Général, Ouverture, activez Wibble.",
        ),
        ("login.items", "Ouvrir les réglages d’ouverture"),
        (
            "login.not_found",
            "macOS ne voit pas Wibble comme une app qu’il peut ouvrir à la connexion. Quittez \
             Wibble, vérifiez qu’il est dans votre dossier Applications, ouvrez-le depuis là, \
             puis réessayez.",
        ),
        (
            "login.seat_loose",
            "Cette version tourne depuis le dépôt\u{a0}: seule l’app Wibble du dossier \
             Applications peut s’ouvrir à la connexion.",
        ),
        (
            "login.seat_temporary",
            "Wibble n’est pas encore dans votre dossier Applications\u{a0}: il tourne depuis \
             son image disque, ou depuis une copie temporaire faite par macOS. Déplacez-le \
             d’abord, il pourra ensuite s’ouvrir à la connexion.",
        ),
        (
            "login.seat_elsewhere",
            "Wibble pourra s’ouvrir à la connexion une fois dans votre dossier \
             Applications\u{a0}: quittez-le, déplacez-le, puis ouvrez-le à nouveau.",
        ),
        (
            "login.quiet",
            "Un démarrage sans échec, ou un lancement avec son propre dossier\u{a0}: \
             l’ouverture à la connexion reste telle quelle jusqu’à un lancement normal de Wibble.",
        ),
        ("login.refused", "macOS a refusé le changement ({why})."),
    ],
};
