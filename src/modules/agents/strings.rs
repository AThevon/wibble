//! The coding agents module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("agents.by_hand", "The line to change by hand"),
        ("agents.changes", "What {name} changes"),
        ("agents.title", "Coding agents"),
        ("agents.on", "Watch my coding agents"),
        (
            "agents.on_about",
            "Wibble reads their files on this Mac and sends nothing.",
        ),
        ("agents.ask", "Ask Claude Code its quotas"),
        (
            "agents.ask_about",
            "The Claude Code on this Mac says them every few minutes, using no token. It checks \
             with Anthropic; {name} never sees its sign-in.",
        ),
        (
            "agents.ask_no_plan",
            "Claude Code gives no plan quotas for this account: signed out, or an API key.",
        ),
        (
            "agents.ask_older",
            "This Claude Code cannot be asked its quotas: update it, or connect its status line.",
        ),
        (
            "agents.ask_missing",
            "The claude command was not found on this Mac.",
        ),
        (
            "agents.ask_silent",
            "Claude Code did not say its quotas this time. {name} will ask again.",
        ),
        (
            "agents.sent",
            "{name} sends nothing. Asked its quotas, the Claude Code of this Mac checks them \
             with Anthropic, with your account.",
        ),
        ("agents.account_asking", "Quotas: asking Claude Code"),
        ("agents.card_asking", "Asking Claude Code its quotas"),
        (
            "agents.honest_asked",
            "With the line, the card also follows along during a session.",
        ),
        ("agents.claude", "Claude Code"),
        ("agents.claude_of", "Claude Code · {label}"),
        ("agents.claude_default", "Default"),
        ("agents.account_about", "{folder} · {quotas}"),
        ("agents.account_quotas", "Quotas received {age}"),
        ("agents.account_no_quotas", "Quotas: not connected yet"),
        ("agents.label_hint", "Name"),
        ("agents.add_folder_title", "Another account"),
        (
            "agents.add_folder_about",
            "A Claude Code folder Wibble does not find by itself.",
        ),
        ("agents.add_folder", "Add a folder…"),
        ("agents.drop_folder_title", "Added by hand"),
        ("agents.drop_folder", "Remove"),
        (
            "agents.folder_not_claude",
            "{folder} holds no Claude Code files (no projects folder, no settings.json).",
        ),
        ("agents.codex", "Codex"),
        ("agents.looking", "Having a look at their files…"),
        ("agents.window", "{pct}, resets {when}"),
        ("agents.window_plain", "{pct} used"),
        ("agents.more_resets", "Resets {when}"),
        ("agents.pace_legend", "even pace"),
        ("agents.pace_resets", "resets {when}"),
        ("agents.pace_note", "{resets} · {pace}"),
        ("agents.pace_well_under", "well under the pace"),
        ("agents.pace_under", "under the pace"),
        ("agents.pace_on", "on pace"),
        ("agents.pace_ahead", "ahead of the pace"),
        ("agents.pace_today", "Today: {value}"),
        ("agents.pace_aged", "Last reading {age}"),
        ("agents.span_five_hours", "5 hours"),
        ("agents.window_fresh", "Fresh again"),
        ("agents.since", "Since {time}"),
        ("agents.tokens", "{tokens} tokens"),
        ("agents.today", "Today"),
        ("agents.today_value", "{tokens} tokens, {count}"),
        ("agents.today_none", "Nothing yet"),
        (
            "agents.panel_install",
            "Its quotas show once its status line is set up in Settings.",
        ),
        ("agents.not_here", "{tool}: not on this Mac."),
        (
            "agents.say_claude_quotas",
            "One line in its status line lets Wibble follow them during a session.",
        ),
        ("agents.quotas_title", "Claude Code's quotas"),
        ("agents.without_title", "Without Wibble's line"),
        (
            "agents.say_codex_quotas",
            "Quotas: Codex writes them down itself, they show after its next reply.",
        ),
        (
            "agents.hook_change",
            "To read the quotas, Wibble changes one line of {file}:",
        ),
        (
            "agents.hook_add",
            "To read the quotas, Wibble adds one line to {file}:",
        ),
        ("agents.hook_was", "In place of:"),
        (
            "agents.hook_how",
            "Your status line looks the same: the line hands Claude Code's input to your command, \
             through Wibble's small script in ~/.local/share/wibble when it is there. It names no \
             path of this Mac, so it works on any machine. A copy of the file is kept ({backup}).",
        ),
        (
            "agents.hook_how_empty",
            "Claude Code then shows an empty status line: Wibble's script only notes the quotas. \
             A copy of the file is kept ({backup}).",
        ),
        ("agents.install", "Install"),
        (
            "agents.hook_on",
            "Connected: the status line in {file} hands Claude Code's quotas to Wibble.",
        ),
        (
            "agents.hook_on_elsewhere",
            "Wibble's line is in {file}, but this Mac does not note the quotas yet: its small \
             script is not in ~/.local/share/wibble.",
        ),
        ("agents.start", "Note them on this Mac"),
        (
            "agents.tap_foreign",
            "Wibble's line is in {file}, but ~/.local/share/wibble/statusline-tap is not Wibble's: \
             Wibble leaves it, so this Mac does not note the quotas.",
        ),
        (
            "agents.remove_how",
            "Remove puts your command back as it was.",
        ),
        ("agents.remove", "Remove"),
        (
            "agents.shared_link",
            "{file} is a link to {target}, a file shared with other machines: Wibble does not \
             change it itself.",
        ),
        (
            "agents.shared_git",
            "{file} is in a git repository ({repo}), shared with other machines: Wibble does not \
             change it itself.",
        ),
        (
            "agents.paste_change",
            "Put this line there, in place of the one below. On a machine without Wibble it runs \
             your command as it is, and nothing more:",
        ),
        (
            "agents.paste_add",
            "Add this line to it. On a machine without Wibble it does nothing:",
        ),
        (
            "agents.paste_how",
            "Copying it also puts Wibble's small script in ~/.local/share/wibble, so this Mac \
             notes the quotas as soon as the line is in.",
        ),
        ("agents.copy_line", "Copy the line"),
        ("agents.copied", "Copied."),
        (
            "agents.shared_remove",
            "To take Wibble's line out of it, put your own back:",
        ),
        (
            "agents.shared_remove_none",
            "To take Wibble's line out of it, take its statusLine out.",
        ),
        ("agents.copy_back", "Copy your command"),
        (
            "agents.stop_how",
            "Stop deletes Wibble's small script on this Mac: the line then runs your command alone.",
        ),
        ("agents.stop", "Stop on this Mac"),
        (
            "agents.honest",
            "Claude Code only gives its quotas during one of its sessions: the card says how old the reading is. Wibble never reads its token.",
        ),
        (
            "agents.old",
            "{file} has the line an earlier Wibble wrote, a path of this Mac ({script}): on any \
             other machine it breaks the status line. Wibble now uses a line that works anywhere.",
        ),
        (
            "agents.old_unknown",
            "What it replaced was not written down: put your own command back in {file} by hand, \
             Wibble then offers its line.",
        ),
        (
            "agents.old_portable",
            "The portable line, your command inside:",
        ),
        ("agents.portable", "Use the portable line"),
        ("agents.old_back", "Or the command it replaced, as it was:"),
        ("agents.old_back_none", "Or no status line, as before it."),
        ("agents.original", "Put back what was there"),
        (
            "agents.hook_moved",
            "This Wibble runs with WIBBLE_SUPPORT_DIR, a folder of its own: install from Wibble \
             started as usual, or the status line would point to that folder.",
        ),
        (
            "agents.moved_install",
            "Wibble runs with WIBBLE_SUPPORT_DIR, so it does not install the status line.",
        ),
        (
            "agents.hook_blocked",
            "Wibble leaves {file} as it is ({why}).",
        ),
        ("agents.step_in", "Step in at critical moments"),
        (
            "agents.step_in_about",
            "When a quota is nearly used up, and when it resets.",
        ),
        ("agents.critical", "Critical from"),
        (
            "agents.critical_about",
            "From there the card asks for a place in the pocket, and {name} steps in once.",
        ),
        (
            "agents.not_affiliated",
            "Wibble is not affiliated with Anthropic or OpenAI, nor endorsed by them.",
        ),
        ("agents.word_plenty", "Plenty left"),
        ("agents.word_close", "Getting close"),
        ("agents.word_almost", "Almost out"),
        ("agents.word_out", "All used for now"),
        ("agents.card_window", "{pct} of {span}, resets {when}"),
        (
            "agents.glance",
            "Your coding agents have used {pct} of their quota",
        ),
        ("agents.glance_of", "{tool} has used {pct} of its quota"),
        ("agents.card_window_plain", "{pct} of {span}"),
        ("agents.card_fresh", "Back to 0% of {span}"),
        ("agents.card_tokens", "{tokens} tokens today"),
        ("agents.card_install", "Quotas: one click in Settings"),
        ("agents.card_quotas_soon", "Quotas come with its next reply"),
        ("agents.card_aged", "{detail} (read {age})"),
        ("agents.reading", "Last reading"),
        ("agents.age_now", "just now"),
        ("agents.age_minutes", "{n} min ago"),
        ("agents.age_hours", "{n} h ago"),
        ("agents.age_days", "{n} days ago"),
        ("agents.five_hours", "5-hour window"),
        ("agents.week", "Week"),
        ("agents.hours_window", "{n}-hour window"),
        ("agents.days_window", "{n}-day window"),
        ("agents.of_five_hours", "this 5-hour window"),
        ("agents.of_week", "the week"),
        ("agents.of_hours", "this {n}-hour window"),
        ("agents.of_days", "this {n}-day window"),
        ("agents.ring_five_hours", "5\u{a0}h"),
        ("agents.ring_week", "wk"),
        ("agents.ring_hours", "{n}\u{a0}h"),
        ("agents.ring_days", "{n}\u{a0}d"),
        ("agents.at", "at {time}"),
        ("agents.tomorrow_at", "tomorrow at {time}"),
        ("agents.in_days", "in {n} days"),
        ("agents.replies", "{n} replies"),
        ("agents.one_reply", "one reply"),
        ("agents.sessions", "{n} sessions"),
        ("agents.one_session", "one session"),
        ("agents.percent", "{n}%"),
        ("agents.thousands", "{n}k"),
        ("agents.millions", "{n}M"),
        ("agents.billions", "{n}B"),
        ("agents.am", "{h}\u{a0}am"),
        ("agents.am_minutes", "{h}:{m}\u{a0}am"),
        ("agents.pm", "{h}\u{a0}pm"),
        ("agents.pm_minutes", "{h}:{m}\u{a0}pm"),
        (
            "agents.install_failed",
            "The status line could not be installed ({why}).",
        ),
        (
            "agents.remove_failed",
            "The status line could not be removed ({why}).",
        ),
        (
            "agents.restore_failed",
            "The command could not be put back ({why}).",
        ),
        (
            "agents.no_files",
            "Wibble touches no file outside its folder in a safe boot.",
        ),
        (
            "agents.unreadable",
            "The coding agents settings could not be read, so the defaults apply ({why}).",
        ),
        ("agents.unsaved", "A change could not be saved ({why})."),
        (
            "agents.card_about.claude",
            "How much of Claude Code's limits you have used.",
        ),
        (
            "agents.card_about.codex",
            "How much of Codex's limits you have used.",
        ),
    ],
    fr: &[
        ("agents.by_hand", "La ligne à changer à la main"),
        ("agents.changes", "Ce que {name} change"),
        ("agents.title", "Agents de code"),
        ("agents.on", "Suivre mes agents de code"),
        (
            "agents.on_about",
            "Wibble lit leurs fichiers sur ce Mac et n’envoie rien.",
        ),
        ("agents.ask", "Demander ses quotas à Claude Code"),
        (
            "agents.ask_about",
            "Le Claude Code de ce Mac les donne toutes les quelques minutes, sans consommer de \
             tokens. Il vérifie auprès d’Anthropic\u{a0}; {name} ne voit jamais sa connexion.",
        ),
        (
            "agents.ask_no_plan",
            "Claude Code ne donne pas de quotas pour ce compte\u{a0}: déconnecté, ou clé d’API.",
        ),
        (
            "agents.ask_older",
            "Ce Claude Code ne sait pas donner ses quotas\u{a0}: mettez-le à jour, ou connectez sa \
             ligne d’état.",
        ),
        (
            "agents.ask_missing",
            "La commande claude est introuvable sur ce Mac.",
        ),
        (
            "agents.ask_silent",
            "Claude Code n’a pas donné ses quotas cette fois. {name} redemandera.",
        ),
        (
            "agents.sent",
            "{name} n’envoie rien. Quand ses quotas lui sont demandés, le Claude Code de ce Mac \
             les vérifie auprès d’Anthropic, avec votre compte.",
        ),
        (
            "agents.account_asking",
            "Quotas\u{a0}: en train de demander à Claude Code",
        ),
        ("agents.card_asking", "Quotas demandés à Claude Code"),
        (
            "agents.honest_asked",
            "Avec la ligne, la carte suit aussi en direct pendant une session.",
        ),
        ("agents.claude", "Claude Code"),
        ("agents.claude_of", "Claude Code · {label}"),
        ("agents.claude_default", "Par défaut"),
        ("agents.account_about", "{folder} · {quotas}"),
        ("agents.account_quotas", "Quotas reçus {age}"),
        (
            "agents.account_no_quotas",
            "Quotas\u{a0}: pas encore connectés",
        ),
        ("agents.label_hint", "Nom"),
        ("agents.add_folder_title", "Un autre compte"),
        (
            "agents.add_folder_about",
            "Un dossier de Claude Code que Wibble ne trouve pas seul.",
        ),
        ("agents.add_folder", "Ajouter un dossier…"),
        ("agents.drop_folder_title", "Ajouté à la main"),
        ("agents.drop_folder", "Retirer"),
        (
            "agents.folder_not_claude",
            "{folder} ne contient pas de fichiers de Claude Code (ni dossier projects, ni settings.json).",
        ),
        ("agents.codex", "Codex"),
        ("agents.looking", "Coup d’œil à leurs fichiers…"),
        ("agents.window", "{pct}, repart {when}"),
        ("agents.window_plain", "{pct} utilisés"),
        ("agents.more_resets", "Repart {when}"),
        ("agents.pace_legend", "rythme régulier"),
        ("agents.pace_resets", "repart {when}"),
        ("agents.pace_note", "{resets} · {pace}"),
        ("agents.pace_well_under", "bien sous le rythme"),
        ("agents.pace_under", "sous le rythme"),
        ("agents.pace_on", "dans le rythme"),
        ("agents.pace_ahead", "au-dessus du rythme"),
        ("agents.pace_today", "Aujourd’hui\u{a0}: {value}"),
        ("agents.pace_aged", "Dernière lecture {age}"),
        ("agents.span_five_hours", "5\u{a0}heures"),
        ("agents.window_fresh", "Tout neuf"),
        ("agents.since", "Depuis {time}"),
        ("agents.tokens", "{tokens} tokens"),
        ("agents.today", "Aujourd’hui"),
        ("agents.today_value", "{tokens} tokens, {count}"),
        ("agents.today_none", "Rien pour l’instant"),
        (
            "agents.panel_install",
            "Ses quotas s’affichent une fois sa ligne d’état installée dans les réglages.",
        ),
        ("agents.not_here", "{tool}\u{a0}: absent de ce Mac."),
        (
            "agents.say_claude_quotas",
            "Une ligne dans sa ligne d’état, et Wibble les suit pendant une session.",
        ),
        ("agents.quotas_title", "Quotas de Claude Code"),
        ("agents.without_title", "Sans la ligne de Wibble"),
        (
            "agents.say_codex_quotas",
            "Quotas\u{a0}: Codex les note lui-même, ils s’affichent après sa prochaine réponse.",
        ),
        (
            "agents.hook_change",
            "Pour lire les quotas, Wibble change une ligne de {file}\u{a0}:",
        ),
        (
            "agents.hook_add",
            "Pour lire les quotas, Wibble ajoute une ligne à {file}\u{a0}:",
        ),
        ("agents.hook_was", "À la place de\u{a0}:"),
        (
            "agents.hook_how",
            "Votre ligne d’état reste la même\u{a0}: la ligne passe l’entrée de Claude Code à \
             votre commande, par le petit script de Wibble dans ~/.local/share/wibble quand il est \
             là. Elle ne nomme aucun chemin de ce Mac et marche sur toute machine. Une copie du \
             fichier est gardée ({backup}).",
        ),
        (
            "agents.hook_how_empty",
            "Claude Code affiche alors une ligne d’état vide\u{a0}: le script de Wibble ne fait \
             que noter les quotas. Une copie du fichier est gardée ({backup}).",
        ),
        ("agents.install", "Installer"),
        (
            "agents.hook_on",
            "Connecté\u{a0}: la ligne d’état de {file} donne les quotas de Claude Code à Wibble.",
        ),
        (
            "agents.hook_on_elsewhere",
            "La ligne de Wibble est dans {file}, mais ce Mac ne note pas encore les quotas\u{a0}: \
             son petit script n’est pas dans ~/.local/share/wibble.",
        ),
        ("agents.start", "Les noter sur ce Mac"),
        (
            "agents.tap_foreign",
            "La ligne de Wibble est dans {file}, mais ~/.local/share/wibble/statusline-tap n’est \
             pas à Wibble\u{a0}: Wibble n’y touche pas, ce Mac ne note donc pas les quotas.",
        ),
        (
            "agents.remove_how",
            "Retirer remet votre commande comme avant.",
        ),
        ("agents.remove", "Retirer"),
        (
            "agents.shared_link",
            "{file} est un lien vers {target}, un fichier partagé avec d’autres machines\u{a0}: \
             Wibble ne le change pas lui-même.",
        ),
        (
            "agents.shared_git",
            "{file} est dans un dépôt git ({repo}), partagé avec d’autres machines\u{a0}: Wibble \
             ne le change pas lui-même.",
        ),
        (
            "agents.paste_change",
            "Mettez-y cette ligne, à la place de celle d’en dessous. Sur une machine sans Wibble, \
             elle lance votre commande telle quelle, rien de plus\u{a0}:",
        ),
        (
            "agents.paste_add",
            "Ajoutez-y cette ligne. Sur une machine sans Wibble, elle ne fait rien\u{a0}:",
        ),
        (
            "agents.paste_how",
            "La copier pose aussi le petit script de Wibble dans ~/.local/share/wibble\u{a0}: ce \
             Mac note les quotas dès que la ligne est en place.",
        ),
        ("agents.copy_line", "Copier la ligne"),
        ("agents.copied", "Copié."),
        (
            "agents.shared_remove",
            "Pour en retirer la ligne de Wibble, remettez la vôtre\u{a0}:",
        ),
        (
            "agents.shared_remove_none",
            "Pour en retirer la ligne de Wibble, retirez son statusLine.",
        ),
        ("agents.copy_back", "Copier votre commande"),
        (
            "agents.stop_how",
            "Arrêter supprime le petit script de Wibble sur ce Mac\u{a0}: la ligne lance alors \
             votre commande seule.",
        ),
        ("agents.stop", "Arrêter sur ce Mac"),
        (
            "agents.honest",
            "Claude Code ne donne ses quotas que pendant une de ses sessions\u{a0}: la carte dit de quand date la lecture. Wibble ne lit jamais son jeton.",
        ),
        (
            "agents.old",
            "{file} a la ligne qu’un Wibble plus ancien a écrite, un chemin de ce Mac ({script})\u{a0}: \
             sur toute autre machine, elle casse la ligne d’état. Wibble utilise maintenant une \
             ligne qui marche partout.",
        ),
        (
            "agents.old_unknown",
            "Ce qu’elle a remplacé n’a pas été noté\u{a0}: remettez votre commande à la main dans \
             {file}, Wibble proposera alors sa ligne.",
        ),
        (
            "agents.old_portable",
            "La ligne portable, votre commande dedans\u{a0}:",
        ),
        ("agents.portable", "Utiliser la ligne portable"),
        (
            "agents.old_back",
            "Ou la commande qu’elle a remplacée, telle quelle\u{a0}:",
        ),
        (
            "agents.old_back_none",
            "Ou pas de ligne d’état, comme avant elle.",
        ),
        ("agents.original", "Remettre ce qui était là"),
        (
            "agents.hook_moved",
            "Ce Wibble tourne avec WIBBLE_SUPPORT_DIR, un dossier à part\u{a0}: installez depuis \
             Wibble lancé comme d’habitude, sinon la ligne d’état pointerait vers ce dossier.",
        ),
        (
            "agents.moved_install",
            "Wibble tourne avec WIBBLE_SUPPORT_DIR, il n’installe donc pas la ligne d’état.",
        ),
        (
            "agents.hook_blocked",
            "Wibble laisse {file} tel quel ({why}).",
        ),
        ("agents.step_in", "Intervenir aux moments critiques"),
        (
            "agents.step_in_about",
            "Quand un quota est presque épuisé, et quand il repart.",
        ),
        ("agents.critical", "Critique à partir de"),
        (
            "agents.critical_about",
            "À partir de là, la carte demande une place dans la poche et {name} intervient une \
             fois.",
        ),
        (
            "agents.not_affiliated",
            "Wibble n’est ni affilié à Anthropic ou à OpenAI, ni approuvé par eux.",
        ),
        ("agents.word_plenty", "Large marge"),
        ("agents.word_close", "Ça se rapproche"),
        ("agents.word_almost", "Presque épuisé"),
        ("agents.word_out", "Épuisé pour l’instant"),
        ("agents.card_window", "{pct} de {span}, repart {when}"),
        (
            "agents.glance",
            "Vos agents de code ont utilisé {pct} de leur quota",
        ),
        ("agents.glance_of", "{tool} a utilisé {pct} de son quota"),
        ("agents.card_window_plain", "{pct} de {span}"),
        ("agents.card_fresh", "Revenu à 0\u{a0}% de {span}"),
        ("agents.card_tokens", "{tokens} tokens aujourd’hui"),
        (
            "agents.card_install",
            "Quotas\u{a0}: un clic dans les réglages",
        ),
        (
            "agents.card_quotas_soon",
            "Les quotas arrivent à sa prochaine réponse",
        ),
        ("agents.card_aged", "{detail} (lu {age})"),
        ("agents.reading", "Dernière lecture"),
        ("agents.age_now", "à l’instant"),
        ("agents.age_minutes", "il y a {n}\u{a0}min"),
        ("agents.age_hours", "il y a {n}\u{a0}h"),
        ("agents.age_days", "il y a {n}\u{a0}jours"),
        ("agents.five_hours", "Fenêtre de 5\u{a0}h"),
        ("agents.week", "Semaine"),
        ("agents.hours_window", "Fenêtre de {n}\u{a0}h"),
        ("agents.days_window", "Fenêtre de {n}\u{a0}jours"),
        ("agents.of_five_hours", "cette fenêtre de 5\u{a0}h"),
        ("agents.of_week", "la semaine"),
        ("agents.of_hours", "cette fenêtre de {n}\u{a0}h"),
        ("agents.of_days", "cette fenêtre de {n}\u{a0}jours"),
        ("agents.ring_five_hours", "5\u{a0}h"),
        ("agents.ring_week", "sem."),
        ("agents.ring_hours", "{n}\u{a0}h"),
        ("agents.ring_days", "{n}\u{a0}j"),
        ("agents.at", "à {time}"),
        ("agents.tomorrow_at", "demain à {time}"),
        ("agents.in_days", "dans {n}\u{a0}jours"),
        ("agents.replies", "{n}\u{a0}réponses"),
        ("agents.one_reply", "une réponse"),
        ("agents.sessions", "{n}\u{a0}sessions"),
        ("agents.one_session", "une session"),
        ("agents.percent", "{n}\u{a0}%"),
        ("agents.thousands", "{n}\u{a0}k"),
        ("agents.millions", "{n}\u{a0}M"),
        ("agents.billions", "{n}\u{a0}Md"),
        ("agents.am", "{h}\u{a0}h"),
        ("agents.am_minutes", "{h}\u{a0}h\u{a0}{m}"),
        ("agents.pm", "{h}\u{a0}h"),
        ("agents.pm_minutes", "{h}\u{a0}h\u{a0}{m}"),
        (
            "agents.install_failed",
            "La ligne d’état n’a pas pu être installée ({why}).",
        ),
        (
            "agents.remove_failed",
            "La ligne d’état n’a pas pu être retirée ({why}).",
        ),
        (
            "agents.restore_failed",
            "La commande n’a pas pu être remise ({why}).",
        ),
        (
            "agents.no_files",
            "En démarrage sans échec, Wibble ne touche à aucun fichier hors de son dossier.",
        ),
        (
            "agents.unreadable",
            "Les réglages des agents de code n’ont pas pu être lus\u{a0}: ceux par défaut s’appliquent ({why}).",
        ),
        (
            "agents.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
        (
            "agents.card_about.claude",
            "Ce que vous avez utilisé des limites de Claude Code.",
        ),
        (
            "agents.card_about.codex",
            "Ce que vous avez utilisé des limites de Codex.",
        ),
    ],
};
