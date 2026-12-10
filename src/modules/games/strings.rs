//! The games module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("games.title", "Games"),
        ("games.on", "Step aside during games"),
        (
            "games.on_about",
            "An app that says it is a game, a Steam game, or one counted below. Never full screen alone.",
        ),
        ("games.meanwhile", "While you play"),
        ("games.meanwhile_edge", "Waiting at the edge"),
        ("games.meanwhile_stay", "In sight, quiet"),
        (
            "games.meanwhile_vanish",
            "Out of sight, nothing left on screen",
        ),
        ("games.films", "Also during a full-screen film"),
        (
            "games.films_about",
            "A video playing in full screen, in a player or a browser.",
        ),
        ("games.since", "A game since {time}: {app}."),
        (
            "games.film_since",
            "A film in full screen since {time}: {app}.",
        ),
        ("games.says", "{app} says it is a game."),
        (
            "games.steam",
            "{app} comes from Steam: it counts as a game.",
        ),
        ("games.marked", "You count {app} as a game."),
        ("games.ignore", "Not a game: ignore {app}"),
        ("games.unmark", "Not a game after all: {app}"),
        ("games.mark", "Count {app} as a game"),
        ("games.marked_list", "Counted as games: {apps}."),
        ("games.ignored_list", "Not games: {apps}."),
        ("games.forget", "Forget these choices"),
        ("games.an_app", "an app"),
        (
            "games.unreadable",
            "The games settings could not be read, so the defaults apply ({why}).",
        ),
        ("games.unsaved", "A change could not be saved ({why})."),
    ],
    fr: &[
        ("games.title", "Jeux"),
        ("games.on", "S’écarter pendant les jeux"),
        (
            "games.on_about",
            "Une app qui se dit jeu, un jeu Steam, ou une app comptée ci-dessous. Jamais le plein écran seul.",
        ),
        ("games.meanwhile", "Pendant que vous jouez"),
        ("games.meanwhile_edge", "En attente au bord"),
        ("games.meanwhile_stay", "En vue, silencieux"),
        ("games.meanwhile_vanish", "Hors de vue, rien à l’écran"),
        ("games.films", "Aussi pendant un film en plein écran"),
        (
            "games.films_about",
            "Une vidéo qui joue en plein écran, dans un lecteur ou un navigateur.",
        ),
        ("games.since", "Un jeu depuis {time}\u{a0}: {app}."),
        (
            "games.film_since",
            "Un film en plein écran depuis {time}\u{a0}: {app}.",
        ),
        ("games.says", "{app} se dit jeu."),
        (
            "games.steam",
            "{app} vient de Steam\u{a0}: il compte comme un jeu.",
        ),
        ("games.marked", "Vous comptez {app} comme un jeu."),
        ("games.ignore", "Pas un jeu\u{a0}: ignorer {app}"),
        ("games.unmark", "Finalement pas un jeu\u{a0}: {app}"),
        ("games.mark", "Compter {app} comme un jeu"),
        ("games.marked_list", "Comptés comme jeux\u{a0}: {apps}."),
        ("games.ignored_list", "Pas des jeux\u{a0}: {apps}."),
        ("games.forget", "Oublier ces choix"),
        ("games.an_app", "une app"),
        (
            "games.unreadable",
            "Les réglages des jeux n’ont pas pu être lus\u{a0}: ceux par défaut s’appliquent ({why}).",
        ),
        (
            "games.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
    ],
};
