//! The brain's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("brain.title", "Brain"),
        ("brain.forget_talks_title", "Erase"),
        ("brain.memories", "Its memories ({count})"),
        (
            "brain.memories_about",
            "The list, apart: keep, correct, forget.",
        ),
        ("brain.memories_title", "Its memories"),
        ("brain.privacy_title", "What is sent where"),
        (
            "brain.remarks_about_cli",
            "When {name} says something on its own, the brain can say it its way. Off at first \
             with Claude Code: each one counts toward your Claude usage.",
        ),
        (
            "brain.sent_off",
            "The brain is off: nothing goes to an AI. Wibble itself goes online only to look \
             for its updates, as General › Updates says.",
        ),
        (
            "brain.sent_never",
            "{name} never sends your files or your screen, and asks you before it remembers \
             something or does something for you.",
        ),
        (
            "brain.sent_search",
            "With Search the web on, the words of each search also go to Anthropic's web \
             search, at most three a question: general words, never your agenda, clipboard or \
             notes. {name} reads the results, never opens the pages.",
        ),
        ("brain.on", "Give {name} a brain"),
        (
            "brain.on_about",
            "Off by default. With it, {name} answers and offers to act, always after your yes.",
        ),
        ("brain.engine", "Who answers"),
        ("brain.engine_claude", "Claude Code"),
        ("brain.engine_api", "An API key"),
        ("brain.engine_local", "A local model"),
        ("brain.cli_found", "{tool} is ready on this Mac."),
        (
            "brain.engine_about_looking",
            "Looking at what is on this Mac…",
        ),
        (
            "brain.engine_about_none",
            "Nothing is ready on this Mac: choose who answers.",
        ),
        (
            "brain.engine_about_none_claude",
            "No local model and no key is ready on this Mac yet, so nothing is picked for you. \
             Claude Code is here if you want it: choose who answers.",
        ),
        (
            "brain.engine_about_picked",
            "Ollama is ready: nothing leaves the Mac.",
        ),
        ("brain.engine_about_picked_key", "Your key answers."),
        (
            "brain.engine_local_note",
            "A model that runs on this Mac: nothing leaves it.",
        ),
        (
            "brain.engine_api_note",
            "Anthropic, OpenAI or another service, with your own key.",
        ),
        (
            "brain.engine_claude_note",
            "Through Claude Code, on your Claude plan.",
        ),
        ("brain.find_looking", "looking…"),
        ("brain.find_ready", "ready"),
        ("brain.find_ollama_model", "model to download"),
        ("brain.find_ollama_closed", "Ollama to open"),
        ("brain.find_ollama_absent", "Ollama to install"),
        ("brain.find_key_saved", "key saved"),
        ("brain.find_key_needed", "key needed"),
        ("brain.find_on_mac", "found on this Mac"),
        ("brain.find_not_on_mac", "not found"),
        ("brain.ollama_looking", "Looking for Ollama on this Mac…"),
        ("brain.ollama_checking", "Looking again…"),
        (
            "brain.ollama_absent",
            "Ollama is the free app that runs the model here. Download it and open it once (or open it, if it is installed somewhere {name} does not look), then check again.",
        ),
        ("brain.ollama_absent_title", "Ollama not found on this Mac"),
        (
            "brain.ollama_closed",
            "It is on this Mac, but {name} cannot reach it: it is most likely closed. Open it, and {name} looks again by itself.",
        ),
        ("brain.ollama_closed_title", "Ollama is not open"),
        (
            "brain.ollama_opening",
            "{name} looks again by itself for a few seconds, until Ollama answers.",
        ),
        ("brain.ollama_opening_title", "Opening Ollama…"),
        (
            "brain.ollama_closed_command",
            "Only its command is on this Mac. Start it in Terminal with \u{201c}ollama serve\u{201d}, then check again.",
        ),
        ("brain.ollama_closed_command_title", "Ollama is not running"),
        (
            "brain.ollama_no_model",
            "Ollama is running. The model is a large file, often several gigabytes, kept by Ollama on this Mac. Nothing is downloaded until you ask.",
        ),
        (
            "brain.ollama_no_model_default",
            "Ollama is running. The model is a file of about 2 GB, kept by Ollama on this Mac. Nothing is downloaded until you ask.",
        ),
        (
            "brain.ollama_no_model_title",
            "The model {model} is not downloaded yet",
        ),
        (
            "brain.ollama_held",
            "Ollama already holds {models}: to use one, write its name in Model, below.",
        ),
        ("brain.ollama_pull_starting", "Starting…"),
        ("brain.ollama_pulling", "{percent}% ({done} of {total} GB)."),
        ("brain.ollama_pulling_title", "Downloading {model}"),
        (
            "brain.ollama_pull_checking",
            "All of it came. Ollama is checking the file, which can take a minute…",
        ),
        (
            "brain.ollama_pull_failed",
            "The connection dropped, or Ollama was closed. Ollama keeps what came: download again to carry on.",
        ),
        (
            "brain.ollama_pull_failed_title",
            "The download of {model} stopped",
        ),
        ("brain.ollama_pull_failed_why", "Ollama says: {why}"),
        (
            "brain.ollama_pull_full",
            "There is not enough room left on the disk of this Mac. Free some space, then download again: Ollama keeps what came.",
        ),
        (
            "brain.ollama_pull_slow",
            "It took more than six hours, so {name} stopped waiting. Ollama keeps what came: download again to carry on.",
        ),
        (
            "brain.ollama_pull_unknown",
            "Check its name in Model, below.",
        ),
        (
            "brain.ollama_pull_unknown_title",
            "Ollama knows no model named {model}",
        ),
        (
            "brain.ollama_ready",
            "Ollama is running with {model}: {name} can answer.",
        ),
        ("brain.ollama_get", "Download Ollama"),
        ("brain.ollama_open", "Open Ollama"),
        ("brain.ollama_pull", "Download the model"),
        ("brain.ollama_stop", "Cancel"),
        ("brain.ollama_check", "Check again"),
        (
            "brain.sent_unset",
            "Nobody answers yet: nothing goes anywhere until you choose who answers in AI › \
             Brain.",
        ),
        (
            "brain.cli_unsafe",
            "{tool} is on this Mac, but too old to run without your own add-ons and settings, \
             so {name} does not use it. Update {tool}, then look again.",
        ),
        (
            "brain.codex_gone",
            "Codex is no longer offered: it could read your files whatever Wibble asked. Pick \
             another brain; until then {name} does not think.",
        ),
        (
            "brain.cli_missing",
            "{tool} is not on this Mac. Install it and look again, or pick another brain.",
        ),
        ("brain.cli_looking", "Looking for {tool}…"),
        ("brain.look", "Look again"),
        ("brain.model_auto", "Auto"),
        ("brain.model_haiku", "Haiku"),
        ("brain.model_sonnet", "Sonnet"),
        ("brain.model_opus", "Opus"),
        ("brain.model_fable", "Fable"),
        ("brain.plan_pro", "Pro"),
        ("brain.plan_max", "Max"),
        ("brain.plan_team", "Team"),
        ("brain.plan_enterprise", "Enterprise"),
        ("brain.plan_ultra", "Ultra"),
        (
            "brain.model_about_auto",
            "Auto: {model}, from your {plan} plan.",
        ),
        (
            "brain.model_about_reading",
            "Auto: reading your Claude plan…",
        ),
        (
            "brain.model_about_unknown",
            "Auto: {model}, the lightest. Your Claude plan could not be read (or Claude Code \
             signs in with an API key).",
        ),
        (
            "brain.model_about_chosen",
            "Every answer uses {model}. Auto picks one from your Claude plan.",
        ),
        (
            "brain.model_about_heavy",
            "Every answer uses {model}, which uses your Claude quota much faster.",
        ),
        (
            "brain.model_warn",
            "{model} is probably more than a chat with a wibble needs, and it uses your Claude \
             quota much faster. Use it anyway?",
        ),
        ("brain.model_warn_yes", "Use it anyway"),
        ("brain.model_warn_no", "Cancel"),
        ("brain.account", "Claude Code account"),
        (
            "brain.account_about",
            "The accounts found on this Mac. Claude Code is asked about each; {name} never \
             reads their folder.",
        ),
        ("brain.account_asking", "reading…"),
        ("brain.account_default", "Default (~/.claude)"),
        ("brain.account_in", "signed in"),
        ("brain.account_other", "Another folder…"),
        ("brain.account_out", "not signed in"),
        ("brain.account_with", "{account} \u{b7} {is}"),
        ("brain.config", "Claude Code config folder"),
        ("brain.config_chosen", "Claude Code signs in from {path}."),
        (
            "brain.config_chosen_is",
            "Claude Code signs in from {path}: {is}.",
        ),
        (
            "brain.config_empty",
            "Write the folder this account keeps its sign-in in. Until then, the account stays \
             \u{201c}{account}\u{201d}.",
        ),
        ("brain.config_hint", "/path/to/its/folder"),
        (
            "brain.config_missing",
            "There is no folder at {path}: {name} does not think until it exists or another \
             account is chosen.",
        ),
        (
            "brain.cli_claude_how",
            "{name} uses Claude Code without your add-ons or files. It never sees your login.",
        ),
        (
            "brain.cli_not_anthropic",
            "Wibble is not affiliated with Anthropic, nor endorsed by it. Each question counts \
             toward your Claude usage, and Anthropic may change what Claude Code allows.",
        ),
        ("brain.api_preset", "Whose API"),
        ("brain.preset_anthropic", "Anthropic"),
        ("brain.preset_openai", "OpenAI"),
        ("brain.preset_custom", "Other"),
        ("brain.preset_ollama", "Ollama"),
        ("brain.preset_lm_studio", "LM Studio"),
        ("brain.local_preset", "Which server"),
        (
            "brain.local_about",
            "The model runs on this Mac: nothing leaves it. Start the server first.",
        ),
        (
            "brain.local_about_ollama",
            "The model runs on this Mac: nothing leaves it.",
        ),
        ("brain.url", "Address"),
        (
            "brain.url_about",
            "The base address of an OpenAI-compatible server, up to /v1.",
        ),
        (
            "brain.url_scheme",
            "Not used: the address must start with https:// (or http:// for a server on this \
             Mac).",
        ),
        (
            "brain.url_plain",
            "Not used: plain http:// would send everything, your key included, across the \
             network in clear. Use https://, or http:// only for localhost or 127.0.0.1.",
        ),
        (
            "brain.url_odd",
            "Not used: this address has no host, a name and password in it, or odd characters.",
        ),
        ("brain.model", "Model"),
        ("brain.model_hint", "The model's name"),
        ("brain.key", "API key"),
        ("brain.key_hint", "Paste your key"),
        ("brain.key_saved", "Saved in the Keychain"),
        ("brain.key_about", "Kept in the keychain, never shown."),
        ("brain.forget_key", "Forget the key"),
        (
            "brain.key_unsaved",
            "The key could not be kept in the Keychain ({why}).",
        ),
        (
            "brain.sent_cli",
            "Each question sends what the pocket shows, what {name} remembers and your last \
             few exchanges to {tool}. Nothing at all while the brain is off.",
        ),
        (
            "brain.sent_api",
            "Each question sends what the pocket shows, what {name} remembers and your last \
             few exchanges to {url}. Nothing at all while the brain is off.",
        ),
        (
            "brain.sent_local",
            "Each question goes to {url}, on this Mac, with what the pocket shows, what {name} \
             remembers and your last few exchanges.",
        ),
        ("brain.remarks", "Its own words for remarks"),
        ("brain.remarks_off", "Off"),
        ("brain.remarks_sometimes", "Sometimes"),
        ("brain.remarks_always", "Always"),
        (
            "brain.remarks_about",
            "When {name} says something on its own, the brain can say it its way. Sometimes \
             asks for every other one, lighter on your usage.",
        ),
        ("brain.talk", "Talk with {name}"),
        ("brain.menu_claude_of", "Claude Code · {account}"),
        ("brain.menu_local", "Local model"),
        ("brain.menu_api", "API key"),
        ("brain.menu_off", "Off"),
        ("brain.flair", "Character"),
        ("brain.flair_discreet", "Subtle"),
        ("brain.flair_marked", "Marked"),
        (
            "brain.flair_about",
            "Plainer or stronger. The facts stay the same.",
        ),
        ("brain.flair_about_own", "For its own voice."),
        ("brain.voice_title", "How it speaks"),
        ("brain.voice_own", "Customize"),
        ("brain.voice_text", "Its voice"),
        (
            "brain.voice_rules",
            "Its working rules still apply: figures given whole, every action asked first.",
        ),
        ("brain.voice_back", "Back to its voice"),
        ("brain.long", "Long answers"),
        ("brain.long_move", "On in the big window"),
        ("brain.long_offer", "Stay small"),
        (
            "brain.long_about",
            "A long answer goes on in the big window, or keeps its start with a button.",
        ),
        ("brain.search", "Search the web"),
        (
            "brain.search_about",
            "When a question needs fresh facts, up to three searches. Their words go to \
             Anthropic's web search, never your agenda, clipboard or notes, and {name} never \
             opens the pages.",
        ),
        ("brain.memory_title", "Memory"),
        ("brain.remember", "Remember new things"),
        ("brain.remember_ask", "Ask me first"),
        ("brain.remember_auto", "Automatically"),
        ("brain.remember_never", "Never"),
        (
            "brain.remember_ask_about",
            "When you say \u{201c}remember that…\u{201d}, {name} keeps it at once. Now and then, \
             after a pause in your conversation, it looks for something worth knowing and asks \
             you first.",
        ),
        (
            "brain.remember_auto_about",
            "After a pause in your conversation, {name} keeps what is worth knowing without \
             asking. Everything shows here, and you can correct or forget each thing.",
        ),
        (
            "brain.remember_never_about",
            "{name} keeps nothing new. What is here still helps it answer, until you forget it.",
        ),
        (
            "brain.memory_cost",
            "Each question carries only the few memories that fit it, {sent} at most: about \
             {words} words with your last one. Looking for something to remember is one small \
             question after a pause: {checks} today, {most} at most.",
        ),
        (
            "brain.memory_cost_none",
            "Each question carries only the few memories that fit it, {sent} at most. Looking \
             for something to remember is one small question after a pause: {checks} today, \
             {most} at most.",
        ),
        (
            "brain.proposed",
            "From a conversation, {when}: \u{201c}{thing}\u{201d}. Shall I keep it?",
        ),
        ("brain.proposed_keep", "Keep"),
        ("brain.proposed_drop", "Not this"),
        ("brain.item", "{thing} ({source}, {when})"),
        ("brain.item_edit", "Edit"),
        ("brain.item_editing", "Write it anew"),
        (
            "brain.item_editing_about",
            "Saved as you leave the box. Empty, it is forgotten.",
        ),
        ("brain.item_hint", "Empty, it is forgotten"),
        ("brain.item_forget", "Forget"),
        ("brain.source_asked", "you asked me"),
        ("brain.source_talk", "from a conversation"),
        ("brain.source_written", "written here"),
        ("brain.source_earlier", "from before"),
        (
            "brain.memory_empty",
            "Nothing yet. Tell {name} \u{201c}remember that…\u{201d}, or write something below.",
        ),
        ("brain.memory_add", "Add something"),
        ("brain.memory_hint", "You like short answers"),
        (
            "brain.memory_add_about",
            "On this Mac only. Never a password.",
        ),
        ("brain.memory_known", "{name} already remembers that."),
        (
            "brain.memory_secret",
            "That looks like a password, a key or a card number, so it was not kept.",
        ),
        (
            "brain.forget_about",
            "Erases every memory at once, and what waited for your yes.",
        ),
        ("brain.forget", "Forget everything"),
        ("brain.forget_not", "Keep them"),
        (
            "brain.forget_sure",
            "Forget every memory now? It cannot be undone.",
        ),
        ("brain.talks_title", "Conversations"),
        ("brain.keep", "Keep past conversations"),
        ("brain.keep_week", "For a week"),
        ("brain.keep_month", "For a month"),
        ("brain.keep_always", "Always"),
        ("brain.keep_never", "Never"),
        (
            "brain.keep_about",
            "On this Mac only, to find them again in the big window. Older ones go by \
             themselves.",
        ),
        (
            "brain.keep_never_about",
            "Nothing is written: the conversation lasts while Wibble runs, until a new one \
             starts.",
        ),
        ("brain.fresh", "Start a new conversation"),
        ("brain.fresh_half", "After half an hour"),
        ("brain.fresh_day", "After a day"),
        ("brain.fresh_never", "When I ask"),
        (
            "brain.fresh_about",
            "After this long away, the next question starts afresh.",
        ),
        ("brain.talks_none", "No past conversation yet."),
        ("brain.talks_one", "One past conversation, on this Mac."),
        (
            "brain.talks_many",
            "{count} past conversations, on this Mac.",
        ),
        ("brain.forget_talks", "Forget all conversations"),
        (
            "brain.forget_talks_about",
            "Its memories stay. There is no way back.",
        ),
        ("brain.forget_talks_button", "Forget them all"),
        (
            "brain.talks_off",
            "Turn the brain on in AI › Brain to talk with {name}: your conversations are kept \
             here.",
        ),
        (
            "brain.memory_off",
            "Turn the brain on in AI › Brain and it remembers things for you.",
        ),
        ("brain.when_today", "today"),
        ("brain.when_yesterday_day", "yesterday"),
        ("brain.when_yesterday", "Yesterday, {time}"),
        ("brain.when_day", "{day} {month}"),
        ("brain.when_year", "{day} {month} {year}"),
        (
            "brain.months",
            "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec",
        ),
        (
            "brain.memory_unsaved",
            "The memory could not be saved ({why}).",
        ),
        (
            "brain.memory_unreadable",
            "The memory could not be read, so it starts empty ({why}).",
        ),
        (
            "brain.unsaved",
            "The brain's settings could not be saved ({why}).",
        ),
        (
            "brain.unreadable",
            "The brain's settings could not be read, so they start over ({why}).",
        ),
        (
            "brain.err_looking",
            "I'm still looking for my brain on this Mac. One moment, then ask me again!",
        ),
        (
            "brain.err_no_cli",
            "{tool} isn't installed on this Mac yet. Install it, or pick another brain in \
             AI \u{203a} Brain.",
        ),
        (
            "brain.err_cli_unsafe",
            "This {tool} is too old to run apart from your own settings. Update it, then press \
             Look again in Settings.",
        ),
        (
            "brain.err_codex_gone",
            "Codex is no longer offered. Pick another brain in AI \u{203a} Brain, and off we go!",
        ),
        (
            "brain.err_no_url",
            "My brain has no address yet: write one in AI \u{203a} Brain.",
        ),
        (
            "brain.err_bad_url",
            "My brain's address can't be used as written. AI \u{203a} Brain says why.",
        ),
        (
            "brain.err_config_missing",
            "The Claude Code config folder written in Settings doesn't exist. Fix it, or pick \
             another account in AI \u{203a} Brain.",
        ),
        (
            "brain.err_no_key",
            "I need an API key first: paste one in AI \u{203a} Brain.",
        ),
        (
            "brain.trouble_offline",
            "I can't reach {server} right now: this Mac seems to be offline. Ask me again once \
             it's back!",
        ),
        (
            "brain.trouble_not_running",
            "{server} isn't answering on this Mac. Open it (or start its server), then ask me \
             again!",
        ),
        (
            "brain.err_no_engine",
            "I have nobody to think with yet. Choose who answers in AI \u{203a} Brain, and ask \
             me again!",
        ),
        (
            "brain.trouble_ollama_absent",
            "I can't find Ollama, the free app my local model runs in, on this Mac. AI \u{203a} Brain shows how to get it, step by step.",
        ),
        (
            "brain.trouble_ollama_closed",
            "Ollama isn't answering, so my local model can't either: it is most likely closed. Open it (AI \u{203a} Brain shows how), then ask me again!",
        ),
        (
            "brain.trouble_ollama_model",
            "Ollama is running, but it hasn't downloaded the model \u{201c}{model}\u{201d} \
             yet. AI \u{203a} Brain can download it in one click.",
        ),
        (
            "brain.trouble_key",
            "The API key was turned down. Paste a fresh one in AI \u{203a} Brain, and off we go.",
        ),
        (
            "brain.trouble_quota",
            "We've reached the API's limit for now. It comes back with time, or you can raise \
             it on the provider's site.",
        ),
        (
            "brain.trouble_quota_plan",
            "Claude Code says its usage limit is reached for now. It comes back with time, and \
             I'll be right here!",
        ),
        (
            "brain.trouble_busy",
            "The model is very busy just now. Ask me again in a minute?",
        ),
        (
            "brain.trouble_model",
            "The server doesn't know the model \u{201c}{model}\u{201d}. Check its name in \
             AI \u{203a} Brain.",
        ),
        (
            "brain.trouble_sign_in",
            "Claude Code wants you to sign in first: open Terminal, type claude and log in, then \
             ask me again.",
        ),
        (
            "brain.trouble_slow",
            "That one took too long, so I let it go. A shorter question, maybe?",
        ),
        (
            "brain.trouble_search_capped",
            "I stopped after three searches without an answer. A narrower question, maybe?",
        ),
        (
            "brain.trouble_other",
            "Something got in the way ({why}). Ask me again?",
        ),
        (
            "brain.trouble_silent",
            "{server} gave me no answer that time. Ask me again?",
        ),
        (
            "brain.trouble_gone",
            "{server} is no longer where I found it. I'm looking again: ask me in a moment!",
        ),
        (
            "brain.secret_left",
            "(I don't keep passwords, codes or card numbers, so I left that one out.)",
        ),
        ("brain.ask_act", "{module}: {what}?"),
        ("brain.ask_act_on", "{module}: {what}, “{target}”?"),
        ("brain.ask_turn_on", "{module}: turn on “{what}”?"),
        ("brain.ask_turn_on_plain", "{module}: turn it on?"),
        ("brain.ask_turn_off", "{module}: turn off “{what}”?"),
        ("brain.ask_turn_off_plain", "{module}: turn it off?"),
        (
            "brain.changed",
            "{module} changed in the meantime, so I left it. Ask me again?",
        ),
        ("brain.ask_remember", "Shall I remember that {thing}?"),
        (
            "brain.ask_remember_later",
            "By the way, shall I remember that {thing}?",
        ),
        ("brain.not_remembered", "Alright, I won't keep that."),
        ("brain.empty", "I have nothing to say to that!"),
        ("brain.cut_short", "(…cut short: the answer stopped there.)"),
        ("brain.searching", "Searching: {words}"),
        (
            "brain.search_capped",
            "(…I stopped after three searches: that is all I had.)",
        ),
        ("brain.ask_watch", "Shall I watch for this: {what}?"),
        (
            "brain.ask_watch_every",
            "Shall I watch for this, every time: {what}?",
        ),
        ("brain.watch_in", "in {n}, {what}"),
        ("brain.watch_set", "Set: I'm watching for it."),
        ("brain.watch_set_tomorrow", "Set, for tomorrow."),
        (
            "brain.watch_failed",
            "That did not take: nothing is set. The Watches card can set it.",
        ),
        (
            "brain.watch_none",
            "(I set no watch just now: I won't tell you by myself.)",
        ),
        (
            "brain.watch_already",
            "Set. It is so already: I'll tell you the next time.",
        ),
        ("brain.watch_same", "I'm watching for that already."),
        (
            "brain.watch_full",
            "I'm watching for {n} things already: remove one in the Watches card first.",
        ),
        (
            "brain.watch_off",
            "I can't watch for that now: the {module} service is off.",
        ),
        (
            "brain.watches_off",
            "Watches are turned off: turn them on in Services first.",
        ),
        (
            "brain.watch_unknown",
            "(That is not something I can watch for: nothing is set.)",
        ),
        ("brain.declined", "Okay, I'll leave it."),
        ("brain.done", "Done!"),
        ("brain.remembered", "Noted, I'll remember!"),
        ("brain.hint", "Ask {name} something"),
        ("brain.yes", "Yes"),
        ("brain.no", "No"),
    ],
    fr: &[
        ("brain.title", "Cerveau"),
        ("brain.forget_talks_title", "Effacer"),
        ("brain.memories", "Ses souvenirs ({count})"),
        (
            "brain.memories_about",
            "La liste, à part\u{a0}: garder, corriger, oublier.",
        ),
        ("brain.memories_title", "Ses souvenirs"),
        ("brain.privacy_title", "Ce qui part, et où"),
        (
            "brain.remarks_about_cli",
            "Quand {name} dit quelque chose de lui-même, le cerveau peut le dire à sa façon. \
             Non au départ avec Claude Code\u{a0}: chacune compte dans votre usage de Claude.",
        ),
        (
            "brain.sent_off",
            "Le cerveau est éteint\u{a0}: rien ne part vers une IA. Wibble ne va en ligne que pour \
             chercher ses mises à jour, comme le dit Général › Mises à jour.",
        ),
        (
            "brain.sent_never",
            "{name} n’envoie jamais vos fichiers ni votre écran, et vous demande avant de retenir \
             quelque chose ou d’agir pour vous.",
        ),
        (
            "brain.sent_search",
            "Avec Recherche sur internet, les mots de chaque recherche partent aussi vers la \
             recherche web d’Anthropic, trois au plus par question\u{a0}: des mots généraux, \
             jamais votre agenda, votre presse-papiers ni vos notes. {name} lit les résultats, \
             n’ouvre jamais les pages.",
        ),
        ("brain.on", "Donner un cerveau à {name}"),
        (
            "brain.on_about",
            "Éteint par défaut. Avec, {name} répond et vous propose d’agir, toujours après votre oui.",
        ),
        ("brain.engine", "Qui répond"),
        ("brain.engine_claude", "Claude Code"),
        ("brain.engine_api", "Une clé d’API"),
        ("brain.engine_local", "Un modèle local"),
        ("brain.cli_found", "{tool} est prêt sur ce Mac."),
        (
            "brain.engine_about_looking",
            "Recherche de ce qui se trouve sur ce Mac…",
        ),
        (
            "brain.engine_about_none",
            "Rien n’est prêt sur ce Mac\u{a0}: choisissez qui répond.",
        ),
        (
            "brain.engine_about_none_claude",
            "Ni modèle local ni clé ne sont prêts sur ce Mac\u{a0}: rien n’est choisi à votre \
             place. Claude Code est là si vous le voulez\u{a0}: choisissez qui répond.",
        ),
        (
            "brain.engine_about_picked",
            "Ollama est prêt\u{a0}: rien ne sort du Mac.",
        ),
        ("brain.engine_about_picked_key", "Votre clé répond."),
        (
            "brain.engine_local_note",
            "Un modèle qui tourne sur ce Mac\u{a0}: rien n’en sort.",
        ),
        (
            "brain.engine_api_note",
            "Anthropic, OpenAI ou un autre service, avec votre propre clé.",
        ),
        (
            "brain.engine_claude_note",
            "Par Claude Code, sur votre abonnement Claude.",
        ),
        ("brain.find_looking", "recherche…"),
        ("brain.find_ready", "prêt"),
        ("brain.find_ollama_model", "modèle à télécharger"),
        ("brain.find_ollama_closed", "Ollama à ouvrir"),
        ("brain.find_ollama_absent", "Ollama à installer"),
        ("brain.find_key_saved", "clé enregistrée"),
        ("brain.find_key_needed", "clé à fournir"),
        ("brain.find_on_mac", "trouvé sur ce Mac"),
        ("brain.find_not_on_mac", "pas trouvé"),
        ("brain.ollama_looking", "Recherche d’Ollama sur ce Mac…"),
        ("brain.ollama_checking", "Nouvelle vérification…"),
        (
            "brain.ollama_absent",
            "Ollama est l’app gratuite qui fait tourner le modèle ici. Téléchargez-la et ouvrez-la une fois (ou ouvrez-la, si elle est installée là où {name} ne regarde pas), puis vérifiez à nouveau.",
        ),
        ("brain.ollama_absent_title", "Ollama introuvable sur ce Mac"),
        (
            "brain.ollama_closed",
            "Il est sur ce Mac, mais {name} ne peut pas le joindre\u{a0}: il est sans doute fermé. Ouvrez-le, et {name} regarde à nouveau tout seul.",
        ),
        ("brain.ollama_closed_title", "Ollama n’est pas ouvert"),
        (
            "brain.ollama_opening",
            "{name} regarde à nouveau tout seul pendant quelques secondes, jusqu’à ce qu’Ollama réponde.",
        ),
        ("brain.ollama_opening_title", "Ouverture d’Ollama…"),
        (
            "brain.ollama_closed_command",
            "Seule sa ligne de commande est sur ce Mac. Lancez-le dans le Terminal avec «\u{a0}ollama serve\u{a0}», puis vérifiez à nouveau.",
        ),
        ("brain.ollama_closed_command_title", "Ollama ne tourne pas"),
        (
            "brain.ollama_no_model",
            "Ollama tourne. Le modèle est un gros fichier, souvent plusieurs gigaoctets, gardé par Ollama sur ce Mac. Rien n’est téléchargé sans votre accord.",
        ),
        (
            "brain.ollama_no_model_default",
            "Ollama tourne. Le modèle est un fichier d’environ 2\u{a0}Go, gardé par Ollama sur ce Mac. Rien n’est téléchargé sans votre accord.",
        ),
        (
            "brain.ollama_no_model_title",
            "Le modèle {model} n’est pas encore téléchargé",
        ),
        (
            "brain.ollama_held",
            "Ollama a déjà {models}\u{a0}: pour en utiliser un, écrivez son nom dans Modèle, ci-dessous.",
        ),
        ("brain.ollama_pull_starting", "Démarrage…"),
        (
            "brain.ollama_pulling",
            "{percent}\u{a0}% ({done} sur {total}\u{a0}Go).",
        ),
        ("brain.ollama_pulling_title", "Téléchargement de {model}"),
        (
            "brain.ollama_pull_checking",
            "Tout est arrivé. Ollama vérifie le fichier, ce qui peut prendre une minute…",
        ),
        (
            "brain.ollama_pull_failed",
            "La connexion a été coupée, ou Ollama a été fermé. Ollama garde ce qui est arrivé\u{a0}: relancez le téléchargement pour continuer.",
        ),
        (
            "brain.ollama_pull_failed_title",
            "Le téléchargement de {model} s’est arrêté",
        ),
        ("brain.ollama_pull_failed_why", "Ollama dit\u{a0}: {why}"),
        (
            "brain.ollama_pull_full",
            "Il ne reste pas assez de place sur le disque de ce Mac. Libérez de l’espace, puis relancez le téléchargement\u{a0}: Ollama garde ce qui est arrivé.",
        ),
        (
            "brain.ollama_pull_slow",
            "Il a pris plus de six heures, alors {name} a cessé d’attendre. Ollama garde ce qui est arrivé\u{a0}: relancez le téléchargement pour continuer.",
        ),
        (
            "brain.ollama_pull_unknown",
            "Vérifiez son nom dans Modèle, ci-dessous.",
        ),
        (
            "brain.ollama_pull_unknown_title",
            "Ollama ne connaît aucun modèle nommé {model}",
        ),
        (
            "brain.ollama_ready",
            "Ollama tourne avec {model}\u{a0}: {name} peut répondre.",
        ),
        ("brain.ollama_get", "Télécharger Ollama"),
        ("brain.ollama_open", "Ouvrir Ollama"),
        ("brain.ollama_pull", "Télécharger le modèle"),
        ("brain.ollama_stop", "Annuler"),
        ("brain.ollama_check", "Vérifier à nouveau"),
        (
            "brain.sent_unset",
            "Personne ne répond pour l’instant\u{a0}: rien ne part nulle part tant que vous \
             n’avez pas choisi qui répond dans IA › Cerveau.",
        ),
        (
            "brain.cli_unsafe",
            "{tool} est sur ce Mac, mais trop ancien pour tourner sans vos propres ajouts et \
             réglages\u{a0}: {name} ne s’en sert donc pas. Mettez {tool} à jour, puis cherchez à \
             nouveau.",
        ),
        (
            "brain.codex_gone",
            "Codex n’est plus proposé : il pouvait lire vos fichiers quoi que Wibble lui \
             demande. Choisissez un autre cerveau ; d’ici là, {name} ne réfléchit pas.",
        ),
        (
            "brain.cli_missing",
            "{tool} n’est pas sur ce Mac. Installez-le et cherchez à nouveau, ou choisissez un \
             autre cerveau.",
        ),
        ("brain.cli_looking", "Je cherche {tool}…"),
        ("brain.look", "Chercher à nouveau"),
        ("brain.model_auto", "Auto"),
        ("brain.model_haiku", "Haiku"),
        ("brain.model_sonnet", "Sonnet"),
        ("brain.model_opus", "Opus"),
        ("brain.model_fable", "Fable"),
        ("brain.plan_pro", "Pro"),
        ("brain.plan_max", "Max"),
        ("brain.plan_team", "Team"),
        ("brain.plan_enterprise", "Enterprise"),
        ("brain.plan_ultra", "Ultra"),
        (
            "brain.model_about_auto",
            "Auto\u{a0}: {model}, d’après votre abonnement {plan}.",
        ),
        (
            "brain.model_about_reading",
            "Auto\u{a0}: lecture de votre abonnement Claude…",
        ),
        (
            "brain.model_about_unknown",
            "Auto\u{a0}: {model}, le plus léger. Votre abonnement Claude n’a pas pu être lu (ou \
             Claude Code passe par une clé d’API).",
        ),
        (
            "brain.model_about_chosen",
            "Chaque réponse passe par {model}. Auto en choisit un d’après votre abonnement Claude.",
        ),
        (
            "brain.model_about_heavy",
            "Chaque réponse passe par {model}, qui consomme votre quota Claude bien plus vite.",
        ),
        (
            "brain.model_warn",
            "{model}, c’est sans doute beaucoup pour discuter avec un wibble, et ça consomme \
             votre quota Claude bien plus vite. Vous le prenez quand même\u{a0}?",
        ),
        ("brain.model_warn_yes", "Je prends quand même"),
        ("brain.model_warn_no", "Annuler"),
        ("brain.account", "Compte Claude Code"),
        (
            "brain.account_about",
            "Les comptes trouvés sur ce Mac. Claude Code est interrogé sur chacun\u{a0}; {name} \
             ne lit jamais leur dossier.",
        ),
        ("brain.account_asking", "lecture…"),
        ("brain.account_default", "Par défaut (~/.claude)"),
        ("brain.account_in", "connecté"),
        ("brain.account_other", "Autre dossier…"),
        ("brain.account_out", "non connecté"),
        ("brain.account_with", "{account} \u{b7} {is}"),
        ("brain.config", "Dossier de configuration de Claude Code"),
        (
            "brain.config_chosen",
            "Claude Code se connecte depuis {path}.",
        ),
        (
            "brain.config_chosen_is",
            "Claude Code se connecte depuis {path}\u{a0}: {is}.",
        ),
        (
            "brain.config_empty",
            "Écrivez le dossier où ce compte garde sa connexion. D’ici là, le compte reste \
             «\u{a0}{account}\u{a0}».",
        ),
        ("brain.config_hint", "/chemin/de/son/dossier"),
        (
            "brain.config_missing",
            "Il n’y a pas de dossier à {path}\u{a0}: {name} ne réfléchit pas tant qu’il \
             n’existe pas ou qu’un autre compte n’est pas choisi.",
        ),
        (
            "brain.cli_claude_how",
            "{name} se sert de Claude Code sans vos ajouts ni vos fichiers. Il ne voit jamais votre connexion.",
        ),
        (
            "brain.cli_not_anthropic",
            "Wibble n’est ni affilié à Anthropic ni approuvé par Anthropic. Chaque question \
             compte dans votre usage de Claude, et Anthropic peut changer ce que Claude Code \
             permet.",
        ),
        ("brain.api_preset", "Quelle API"),
        ("brain.preset_anthropic", "Anthropic"),
        ("brain.preset_openai", "OpenAI"),
        ("brain.preset_custom", "Autre"),
        ("brain.preset_ollama", "Ollama"),
        ("brain.preset_lm_studio", "LM Studio"),
        ("brain.local_preset", "Quel serveur"),
        (
            "brain.local_about",
            "Le modèle tourne sur ce Mac : rien n’en sort. Lancez d’abord le serveur.",
        ),
        (
            "brain.local_about_ollama",
            "Le modèle tourne sur ce Mac\u{a0}: rien n’en sort.",
        ),
        ("brain.url", "Adresse"),
        (
            "brain.url_about",
            "L’adresse de base d’un serveur compatible OpenAI, jusqu’à /v1.",
        ),
        (
            "brain.url_scheme",
            "Pas utilisée : l’adresse doit commencer par https:// (ou http:// pour un serveur sur \
             ce Mac).",
        ),
        (
            "brain.url_plain",
            "Pas utilisée : en http:// simple, tout partirait en clair sur le réseau, votre clé \
             comprise. Utilisez https://, ou http:// seulement pour localhost ou 127.0.0.1.",
        ),
        (
            "brain.url_odd",
            "Pas utilisée : cette adresse n’a pas d’hôte, contient un nom et un mot de passe, ou \
             des caractères étranges.",
        ),
        ("brain.model", "Modèle"),
        ("brain.model_hint", "Le nom du modèle"),
        ("brain.key", "Clé d’API"),
        ("brain.key_hint", "Collez votre clé"),
        ("brain.key_saved", "Gardée dans le trousseau"),
        (
            "brain.key_about",
            "Gardée dans le trousseau, jamais affichée.",
        ),
        ("brain.forget_key", "Oublier la clé"),
        (
            "brain.key_unsaved",
            "La clé n’a pas pu être gardée dans le trousseau ({why}).",
        ),
        (
            "brain.sent_cli",
            "Chaque question envoie à {tool} ce que montre la poche, ce dont {name} se souvient \
             et vos derniers échanges. Rien du tout quand le cerveau est éteint.",
        ),
        (
            "brain.sent_api",
            "Chaque question envoie à {url} ce que montre la poche, ce dont {name} se souvient \
             et vos derniers échanges. Rien du tout quand le cerveau est éteint.",
        ),
        (
            "brain.sent_local",
            "Chaque question part vers {url}, sur ce Mac, avec ce que montre la poche, ce dont \
             {name} se souvient et vos derniers échanges.",
        ),
        ("brain.remarks", "Ses propres mots pour les remarques"),
        ("brain.remarks_off", "Non"),
        ("brain.remarks_sometimes", "Parfois"),
        ("brain.remarks_always", "Toujours"),
        (
            "brain.remarks_about",
            "Quand {name} dit quelque chose de lui-même, le cerveau peut le dire à sa façon. \
             Parfois ne le demande qu’une fois sur deux, plus léger pour votre usage.",
        ),
        ("brain.talk", "Discuter avec {name}"),
        ("brain.menu_claude_of", "Claude Code · {account}"),
        ("brain.menu_local", "Modèle local"),
        ("brain.menu_api", "Clé d’API"),
        ("brain.menu_off", "Éteint"),
        ("brain.flair", "Caractère"),
        ("brain.flair_discreet", "Discret"),
        ("brain.flair_marked", "Net"),
        (
            "brain.flair_about",
            "Plus sobre ou plus marquée. Les faits ne changent pas.",
        ),
        ("brain.flair_about_own", "Pour sa voix d’origine."),
        ("brain.voice_title", "Sa façon de parler"),
        ("brain.voice_own", "Personnaliser"),
        ("brain.voice_text", "Sa voix"),
        (
            "brain.voice_rules",
            "Ses règles de fonctionnement restent actives\u{a0}: chiffres donnés en entier, \
             toute action demandée avant.",
        ),
        ("brain.voice_back", "Revenir à sa voix"),
        ("brain.long", "Réponses longues"),
        ("brain.long_move", "Grande fenêtre"),
        ("brain.long_offer", "Rester petite"),
        (
            "brain.long_about",
            "Une réponse longue continue dans la grande fenêtre, ou garde son début avec un bouton.",
        ),
        ("brain.search", "Recherche sur internet"),
        (
            "brain.search_about",
            "Quand une question demande des faits récents, trois recherches au plus. Leurs mots \
             partent vers la recherche web d’Anthropic, jamais votre agenda, votre presse-papiers \
             ni vos notes, et {name} n’ouvre jamais les pages.",
        ),
        ("brain.memory_title", "Mémoire"),
        ("brain.remember", "Retenir de nouvelles choses"),
        ("brain.remember_ask", "Me demander d’abord"),
        ("brain.remember_auto", "Automatiquement"),
        ("brain.remember_never", "Jamais"),
        (
            "brain.remember_ask_about",
            "Quand vous dites \u{ab}\u{a0}retiens que…\u{a0}\u{bb}, {name} le garde aussitôt. De \
             temps en temps, après une pause dans la conversation, il cherche ce qui vaut la \
             peine d’être retenu et vous demande d’abord.",
        ),
        (
            "brain.remember_auto_about",
            "Après une pause dans la conversation, {name} garde ce qui vaut la peine sans \
             demander. Tout s’affiche ici, et vous pouvez corriger ou oublier chaque chose.",
        ),
        (
            "brain.remember_never_about",
            "{name} ne retient rien de nouveau. Ce qui est ici l’aide encore à répondre, jusqu’à \
             ce que vous l’oubliiez.",
        ),
        (
            "brain.memory_cost",
            "Chaque question n’emporte que les quelques souvenirs qui la concernent, {sent} au \
             plus\u{a0}: environ {words} mots avec la dernière. Chercher quoi retenir, c’est une \
             petite question après une pause\u{a0}: {checks} aujourd’hui, {most} au plus.",
        ),
        (
            "brain.memory_cost_none",
            "Chaque question n’emporte que les quelques souvenirs qui la concernent, {sent} au \
             plus. Chercher quoi retenir, c’est une petite question après une pause\u{a0}: \
             {checks} aujourd’hui, {most} au plus.",
        ),
        (
            "brain.proposed",
            "D’une conversation, {when}\u{a0}: \u{ab}\u{a0}{thing}\u{a0}\u{bb}. Je le garde\u{a0}?",
        ),
        ("brain.proposed_keep", "Garder"),
        ("brain.proposed_drop", "Pas ça"),
        ("brain.item", "{thing} ({source}, {when})"),
        ("brain.item_edit", "Modifier"),
        ("brain.item_editing", "La réécrire"),
        (
            "brain.item_editing_about",
            "Enregistrée quand vous quittez le champ. Vide, elle est oubliée.",
        ),
        ("brain.item_hint", "Vide, c’est oublié"),
        ("brain.item_forget", "Oublier"),
        ("brain.source_asked", "à votre demande"),
        ("brain.source_talk", "d’une conversation"),
        ("brain.source_written", "écrit ici"),
        ("brain.source_earlier", "d’avant"),
        (
            "brain.memory_empty",
            "Rien pour l’instant. Dites à {name} \u{ab}\u{a0}retiens que…\u{a0}\u{bb}, ou écrivez \
             quelque chose ci-dessous.",
        ),
        ("brain.memory_add", "Ajouter quelque chose"),
        ("brain.memory_hint", "Vous aimez les réponses courtes"),
        (
            "brain.memory_add_about",
            "Sur ce Mac seulement. Jamais un mot de passe.",
        ),
        ("brain.memory_known", "{name} s’en souvient déjà."),
        (
            "brain.memory_secret",
            "Cela ressemble à un mot de passe, une clé ou un numéro de carte\u{a0}: ce n’est pas \
             gardé.",
        ),
        (
            "brain.forget_about",
            "Efface tous les souvenirs d’un coup, et ce qui attendait votre oui.",
        ),
        ("brain.forget", "Tout oublier"),
        ("brain.forget_not", "Les garder"),
        (
            "brain.forget_sure",
            "Oublier tous les souvenirs maintenant\u{a0}? C’est sans retour.",
        ),
        ("brain.talks_title", "Conversations"),
        ("brain.keep", "Garder les conversations passées"),
        ("brain.keep_week", "Une semaine"),
        ("brain.keep_month", "Un mois"),
        ("brain.keep_always", "Toujours"),
        ("brain.keep_never", "Jamais"),
        (
            "brain.keep_about",
            "Sur ce Mac seulement, pour les retrouver dans la grande fenêtre. Les plus anciennes \
             s’en vont d’elles-mêmes.",
        ),
        (
            "brain.keep_never_about",
            "Rien n’est écrit\u{a0}: la conversation dure tant que Wibble tourne, jusqu’à la \
             suivante.",
        ),
        ("brain.fresh", "Commencer une nouvelle conversation"),
        ("brain.fresh_half", "Après 30 min"),
        ("brain.fresh_day", "Après un jour"),
        ("brain.fresh_never", "Sur demande"),
        (
            "brain.fresh_about",
            "Après une absence aussi longue, la question suivante repart de zéro.",
        ),
        ("brain.talks_none", "Pas encore de conversation passée."),
        ("brain.talks_one", "Une conversation passée, sur ce Mac."),
        (
            "brain.talks_many",
            "{count} conversations passées, sur ce Mac.",
        ),
        ("brain.forget_talks", "Oublier toutes les conversations"),
        (
            "brain.forget_talks_about",
            "Ses souvenirs restent. On ne peut pas revenir en arrière.",
        ),
        ("brain.forget_talks_button", "Tout oublier"),
        (
            "brain.talks_off",
            "Allumez le cerveau dans IA › Cerveau pour discuter avec {name}\u{a0}: vos \
             conversations se rangent ici.",
        ),
        (
            "brain.memory_off",
            "Allumez le cerveau dans IA › Cerveau pour qu’il retienne des choses.",
        ),
        ("brain.when_today", "aujourd’hui"),
        ("brain.when_yesterday_day", "hier"),
        ("brain.when_yesterday", "Hier, {time}"),
        ("brain.when_day", "{day} {month}"),
        ("brain.when_year", "{day} {month} {year}"),
        (
            "brain.months",
            "janv. févr. mars avr. mai juin juil. août sept. oct. nov. déc.",
        ),
        (
            "brain.memory_unsaved",
            "La mémoire n’a pas pu être enregistrée ({why}).",
        ),
        (
            "brain.memory_unreadable",
            "La mémoire n’a pas pu être lue, elle repart vide ({why}).",
        ),
        (
            "brain.unsaved",
            "Les réglages du cerveau n’ont pas pu être enregistrés ({why}).",
        ),
        (
            "brain.unreadable",
            "Les réglages du cerveau n’ont pas pu être lus, ils repartent de zéro ({why}).",
        ),
        (
            "brain.err_looking",
            "Je cherche encore mon cerveau sur ce Mac. Un instant, puis redemandez-moi\u{a0}!",
        ),
        (
            "brain.err_no_cli",
            "{tool} n’est pas encore installé sur ce Mac. Installez-le, ou choisissez un autre \
             cerveau dans IA \u{203a} Cerveau.",
        ),
        (
            "brain.err_cli_unsafe",
            "Ce {tool} est trop ancien pour tourner à l’écart de vos propres réglages. \
             Mettez-le à jour, puis appuyez sur Chercher à nouveau dans les réglages.",
        ),
        (
            "brain.err_codex_gone",
            "Codex n’est plus proposé. Choisissez un autre cerveau dans IA \u{203a} Cerveau, et c’est reparti\u{a0}!",
        ),
        (
            "brain.err_no_url",
            "Mon cerveau n’a pas encore d’adresse\u{a0}: écrivez-en une dans IA \u{203a} Cerveau.",
        ),
        (
            "brain.err_bad_url",
            "L’adresse de mon cerveau n’est pas utilisable telle quelle. IA \u{203a} Cerveau dit pourquoi.",
        ),
        (
            "brain.err_config_missing",
            "Le dossier de configuration de Claude Code écrit dans les réglages n’existe pas. \
             Corrigez-le, ou choisissez un autre compte dans IA \u{203a} Cerveau.",
        ),
        (
            "brain.err_no_key",
            "Il me faut d’abord une clé d’API\u{a0}: collez-en une dans IA \u{203a} Cerveau.",
        ),
        (
            "brain.trouble_offline",
            "Je n’arrive pas à joindre {server}\u{a0}: ce Mac semble hors ligne. Redemandez-moi \
             dès qu’il est de retour\u{a0}!",
        ),
        (
            "brain.trouble_not_running",
            "{server} ne répond pas sur ce Mac. Ouvrez-le (ou lancez son serveur), puis \
             redemandez-moi\u{a0}!",
        ),
        (
            "brain.err_no_engine",
            "Je n’ai encore personne avec qui réfléchir. Choisissez qui répond dans IA › \
             Cerveau, puis redemandez-moi\u{a0}!",
        ),
        (
            "brain.trouble_ollama_absent",
            "Je ne trouve pas Ollama, l’app gratuite qui fait tourner mon modèle local, sur ce Mac. IA › Cerveau vous montre comment l’installer, pas à pas.",
        ),
        (
            "brain.trouble_ollama_closed",
            "Ollama ne répond pas, alors mon modèle local non plus\u{a0}: il est sans doute fermé. Ouvrez-le (IA › Cerveau montre comment), puis redemandez-moi\u{a0}!",
        ),
        (
            "brain.trouble_ollama_model",
            "Ollama tourne, mais il n’a pas encore téléchargé le modèle \
             «\u{a0}{model}\u{a0}». IA › Cerveau peut le télécharger en un clic.",
        ),
        (
            "brain.trouble_key",
            "La clé d’API a été refusée. Collez-en une nouvelle dans IA \u{203a} Cerveau, et c’est reparti.",
        ),
        (
            "brain.trouble_quota",
            "La limite de l’API est atteinte pour l’instant. Elle revient avec le temps, ou vous \
             pouvez la relever sur le site du fournisseur.",
        ),
        (
            "brain.trouble_quota_plan",
            "Claude Code dit que sa limite d’usage est atteinte pour l’instant. Elle revient avec \
             le temps, et je reste là\u{a0}!",
        ),
        (
            "brain.trouble_busy",
            "Le modèle est très occupé en ce moment. Vous me redemandez dans une minute\u{a0}?",
        ),
        (
            "brain.trouble_model",
            "Le serveur ne connaît pas le modèle \u{ab}\u{a0}{model}\u{a0}\u{bb}. Vérifiez son \
             nom dans IA \u{203a} Cerveau.",
        ),
        (
            "brain.trouble_sign_in",
            "Claude Code veut que vous vous connectiez d’abord\u{a0}: ouvrez Terminal, tapez \
             claude et connectez-vous, puis redemandez-moi.",
        ),
        (
            "brain.trouble_slow",
            "Celle-ci a pris trop de temps, alors je l’ai laissée. Une question plus courte, \
             peut-être\u{a0}?",
        ),
        (
            "brain.trouble_search_capped",
            "J’ai arrêté après trois recherches, sans réponse. Une question plus précise, \
             peut-être\u{a0}?",
        ),
        (
            "brain.trouble_other",
            "Quelque chose m’a gêné ({why}). Vous me redemandez\u{a0}?",
        ),
        (
            "brain.trouble_silent",
            "{server} ne m’a rien répondu cette fois. Vous me redemandez\u{a0}?",
        ),
        (
            "brain.trouble_gone",
            "{server} n’est plus là où je l’avais trouvé. Je cherche à nouveau\u{a0}: \
             redemandez-moi dans un instant\u{a0}!",
        ),
        (
            "brain.secret_left",
            "(Je ne garde ni mots de passe, ni codes, ni numéros de carte, alors je l’ai laissé \
             de côté.)",
        ),
        ("brain.ask_act", "{module} : {what} ?"),
        ("brain.ask_act_on", "{module} : {what}, « {target} » ?"),
        ("brain.ask_turn_on", "{module} : activer « {what} » ?"),
        ("brain.ask_turn_on_plain", "{module} : l’activer ?"),
        ("brain.ask_turn_off", "{module} : désactiver « {what} » ?"),
        ("brain.ask_turn_off_plain", "{module} : le désactiver ?"),
        (
            "brain.changed",
            "{module} a changé entre-temps, alors je n’ai rien fait. Vous me redemandez ?",
        ),
        ("brain.ask_remember", "Je retiens que {thing}\u{a0}?"),
        (
            "brain.ask_remember_later",
            "Au fait, je retiens que {thing}\u{a0}?",
        ),
        ("brain.not_remembered", "D’accord, je ne le garde pas."),
        ("brain.empty", "Je n’ai rien à dire à ça !"),
        ("brain.cut_short", "(…coupé : la réponse s’arrête là.)"),
        ("brain.searching", "Il cherche\u{a0}: {words}"),
        (
            "brain.search_capped",
            "(…j’ai arrêté après trois recherches\u{a0}: c’est tout ce que j’avais.)",
        ),
        ("brain.ask_watch", "Je guette\u{a0}: {what}\u{a0}?"),
        (
            "brain.ask_watch_every",
            "Je guette, à chaque fois\u{a0}: {what}\u{a0}?",
        ),
        ("brain.watch_in", "dans {n}, {what}"),
        ("brain.watch_set", "C’est posé\u{a0}: je guette."),
        ("brain.watch_set_tomorrow", "C’est posé, pour demain."),
        (
            "brain.watch_failed",
            "Ça n’a pas pris\u{a0}: rien n’est posé. La carte Guets peut le poser.",
        ),
        (
            "brain.watch_none",
            "(Là, je n’ai posé aucun guet\u{a0}: je ne préviendrai pas de moi-même.)",
        ),
        (
            "brain.watch_already",
            "C’est posé. C’est déjà le cas\u{a0}: je vous préviendrai la prochaine fois.",
        ),
        ("brain.watch_same", "Je guette déjà ça."),
        (
            "brain.watch_full",
            "Je guette déjà {n} choses\u{a0}: retirez-en une dans la carte Guets d’abord.",
        ),
        (
            "brain.watch_off",
            "Je ne peux pas le guetter pour l’instant\u{a0}: le service {module} est éteint.",
        ),
        (
            "brain.watches_off",
            "Les guets sont éteints\u{a0}: allumez-les d’abord dans Services.",
        ),
        (
            "brain.watch_unknown",
            "(Ça, je ne sais pas le guetter\u{a0}: rien n’est posé.)",
        ),
        ("brain.declined", "D’accord, je laisse."),
        ("brain.done", "C’est fait !"),
        ("brain.remembered", "Noté, je m’en souviendrai\u{a0}!"),
        ("brain.hint", "Demandez quelque chose à {name}"),
        ("brain.yes", "Oui"),
        ("brain.no", "Non"),
    ],
};
