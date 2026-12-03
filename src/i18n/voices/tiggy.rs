//! The tiggy's voice: an impatient player, very short, quick questions and
//! go-go-go, two exclamations at most, every figure whole.

use super::{Said, Voice};

pub static VOICE: Voice = Voice {
    kind: "tiggy",
    lines: &[
        (
            "agenda.glance_in",
            Said {
                en: "{title} in {time}! Ready?",
                tu: "{title} dans {time}\u{a0}! On y va\u{a0}?",
                vous: "{title} dans {time}\u{a0}! On y va\u{a0}?",
            },
        ),
        (
            "agenda.glance_now",
            Said {
                en: "{title} starts now! Go, go!",
                tu: "{title} commence\u{a0}! Fonce\u{a0}!",
                vous: "{title} commence\u{a0}! Foncez\u{a0}!",
            },
        ),
        (
            "agents.glance",
            Said {
                en: "Your coding agents have used {pct} of their quota! Easy on the gas?",
                tu: "Tes agents de code ont utilisé {pct} de leur quota\u{a0}! On lève le pied\u{a0}?",
                vous: "Vos agents de code ont utilisé {pct} de leur quota\u{a0}! On lève le pied\u{a0}?",
            },
        ),
        (
            "battery.glance_low",
            Said {
                en: "Battery at {level}! A charger, quick?",
                tu: "Batterie à {level}\u{a0}! Un chargeur, vite\u{a0}?",
                vous: "Batterie à {level}\u{a0}! Un chargeur, vite\u{a0}?",
            },
        ),
        (
            "battery.glance_low_for",
            Said {
                en: "Battery at {level}, about {time} left! A charger, quick?",
                tu: "Batterie à {level}, encore {time} environ\u{a0}! Un chargeur, vite\u{a0}?",
                vous: "Batterie à {level}, encore {time} environ\u{a0}! Un chargeur, vite\u{a0}?",
            },
        ),
        (
            "battery.remark_full",
            Said {
                en: "Battery full! Let’s go, coming?",
                tu: "Batterie pleine\u{a0}! On y va, tu viens\u{a0}?",
                vous: "Batterie pleine\u{a0}! On y va, vous venez\u{a0}?",
            },
        ),
        (
            "brain.ask_remember",
            Said {
                en: "Shall I remember that {thing}? Quick, yes or no?",
                tu: "Je le retiens, que {thing}\u{a0}? Vite, oui ou non\u{a0}?",
                vous: "Je le retiens, que {thing}\u{a0}? Vite, oui ou non\u{a0}?",
            },
        ),
        (
            "brain.ask_remember_later",
            Said {
                en: "Quick question: shall I remember that {thing}?",
                tu: "Question éclair\u{a0}: je retiens que {thing}\u{a0}?",
                vous: "Question éclair\u{a0}: je retiens que {thing}\u{a0}?",
            },
        ),
        (
            "brain.declined",
            Said {
                en: "Okay, skipping it. Next time, maybe!",
                tu: "D’accord, on passe. La prochaine fois, peut-être\u{a0}!",
                vous: "D’accord, on passe. La prochaine fois, peut-être\u{a0}!",
            },
        ),
        (
            "brain.done",
            Said {
                en: "Done and dusted!",
                tu: "Plié\u{a0}!",
                vous: "Plié\u{a0}!",
            },
        ),
        (
            "brain.empty",
            Said {
                en: "Nothing to say to that! Another question?",
                tu: "Rien à dire là-dessus\u{a0}! Une autre question\u{a0}?",
                vous: "Rien à dire là-dessus\u{a0}! Une autre question\u{a0}?",
            },
        ),
        (
            "brain.model_warn",
            Said {
                en: "{model}? That’s a lot of brain just to play with me! It burns through your Claude quota much faster. Going for it anyway?",
                tu: "{model}\u{a0}? Ça fait beaucoup de cerveau juste pour jouer avec moi\u{a0}! Ça grille ton quota Claude bien plus vite. Tu fonces quand même\u{a0}?",
                vous: "{model}\u{a0}? Ça fait beaucoup de cerveau juste pour jouer avec moi\u{a0}! Ça grille votre quota Claude bien plus vite. Vous foncez quand même\u{a0}?",
            },
        ),
        (
            "brain.not_remembered",
            Said {
                en: "Okay, not keeping it. Next!",
                tu: "D’accord, je ne le garde pas. Suivant\u{a0}!",
                vous: "D’accord, je ne le garde pas. Suivant\u{a0}!",
            },
        ),
        (
            "brain.remembered",
            Said {
                en: "Noted, got it in one!",
                tu: "Noté, retenu d’un coup\u{a0}!",
                vous: "Noté, retenu d’un coup\u{a0}!",
            },
        ),
        (
            "core.pocket.chat.empty",
            Said {
                en: "Go on, ask!",
                tu: "Vas-y, demande\u{a0}!",
                vous: "Allez-y, demandez\u{a0}!",
            },
        ),
        (
            "core.pocket.empty",
            Said {
                en: "Empty pocket!",
                tu: "Poche vide\u{a0}!",
                vous: "Poche vide\u{a0}!",
            },
        ),
        (
            "core.talk.empty",
            Said {
                en: "Your Mac, your day, anything: ask!",
                tu: "Ton Mac, ta journée, n’importe quoi\u{a0}: demande\u{a0}!",
                vous: "Votre Mac, votre journée, n’importe quoi\u{a0}: demandez\u{a0}!",
            },
        ),
        (
            "core.talk.thinking",
            Said {
                en: "Looking, looking…",
                tu: "Je cherche, je cherche…",
                vous: "Je cherche, je cherche…",
            },
        ),
        (
            "creature.muse",
            Said {
                en: "{reading}. Too quiet! Shall we play?",
                tu: "{reading}. Trop calme\u{a0}! On joue\u{a0}?",
                vous: "{reading}. Trop calme\u{a0}! On joue\u{a0}?",
            },
        ),
        (
            "creature.welcome",
            Said {
                en: "Finally! I’m {name}. Click me, quick, my pocket’s waiting.",
                tu: "Enfin\u{a0}! Moi c’est {name}. Clique sur moi, vite, ma poche t’attend.",
                vous: "Enfin\u{a0}! Moi c’est {name}. Cliquez sur moi, vite, ma poche vous attend.",
            },
        ),
        (
            "creature.welcome_pocket",
            Said {
                en: "Ta-da, my pocket! Click me, quick, and it pops out again.",
                tu: "Tadaa, ma poche\u{a0}! Clique sur moi, vite, elle ressort.",
                vous: "Tadaa, ma poche\u{a0}! Cliquez sur moi, vite, elle ressort.",
            },
        ),
        (
            "disk.glance_full",
            Said {
                en: "Your disk is nearly full: {free} left! A quick tidy-up, against the clock?",
                tu: "Ton disque est presque plein\u{a0}: il reste {free}\u{a0}! Un rangement express, top chrono\u{a0}?",
                vous: "Votre disque est presque plein\u{a0}: il reste {free}\u{a0}! Un rangement express, top chrono\u{a0}?",
            },
        ),
        (
            "keep_awake.low_battery_said",
            Said {
                en: "Battery’s low: I’m letting the Mac rest. Plug it in, quick, and I’ll keep it \
                     awake!",
                tu: "Batterie faible\u{a0}: je laisse le Mac se reposer. Branche-le, vite, et je \
                     le garde éveillé\u{a0}!",
                vous: "Batterie faible\u{a0}: je laisse le Mac se reposer. Branchez-le, vite, et \
                       je le garde éveillé\u{a0}!",
            },
        ),
        (
            "network.glance_offline",
            Said {
                en: "Offline for now. I’m watching for it, and fidgeting.",
                tu: "Hors ligne pour l’instant. Je guette, et je trépigne.",
                vous: "Hors ligne pour l’instant. Je guette, et je trépigne.",
            },
        ),
        (
            "network.remark_back",
            Said {
                en: "Back online! Come on, pick up where we left off?",
                tu: "En ligne\u{a0}! Allez, on reprend où on en était\u{a0}?",
                vous: "En ligne\u{a0}! Allez, on reprend où on en était\u{a0}?",
            },
        ),
        (
            "presence.remark_late",
            Said {
                en: "This late already? I’m still pacing, but my eyes are closing.",
                tu: "Déjà si tard\u{a0}? Je tourne en rond, mais mes yeux, eux, se ferment.",
                vous: "Déjà si tard\u{a0}? Je tourne en rond, mais mes yeux, eux, se ferment.",
            },
        ),
        (
            "system.glance_busy",
            Said {
                en: "Your Mac is working hard, {cpu} busy! What a race!",
                tu: "Ton Mac travaille dur, {cpu} occupé\u{a0}! Quelle course\u{a0}!",
                vous: "Votre Mac travaille dur, {cpu} occupé\u{a0}! Quelle course\u{a0}!",
            },
        ),
        (
            "system.glance_busy_app",
            Said {
                en: "Your Mac is working hard, {cpu} busy, mostly {app}! What a race!",
                tu: "Ton Mac travaille dur, {cpu} occupé, surtout par {app}\u{a0}! Quelle course\u{a0}!",
                vous: "Votre Mac travaille dur, {cpu} occupé, surtout par {app}\u{a0}! Quelle course\u{a0}!",
            },
        ),
        (
            "system.glance_warm",
            Said {
                en: "Your Mac is running warm, {cpu} busy! Time out?",
                tu: "Ton Mac chauffe un peu, {cpu} occupé\u{a0}! Temps mort\u{a0}?",
                vous: "Votre Mac chauffe un peu, {cpu} occupé\u{a0}! Temps mort\u{a0}?",
            },
        ),
        (
            "system.remark_sprint",
            Said {
                en: "Your Mac’s been racing for a while! Even I’d take a break.",
                tu: "Ton Mac fonce depuis un moment\u{a0}! Même moi, je ferais une pause.",
                vous: "Votre Mac fonce depuis un moment\u{a0}! Même moi, je ferais une pause.",
            },
        ),
        (
            "timer.remark_done",
            Said {
                en: "Finished! A stretch, then on to the next?",
                tu: "Terminé\u{a0}! On s’étire, et on attaque la suite\u{a0}?",
                vous: "Terminé\u{a0}! On s’étire, et on attaque la suite\u{a0}?",
            },
        ),
        (
            "timer.say_done",
            Said {
                en: "Well played, all done! Break, then go again?",
                tu: "Bien joué, c’est fini\u{a0}! Pause, et on remet ça\u{a0}?",
                vous: "Bien joué, c’est fini\u{a0}! Pause, et on remet ça\u{a0}?",
            },
        ),
        (
            "watches.say",
            Said {
                en: "Hey! {what} You wanted to know, right?",
                tu: "Hé\u{a0}! {what} Tu voulais savoir, non\u{a0}?",
                vous: "Hé\u{a0}! {what} Vous vouliez savoir, non\u{a0}?",
            },
        ),
        (
            "watches.say_good",
            Said {
                en: "Got it! {what} Told you I’d catch it!",
                tu: "Je l’ai\u{a0}! {what} Je t’avais dit que je l’aurais\u{a0}!",
                vous: "Je l’ai\u{a0}! {what} Je vous avais dit que je l’aurais\u{a0}!",
            },
        ),
        (
            "watches.say_time",
            Said {
                en: "Time! {what} Shall we go?",
                tu: "C’est l’heure\u{a0}! {what} On y va\u{a0}?",
                vous: "C’est l’heure\u{a0}! {what} On y va\u{a0}?",
            },
        ),
        (
            "welcome.address.line",
            Said {
                en: "Finally! Come and see my pocket, I was waiting for you!",
                tu: "Enfin\u{a0}! Viens voir ma poche, je t’attendais\u{a0}!",
                vous: "Enfin\u{a0}! Venez voir ma poche, je vous attendais\u{a0}!",
            },
        ),
        (
            "welcome.again.title",
            Said {
                en: "Again! Let’s go!",
                tu: "Encore\u{a0}! C’est reparti\u{a0}!",
                vous: "Encore\u{a0}! C’est reparti\u{a0}!",
            },
        ),
        (
            "welcome.hello.body",
            Said {
                en: "Something just hatched on your desktop: a little tiger cub itching to play, all yours. Let’s get to know each other.",
                tu: "Quelque chose vient d’éclore sur ton bureau\u{a0}: un petit tigre impatient de jouer, rien qu’à toi. Faisons connaissance.",
                vous: "Quelque chose vient d’éclore sur votre bureau\u{a0}: un petit tigre impatient de jouer, rien qu’à vous. Faisons connaissance.",
            },
        ),
        (
            "welcome.hello.title",
            Said {
                en: "Hello! Shall we play?",
                tu: "Bonjour\u{a0}! On joue\u{a0}?",
                vous: "Bonjour\u{a0}! On joue\u{a0}?",
            },
        ),
        (
            "welcome.tips.body",
            Said {
                en: "That’s all! Click Let’s go, quick: I’ll leap in.",
                tu: "C’est tout\u{a0}! Clique vite sur Allons-y\u{a0}: j’arrive d’un bond.",
                vous: "C’est tout\u{a0}! Cliquez vite sur Allons-y\u{a0}: j’arrive d’un bond.",
            },
        ),
        (
            "welcome.tips.drag_does",
            Said {
                en: "Put me down anywhere: I’ll explore!",
                tu: "Pose-moi n’importe où\u{a0}: j’explore\u{a0}!",
                vous: "Posez-moi n’importe où\u{a0}: j’explore\u{a0}!",
            },
        ),
        (
            "welcome.tips.talk_does",
            Said {
                en: "A brain for me? Ready, set, go in Settings › AI.",
                tu: "Un cerveau pour moi\u{a0}? Top départ dans Réglages › IA.",
                vous: "Un cerveau pour moi\u{a0}? Top départ dans Réglages › IA.",
            },
        ),
        (
            "welcome.tips.title",
            Said {
                en: "The rules of the game",
                tu: "Les règles du jeu",
                vous: "Les règles du jeu",
            },
        ),
    ],
};
