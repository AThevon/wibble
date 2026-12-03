//! The welcome's texts (`app::welcome`). `{name}` is the creature's name.

use super::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("welcome.progress", "Step {at} of {of}"),
        ("welcome.back", "Back"),
        ("welcome.skip", "Skip"),
        ("welcome.next", "Continue"),
        ("welcome.begin", "Let’s begin"),
        ("welcome.finish", "Let’s go"),
        ("welcome.skip_all", "Skip the welcome"),
        ("welcome.keys", "Keys"),
        ("welcome.keys_hint", "Keys (?)"),
        ("welcome.more", "More below"),
        ("welcome.key.return", "Return"),
        ("welcome.key.tab", "Tab"),
        ("welcome.key.escape", "Esc"),
        ("welcome.key.help", "?"),
        ("welcome.keys.return", "Continue"),
        ("welcome.keys.tab", "Move between the choices"),
        (
            "welcome.keys.escape",
            "Close it: it comes back at the next launch",
        ),
        ("welcome.keys.help", "Show or hide these keys"),
        ("welcome.hello.title", "Oh, hello!"),
        (
            "welcome.hello.body",
            "Something just hatched on your desktop. It’s yours. Let’s get to know each other.",
        ),
        ("welcome.again.title", "Hello again!"),
        (
            "welcome.again.body",
            "Nothing changes unless you change it here.",
        ),
        ("welcome.name.title", "What will you call it?"),
        ("welcome.name.label", "Name"),
        ("welcome.address.title", "Tu or vous?"),
        ("welcome.address.line", "Hello! Shall I show you my pocket?"),
        ("welcome.name.ideas", "Wibble|Mochi|Plume|Bloop|Pip"),
        ("welcome.colour.title", "Pick {name}’s colour"),
        ("welcome.pocket.title", "{name}’s pocket"),
        ("welcome.pocket.chips", "Start from"),
        ("welcome.pocket.chip.creature", "Just {name}"),
        ("welcome.pocket.chip.essentials", "Essentials"),
        ("welcome.pocket.chip.everything", "Everything"),
        ("welcome.pocket.cards", "Cards in the pocket"),
        ("welcome.pocket.urgent", "What matters now"),
        ("welcome.pocket.urgent_note", "Changes with the moment"),
        (
            "welcome.pocket.needs.calendars",
            "Will ask for your calendar",
        ),
        (
            "welcome.pocket.needs.reminders",
            "Will ask for your reminders",
        ),
        (
            "welcome.pocket.needs.clipboard",
            "macOS will ask on each read",
        ),
        ("welcome.pocket.full", "The pocket holds {most} at most."),
        (
            "welcome.pocket.empty",
            "Empty pocket: right click › Edit the pocket to fill it.",
        ),
        // The Your Mac helper, as the welcome names it (said "tu" too).
        ("welcome.pocket.system", "Your Mac"),
        ("welcome.pocket.sample.agenda", "14:30 Dentist"),
        ("welcome.pocket.sample.agents", "Idle"),
        ("welcome.pocket.sample.battery", "82\u{a0}%"),
        ("welcome.pocket.sample.clipboard", "3 copied"),
        ("welcome.pocket.sample.disk", "120\u{a0}GB free"),
        ("welcome.pocket.sample.keep_awake", "Awake"),
        ("welcome.pocket.sample.network", "Online"),
        ("welcome.pocket.sample.note", "Call Léa"),
        ("welcome.pocket.sample.reminders", "3 to do"),
        ("welcome.pocket.sample.system", "Calm"),
        ("welcome.pocket.sample.timer", "25:00"),
        ("welcome.pocket.sample.urgent", "It changes"),
        ("welcome.and", "and"),
        ("welcome.calendars.title", "Your calendar"),
        (
            "welcome.calendars.why",
            "{name} shows your next event. Your calendar stays on this Mac.",
        ),
        ("welcome.reminders.title", "Your reminders"),
        (
            "welcome.reminders.why",
            "{name} shows what is due today. Your reminders stay on this Mac.",
        ),
        ("welcome.clipboard.title", "What you copy"),
        (
            "welcome.clipboard.why",
            "{name} keeps your last copied texts, never passwords.",
        ),
        ("welcome.allow", "Allow access"),
        ("welcome.turn_on", "Turn it on"),
        ("welcome.state.not_yet", "Not allowed yet."),
        (
            "welcome.state.asking",
            "macOS is asking: answer in its window.",
        ),
        (
            "welcome.state.granted.calendars",
            "Wibble can see your calendar.",
        ),
        (
            "welcome.state.granted.reminders",
            "Wibble can see your reminders.",
        ),
        (
            "welcome.state.denied",
            "Not allowed. To change it: System Settings › {place}.",
        ),
        (
            "welcome.state.unavailable",
            "This copy of Wibble cannot ask macOS: the Wibble app can.",
        ),
        (
            "welcome.state.clipboard_off",
            "Off: Wibble does not read what you copy.",
        ),
        (
            "welcome.state.clipboard_on",
            "Wibble reads what you copy, macOS asking you each time.",
        ),
        (
            "welcome.state.clipboard_allowed",
            "Wibble can read what you copy.",
        ),
        ("welcome.login.title", "Open Wibble at login?"),
        ("welcome.login.yes", "Open at login"),
        (
            "welcome.login.yes_note",
            "{name} is there each time your Mac starts",
        ),
        ("welcome.login.no", "Not now"),
        (
            "welcome.login.detail_already",
            "Wibble already opens at login.",
        ),
        (
            "welcome.login.detail_remove",
            "Wibble will no longer open at login.",
        ),
        ("welcome.tips.title", "Here is how I work"),
        ("welcome.tips.body", "Your turn!"),
        ("welcome.tips.click", "Click me"),
        ("welcome.tips.click_does", "My pocket opens."),
        ("welcome.tips.right", "Right click"),
        (
            "welcome.tips.right_does",
            "My menu: toys, Stay calm, Settings.",
        ),
        ("welcome.tips.drag", "Drag me"),
        ("welcome.tips.drag_does", "Put me wherever you like."),
        ("welcome.tips.shortcut_does", "My pocket, from any app."),
        ("welcome.tips.no_shortcut", "A keyboard shortcut"),
        (
            "welcome.tips.no_shortcut_does",
            "Opens my pocket from any app: Settings › Pocket › Shortcut.",
        ),
        ("welcome.tips.talk", "Talk with me"),
        (
            "welcome.tips.talk_does",
            "Give me a brain in Settings › AI.",
        ),
        ("welcome.kind.title", "Which wibble is yours?"),
        ("welcome.brain.title", "Give {name} a brain?"),
        (
            "welcome.brain.body",
            "It answers you, acts after your yes and keeps watch for you. Optional.",
        ),
        ("welcome.brain.none", "Not now"),
        ("welcome.brain.none_note", "Later, in Settings › AI"),
        ("welcome.brain.keep", "As it is now"),
        ("welcome.brain.local", "A local model"),
        (
            "welcome.brain.local_note",
            "Ollama, free, stays on this Mac",
        ),
        ("welcome.brain.key", "An API key"),
        ("welcome.brain.key_note", "Anthropic, OpenAI or another"),
        ("welcome.brain.claude", "Claude Code"),
        ("welcome.brain.claude_note", "With your Claude plan"),
        ("welcome.brain.ollama_here", "Ollama found"),
        ("welcome.brain.ollama_absent", "Ollama to install"),
        ("welcome.brain.claude_here", "Found on this Mac"),
        ("welcome.brain.claude_absent", "Not found on this Mac"),
        (
            "welcome.brain.local_detail",
            "If the model is missing, Settings › AI › Brain downloads it (about 2\u{a0}GB).",
        ),
        (
            "welcome.brain.local_absent_detail",
            "Install Ollama, free: Settings › AI › Brain shows how.",
        ),
        (
            "welcome.brain.key_detail",
            "Paste your key in Settings › AI › Brain after the welcome.",
        ),
        (
            "welcome.brain.claude_detail",
            "Counts toward your Claude usage. Wibble is not affiliated with Anthropic.",
        ),
        (
            "welcome.brain.claude_absent_detail",
            "Install Claude Code: Settings › AI › Brain finds it then.",
        ),
        ("welcome.tips.edit", "Edit my pocket"),
        (
            "welcome.tips.edit_does",
            "Right click › Edit the pocket, or the pencil.",
        ),
        (
            "welcome.tips.talk_on_does",
            "In my pocket, or right click › Talk with {name}.",
        ),
    ],
    fr: &[
        ("welcome.progress", "Étape {at} sur {of}"),
        ("welcome.back", "Retour"),
        ("welcome.skip", "Passer"),
        ("welcome.next", "Continuer"),
        ("welcome.begin", "C’est parti"),
        ("welcome.finish", "Allons-y"),
        ("welcome.skip_all", "Passer l’accueil"),
        ("welcome.keys", "Touches"),
        ("welcome.keys_hint", "Touches (?)"),
        ("welcome.more", "La suite plus bas"),
        ("welcome.key.return", "Retour"),
        ("welcome.key.tab", "Tab"),
        ("welcome.key.escape", "Échap"),
        ("welcome.key.help", "?"),
        ("welcome.keys.return", "Continuer"),
        ("welcome.keys.tab", "Passer d’un choix à l’autre"),
        (
            "welcome.keys.escape",
            "Fermer\u{a0}: l’accueil revient au prochain lancement",
        ),
        ("welcome.keys.help", "Afficher ou masquer ces touches"),
        ("welcome.hello.title", "Oh, bonjour\u{a0}!"),
        (
            "welcome.hello.body",
            "Quelque chose vient d’éclore sur votre bureau. C’est à vous. Faisons connaissance.",
        ),
        ("welcome.again.title", "Re-bonjour\u{a0}!"),
        (
            "welcome.again.body",
            "Rien ne change, sauf ce que vous changez ici.",
        ),
        ("welcome.name.title", "Comment allez-vous l’appeler\u{a0}?"),
        ("welcome.name.label", "Nom"),
        ("welcome.address.title", "Tu ou vous\u{a0}?"),
        (
            "welcome.address.line",
            "Bonjour\u{a0}! Je vous montre ma poche\u{a0}?",
        ),
        ("welcome.name.ideas", "Wibble|Mochi|Plume|Bloup|Gribouille"),
        ("welcome.colour.title", "Choisissez la couleur de {name}"),
        ("welcome.pocket.title", "La poche de {name}"),
        ("welcome.pocket.chips", "Partir de"),
        ("welcome.pocket.chip.creature", "Juste {name}"),
        ("welcome.pocket.chip.essentials", "L’essentiel"),
        ("welcome.pocket.chip.everything", "Tout"),
        ("welcome.pocket.cards", "Cartes dans la poche"),
        ("welcome.pocket.urgent", "Ce qui compte maintenant"),
        ("welcome.pocket.urgent_note", "Change selon le moment"),
        (
            "welcome.pocket.needs.calendars",
            "Demandera l’accès au calendrier",
        ),
        (
            "welcome.pocket.needs.reminders",
            "Demandera l’accès aux rappels",
        ),
        (
            "welcome.pocket.needs.clipboard",
            "macOS demandera à chaque lecture",
        ),
        ("welcome.pocket.full", "La poche en tient {most} au plus."),
        (
            "welcome.pocket.empty",
            "Poche vide\u{a0}: clic droit › Modifier la poche pour la remplir.",
        ),
        ("welcome.pocket.system", "Votre Mac"),
        ("welcome.pocket.sample.agenda", "14:30 Dentiste"),
        ("welcome.pocket.sample.agents", "Au repos"),
        ("welcome.pocket.sample.battery", "82\u{a0}%"),
        ("welcome.pocket.sample.clipboard", "3 copies"),
        ("welcome.pocket.sample.disk", "120\u{a0}Go libres"),
        ("welcome.pocket.sample.keep_awake", "Éveillé"),
        ("welcome.pocket.sample.network", "En ligne"),
        ("welcome.pocket.sample.note", "Rappeler Léa"),
        ("welcome.pocket.sample.reminders", "3 à faire"),
        ("welcome.pocket.sample.system", "Tranquille"),
        ("welcome.pocket.sample.timer", "25:00"),
        ("welcome.pocket.sample.urgent", "Ça change"),
        ("welcome.and", "et"),
        ("welcome.calendars.title", "Votre calendrier"),
        (
            "welcome.calendars.why",
            "{name} montre votre prochain événement. Votre calendrier reste sur ce Mac.",
        ),
        ("welcome.reminders.title", "Vos rappels"),
        (
            "welcome.reminders.why",
            "{name} montre ce qui est à faire aujourd’hui. Vos rappels restent sur ce Mac.",
        ),
        ("welcome.clipboard.title", "Ce que vous copiez"),
        (
            "welcome.clipboard.why",
            "{name} garde vos derniers textes copiés, jamais les mots de passe.",
        ),
        ("welcome.allow", "Autoriser l’accès"),
        ("welcome.turn_on", "L’activer"),
        ("welcome.state.not_yet", "Pas encore autorisé."),
        (
            "welcome.state.asking",
            "macOS vous pose la question\u{a0}: répondez dans sa fenêtre.",
        ),
        (
            "welcome.state.granted.calendars",
            "Wibble voit votre calendrier.",
        ),
        (
            "welcome.state.granted.reminders",
            "Wibble voit vos rappels.",
        ),
        (
            "welcome.state.denied",
            "Non autorisé. Pour changer\u{a0}: Réglages Système › {place}.",
        ),
        (
            "welcome.state.unavailable",
            "Cette copie de Wibble ne peut pas demander à macOS\u{a0}: l’app Wibble le peut.",
        ),
        (
            "welcome.state.clipboard_off",
            "Éteint\u{a0}: Wibble ne lit pas ce que vous copiez.",
        ),
        (
            "welcome.state.clipboard_on",
            "Wibble lit ce que vous copiez, macOS vous demande à chaque fois.",
        ),
        (
            "welcome.state.clipboard_allowed",
            "Wibble peut lire ce que vous copiez.",
        ),
        ("welcome.login.title", "Ouvrir Wibble à la connexion\u{a0}?"),
        ("welcome.login.yes", "Ouvrir à la connexion"),
        (
            "welcome.login.yes_note",
            "{name} est là à chaque démarrage de votre Mac",
        ),
        ("welcome.login.no", "Pas maintenant"),
        (
            "welcome.login.detail_already",
            "Wibble s’ouvre déjà à la connexion.",
        ),
        (
            "welcome.login.detail_remove",
            "Wibble ne s’ouvrira plus à la connexion.",
        ),
        ("welcome.tips.title", "Voici comment je fonctionne"),
        ("welcome.tips.body", "À vous de jouer\u{a0}!"),
        ("welcome.tips.click", "Cliquez sur moi"),
        ("welcome.tips.click_does", "Ma poche s’ouvre."),
        ("welcome.tips.right", "Clic droit"),
        (
            "welcome.tips.right_does",
            "Mon menu\u{a0}: des jouets, Rester calme, les réglages.",
        ),
        ("welcome.tips.drag", "Faites-moi glisser"),
        ("welcome.tips.drag_does", "Posez-moi où vous voulez."),
        (
            "welcome.tips.shortcut_does",
            "Ma poche, depuis n’importe quelle app.",
        ),
        ("welcome.tips.no_shortcut", "Un raccourci clavier"),
        (
            "welcome.tips.no_shortcut_does",
            "Ouvre ma poche depuis n’importe quelle app\u{a0}: Réglages › Poche › Raccourci.",
        ),
        ("welcome.tips.talk", "Discutez avec moi"),
        (
            "welcome.tips.talk_does",
            "Donnez-moi un cerveau dans Réglages › IA.",
        ),
        ("welcome.kind.title", "Quel wibble sera le vôtre\u{a0}?"),
        ("welcome.brain.title", "Donner un cerveau à {name}\u{a0}?"),
        (
            "welcome.brain.body",
            "Il vous répond, agit après votre oui et guette pour vous. Facultatif.",
        ),
        ("welcome.brain.none", "Pas maintenant"),
        ("welcome.brain.none_note", "Plus tard, dans Réglages › IA"),
        ("welcome.brain.keep", "Comme maintenant"),
        ("welcome.brain.local", "Un modèle local"),
        (
            "welcome.brain.local_note",
            "Ollama, gratuit, reste sur ce Mac",
        ),
        ("welcome.brain.key", "Une clé d’API"),
        ("welcome.brain.key_note", "Anthropic, OpenAI ou un autre"),
        ("welcome.brain.claude", "Claude Code"),
        ("welcome.brain.claude_note", "Avec votre abonnement Claude"),
        ("welcome.brain.ollama_here", "Ollama trouvé"),
        ("welcome.brain.ollama_absent", "Ollama à installer"),
        ("welcome.brain.claude_here", "Trouvé sur ce Mac"),
        ("welcome.brain.claude_absent", "Introuvable sur ce Mac"),
        (
            "welcome.brain.local_detail",
            "S’il manque le modèle, Réglages › IA › Cerveau le télécharge (environ 2\u{a0}Go).",
        ),
        (
            "welcome.brain.local_absent_detail",
            "Installez Ollama, gratuit\u{a0}: Réglages › IA › Cerveau vous montre comment.",
        ),
        (
            "welcome.brain.key_detail",
            "Collez votre clé dans Réglages › IA › Cerveau après l’accueil.",
        ),
        (
            "welcome.brain.claude_detail",
            "Compte dans votre usage de Claude. Wibble n’est pas affilié à Anthropic.",
        ),
        (
            "welcome.brain.claude_absent_detail",
            "Installez Claude Code\u{a0}: Réglages › IA › Cerveau le trouvera ensuite.",
        ),
        ("welcome.tips.edit", "Modifiez ma poche"),
        (
            "welcome.tips.edit_does",
            "Clic droit › Modifier la poche, ou le crayon.",
        ),
        (
            "welcome.tips.talk_on_does",
            "Dans ma poche, ou clic droit › Discuter avec {name}.",
        ),
    ],
};

#[cfg(test)]
mod tests {
    use super::STRINGS;
    use crate::i18n::check;

    #[test]
    fn the_texts_are_whole_in_both_languages() {
        assert_eq!(check(&[("welcome", &STRINGS)]), Vec::<String>::new());
        for (_, text) in STRINGS.en.iter().chain(STRINGS.fr) {
            assert!(!text.contains('\u{2014}'), "no long dash: {text}");
        }
    }
}
