//! The French texts said to someone it says "tu" to, whatever the kind:
//! the base tables say them with "vous". What the wibble and the welcome
//! say (its troubles and errors, the chat, its glances, the whole
//! welcome), never a page of Settings: those stay in "vous", the app's
//! voice. Keys alphabetical.

pub static TU: &[(&str, &str)] = &[
    (
        "brain.changed",
        "{module} a changé entre-temps, alors je n’ai rien fait. Tu me redemandes\u{a0}?",
    ),
    (
        "brain.err_cli_unsafe",
        "Ce {tool} est trop ancien pour tourner à l’écart de tes propres réglages. Mets-le à jour, \
         puis appuie sur Chercher à nouveau dans les réglages.",
    ),
    (
        "brain.err_codex_gone",
        "Codex n’est plus proposé. Choisis un autre cerveau dans IA › Cerveau, et c’est \
         reparti\u{a0}!",
    ),
    (
        "brain.err_config_missing",
        "Le dossier de configuration de Claude Code indiqué dans les réglages n’existe pas. \
         Corrige-le, ou vide le champ pour son dossier par défaut.",
    ),
    (
        "brain.err_looking",
        "Je cherche encore mon cerveau sur ce Mac. Un instant, puis redemande-moi\u{a0}!",
    ),
    (
        "brain.err_no_cli",
        "{tool} n’est pas encore installé sur ce Mac. Installe-le, ou choisis un autre cerveau \
         dans IA › Cerveau.",
    ),
    (
        "brain.err_no_engine",
        "Je n’ai encore personne avec qui réfléchir. Choisis qui répond dans IA › Cerveau, puis \
         redemande-moi\u{a0}!",
    ),
    (
        "brain.err_no_key",
        "Il me faut d’abord une clé d’API\u{a0}: colles-en une dans IA › Cerveau.",
    ),
    (
        "brain.err_no_url",
        "Mon cerveau n’a pas encore d’adresse\u{a0}: écris-en une dans IA › Cerveau.",
    ),
    ("brain.hint", "Demande quelque chose à {name}"),
    (
        "brain.trouble_busy",
        "Le modèle est très occupé en ce moment. Tu me redemandes dans une minute\u{a0}?",
    ),
    (
        "brain.trouble_gone",
        "{server} n’est plus là où je l’avais trouvé. Je cherche à nouveau\u{a0}: redemande-moi \
         dans un instant\u{a0}!",
    ),
    (
        "brain.trouble_key",
        "La clé d’API a été refusée. Colles-en une nouvelle dans IA › Cerveau, et c’est reparti.",
    ),
    (
        "brain.trouble_model",
        "Le serveur ne connaît pas le modèle «\u{a0}{model}\u{a0}». Vérifie son nom dans IA › \
         Cerveau.",
    ),
    (
        "brain.trouble_not_running",
        "{server} ne répond pas sur ce Mac. Ouvre-le (ou lance son serveur), puis \
         redemande-moi\u{a0}!",
    ),
    (
        "brain.trouble_offline",
        "Je n’arrive pas à joindre {server}\u{a0}: ce Mac semble hors ligne. Redemande-moi dès \
         qu’il est de retour\u{a0}!",
    ),
    (
        "brain.trouble_ollama_absent",
        "Je ne trouve pas Ollama, l’app gratuite qui fait tourner mon modèle local, sur ce Mac. IA › Cerveau te montre comment l’installer, pas à pas.",
    ),
    (
        "brain.trouble_ollama_closed",
        "Ollama ne répond pas, alors mon modèle local non plus\u{a0}: il est sans doute fermé. Ouvre-le (IA › Cerveau montre comment), puis redemande-moi\u{a0}!",
    ),
    (
        "brain.trouble_other",
        "Quelque chose m’a gêné ({why}). Tu me redemandes\u{a0}?",
    ),
    (
        "brain.trouble_quota",
        "La limite de l’API est atteinte pour l’instant. Elle revient avec le temps, ou tu peux la \
         relever sur le site du fournisseur.",
    ),
    (
        "brain.trouble_sign_in",
        "Claude Code veut que tu te connectes d’abord\u{a0}: ouvre Terminal, tape claude et \
         connecte-toi, puis redemande-moi.",
    ),
    (
        "brain.trouble_silent",
        "{server} ne m’a rien répondu cette fois. Tu me redemandes\u{a0}?",
    ),
    (
        "brain.watch_already",
        "C’est posé. C’est déjà le cas\u{a0}: je te préviendrai la prochaine fois.",
    ),
    (
        "brain.watch_full",
        "Je guette déjà {n} choses\u{a0}: retires-en une dans la carte Guets d’abord.",
    ),
    (
        "brain.watches_off",
        "Les guets sont éteints\u{a0}: allume-les d’abord dans Services.",
    ),
    ("core.alert.hint", "Appuie pour dire que c’est vu."),
    ("core.pocket.edit.choice", "Laisse {name} choisir"),
    (
        "core.pocket.edit.choice_note",
        "Une carte que {name} choisit, et change selon le moment",
    ),
    (
        "core.pocket.edit.empty_about",
        "Ajoute une carte, ou pars d’un modèle.",
    ),
    (
        "core.pocket.edit.lifted",
        "{card} en main\u{a0}: lâche à l’endroit voulu",
    ),
    (
        "core.pocket.edit.resize_card",
        "Taille de {card}\u{a0}: {size}. Tire pour la changer",
    ),
    ("core.pocket.edit.urgency.2", "Ce qui t’attend bientôt"),
    (
        "core.pocket.edit.urgency.3",
        "Seulement ce qui t’attend tout de suite",
    ),
    (
        "core.pocket.missing.no_file",
        "Aucun fichier\u{a0}: dépose-en un sur {name}",
    ),
    ("core.talk.no_past", "Pas encore de conversation passée."),
    ("core.talk.you", "Toi"),
    (
        "keep_awake.glance_until",
        "Le Mac reste éveillé jusqu’à ce que tu l’arrêtes",
    ),
    (
        "system.say_nobody",
        "Aucune de tes apps ne s’agite en ce moment.",
    ),
    (
        "welcome.again.body",
        "Rien ne change, sauf ce que tu changes ici.",
    ),
    (
        "welcome.brain.body",
        "Il te répond, agit après ton oui et guette pour toi. Facultatif.",
    ),
    (
        "welcome.brain.claude_absent_detail",
        "Installe Claude Code\u{a0}: Réglages › IA › Cerveau le trouvera ensuite.",
    ),
    (
        "welcome.brain.claude_detail",
        "Compte dans ton usage de Claude. Wibble n’est pas affilié à Anthropic.",
    ),
    ("welcome.brain.claude_note", "Avec ton abonnement Claude"),
    (
        "welcome.brain.key_detail",
        "Colle ta clé dans Réglages › IA › Cerveau après l’accueil.",
    ),
    ("welcome.brain.key_note", "Anthropic, OpenAI ou un autre"),
    (
        "welcome.brain.local_absent_detail",
        "Installe Ollama, gratuit\u{a0}: Réglages › IA › Cerveau te montre comment.",
    ),
    (
        "welcome.brain.local_detail",
        "S’il manque le modèle, Réglages › IA › Cerveau le télécharge (environ 2\u{a0}Go).",
    ),
    ("welcome.brain.none_note", "Plus tard, dans Réglages › IA"),
    ("welcome.calendars.title", "Ton calendrier"),
    (
        "welcome.calendars.why",
        "{name} montre ton prochain événement. Ton calendrier reste sur ce Mac.",
    ),
    ("welcome.clipboard.title", "Ce que tu copies"),
    (
        "welcome.clipboard.why",
        "{name} garde tes derniers textes copiés, jamais les mots de passe.",
    ),
    ("welcome.colour.title", "Choisis la couleur de {name}"),
    ("welcome.kind.title", "Quel wibble sera le tien\u{a0}?"),
    (
        "welcome.login.detail_remove",
        "Wibble ne s’ouvrira plus à la connexion.",
    ),
    (
        "welcome.login.yes_note",
        "{name} est là à chaque démarrage de ton Mac",
    ),
    ("welcome.name.title", "Comment vas-tu l’appeler\u{a0}?"),
    ("welcome.pocket.system", "Ton Mac"),
    ("welcome.reminders.title", "Tes rappels"),
    (
        "welcome.reminders.why",
        "{name} montre ce qui est à faire aujourd’hui. Tes rappels restent sur ce Mac.",
    ),
    (
        "welcome.state.asking",
        "macOS te pose la question\u{a0}: réponds dans sa fenêtre.",
    ),
    (
        "welcome.state.denied",
        "Non autorisé. Pour changer\u{a0}: Réglages Système › {place}.",
    ),
    ("welcome.state.not_yet", "Pas encore autorisé."),
    (
        "welcome.state.clipboard_off",
        "Éteint\u{a0}: Wibble ne lit pas ce que tu copies.",
    ),
    (
        "welcome.state.clipboard_on",
        "Wibble lit ce que tu copies, macOS te demande à chaque fois.",
    ),
    (
        "welcome.state.clipboard_allowed",
        "Wibble peut lire ce que tu copies.",
    ),
    (
        "welcome.state.granted.calendars",
        "Wibble voit ton calendrier.",
    ),
    (
        "welcome.state.granted.reminders",
        "Wibble voit tes rappels.",
    ),
    ("welcome.tips.click", "Clique sur moi"),
    ("welcome.tips.drag", "Fais-moi glisser"),
    ("welcome.tips.edit", "Modifie ma poche"),
    ("welcome.tips.talk", "Discute avec moi"),
    (
        "welcome.tips.talk_on_does",
        "Dans ma poche, ou clic droit › Discuter avec {name}.",
    ),
];
