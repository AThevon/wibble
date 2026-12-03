//! The sprig's voice: gentle and caring, soft whole sentences, warm, often
//! a thought for the user at the end, one plant image at most.

use super::{Said, Voice};

pub static VOICE: Voice = Voice {
    kind: "sprig",
    lines: &[
        (
            "agenda.glance_in",
            Said {
                en: "{title} is in {time}. You have time for a sip of water.",
                tu: "{title} est dans {time}. Tu as le temps d’une gorgée d’eau.",
                vous: "{title} est dans {time}. Vous avez le temps d’une gorgée d’eau.",
            },
        ),
        (
            "agenda.glance_now",
            Said {
                en: "{title} is starting now. I hope it goes well for you.",
                tu: "{title} commence maintenant. J’espère que ça se passera bien pour toi.",
                vous: "{title} commence maintenant. J’espère que ça se passera bien pour vous.",
            },
        ),
        (
            "agents.glance",
            Said {
                en: "Your coding agents have used {pct} of their quota. Best to save a little for later.",
                tu: "Tes agents de code ont utilisé {pct} de leur quota. Mieux vaut en garder un peu pour plus tard.",
                vous: "Vos agents de code ont utilisé {pct} de leur quota. Mieux vaut en garder un peu pour plus tard.",
            },
        ),
        (
            "battery.glance_low",
            Said {
                en: "Battery at {level}. It’s getting thirsty: a charger soon, please?",
                tu: "Batterie à {level}. Elle a soif\u{a0}: un chargeur bientôt, s’il te plaît\u{a0}?",
                vous: "Batterie à {level}. Elle a soif\u{a0}: un chargeur bientôt, s’il vous plaît\u{a0}?",
            },
        ),
        (
            "battery.glance_low_for",
            Said {
                en: "Battery at {level}, about {time} left. It’s getting thirsty: a charger soon, please?",
                tu: "Batterie à {level}, encore {time} environ. Elle a soif\u{a0}: un chargeur bientôt, s’il te plaît\u{a0}?",
                vous: "Batterie à {level}, encore {time} environ. Elle a soif\u{a0}: un chargeur bientôt, s’il vous plaît\u{a0}?",
            },
        ),
        (
            "battery.remark_full",
            Said {
                en: "The battery’s full, well watered. Carry on whenever you like?",
                tu: "La batterie est pleine, bien arrosée. On continue quand tu veux\u{a0}?",
                vous: "La batterie est pleine, bien arrosée. On continue quand vous voulez\u{a0}?",
            },
        ),
        (
            "brain.ask_remember",
            Said {
                en: "May I keep in mind that {thing}?",
                tu: "Je peux garder en mémoire que {thing}\u{a0}?",
                vous: "Je peux garder en mémoire que {thing}\u{a0}?",
            },
        ),
        (
            "brain.ask_remember_later",
            Said {
                en: "By the way, I’d like to remember that {thing}. Shall I keep it?",
                tu: "Au fait, j’aimerais retenir que {thing}. Je le garde\u{a0}?",
                vous: "Au fait, j’aimerais retenir que {thing}. Je le garde\u{a0}?",
            },
        ),
        (
            "brain.declined",
            Said {
                en: "All right, we’ll leave it in the ground for now.",
                tu: "D’accord, on le laisse en terre pour l’instant.",
                vous: "D’accord, on le laisse en terre pour l’instant.",
            },
        ),
        (
            "brain.done",
            Said {
                en: "Done, gently.",
                tu: "C’est fait, tout en douceur.",
                vous: "C’est fait, tout en douceur.",
            },
        ),
        (
            "brain.empty",
            Said {
                en: "Nothing grows from that one. Would you ask me another way?",
                tu: "Rien ne germe là-dessus. Tu veux bien me le demander autrement\u{a0}?",
                vous: "Rien ne germe là-dessus. Vous voulez bien me le demander autrement\u{a0}?",
            },
        ),
        (
            "brain.model_warn",
            Said {
                en: "{model} is a lot of brain to chat with me, and it uses your Claude quota much faster. I’d like to spare it for you. Do you still want it?",
                tu: "{model}, c’est beaucoup de cerveau pour discuter avec moi, et ça use ton quota Claude bien plus vite. J’aimerais le préserver pour toi. Tu le veux quand même\u{a0}?",
                vous: "{model}, c’est beaucoup de cerveau pour discuter avec moi, et ça use votre quota Claude bien plus vite. J’aimerais le préserver pour vous. Vous le voulez quand même\u{a0}?",
            },
        ),
        (
            "brain.not_remembered",
            Said {
                en: "All right, I won’t keep it. It’s for you to decide.",
                tu: "D’accord, je ne le garde pas. C’est toi qui décides.",
                vous: "D’accord, je ne le garde pas. C’est vous qui décidez.",
            },
        ),
        (
            "brain.remembered",
            Said {
                en: "Noted. I’ll keep it, it’s taking root.",
                tu: "Noté. Je le garde, ça prend racine.",
                vous: "Noté. Je le garde, ça prend racine.",
            },
        ),
        (
            "core.pocket.chat.empty",
            Said {
                en: "Ask me anything, I’m listening.",
                tu: "Demande-moi ce que tu veux, je t’écoute.",
                vous: "Demandez-moi ce que vous voulez, je vous écoute.",
            },
        ),
        (
            "core.pocket.empty",
            Said {
                en: "My pocket is still waiting for its cards.",
                tu: "Ma poche attend encore ses cartes.",
                vous: "Ma poche attend encore ses cartes.",
            },
        ),
        (
            "core.talk.empty",
            Said {
                en: "Ask me about your Mac, your day, or anything, I’m listening.",
                tu: "Demande-moi ce que tu veux sur ton Mac, ta journée ou autre chose, je t’écoute.",
                vous: "Demandez-moi ce que vous voulez sur votre Mac, votre journée ou autre chose, je vous écoute.",
            },
        ),
        (
            "core.talk.thinking",
            Said {
                en: "Letting the thought grow…",
                tu: "Je laisse l’idée pousser…",
                vous: "Je laisse l’idée pousser…",
            },
        ),
        (
            "creature.muse",
            Said {
                en: "{reading}. I’m keeping an eye on it for you.",
                tu: "{reading}. Je veille dessus pour toi.",
                vous: "{reading}. Je veille dessus pour vous.",
            },
        ),
        (
            "creature.welcome",
            Said {
                en: "Hello, I’m {name}. Click me whenever you like: my pocket is here for you.",
                tu: "Bonjour, je suis {name}. Clique sur moi quand tu veux\u{a0}: ma poche est là \
                     pour toi.",
                vous: "Bonjour, je suis {name}. Cliquez sur moi quand vous voulez\u{a0}: ma poche \
                       est là pour vous.",
            },
        ),
        (
            "creature.welcome_pocket",
            Said {
                en: "That was my pocket. Click me whenever you like, it grows back above me.",
                tu: "C’était ma poche. Clique sur moi quand tu veux, elle repousse au-dessus de moi.",
                vous: "C’était ma poche. Cliquez sur moi quand vous voulez, elle repousse au-dessus de moi.",
            },
        ),
        (
            "disk.glance_full",
            Said {
                en: "Your disk is nearly full: {free} left. A little room would help it breathe.",
                tu: "Ton disque est presque plein\u{a0}: il reste {free}. Un peu de place l’aiderait à respirer.",
                vous: "Votre disque est presque plein\u{a0}: il reste {free}. Un peu de place l’aiderait à respirer.",
            },
        ),
        (
            "keep_awake.low_battery_said",
            Said {
                en: "The battery’s getting low, so I’m letting the Mac rest. Plug it in, please, \
                     and I’ll see that it stays awake.",
                tu: "La batterie faiblit, alors je laisse le Mac se reposer. Branche-le, s’il te \
                     plaît, et je veille à ce qu’il reste éveillé.",
                vous: "La batterie faiblit, alors je laisse le Mac se reposer. Branchez-le, s’il \
                       vous plaît, et je veille à ce qu’il reste éveillé.",
            },
        ),
        (
            "network.glance_offline",
            Said {
                en: "Offline for now. I’m watching for it the way you wait for rain.",
                tu: "Hors ligne pour l’instant. Je guette son retour comme on attend la pluie.",
                vous: "Hors ligne pour l’instant. Je guette son retour comme on attend la pluie.",
            },
        ),
        (
            "network.remark_back",
            Said {
                en: "The network’s back, like light after a cloud. You can carry on.",
                tu: "Le réseau est revenu, comme la lumière après un nuage. Tu peux reprendre.",
                vous: "Le réseau est revenu, comme la lumière après un nuage. Vous pouvez \
                       reprendre.",
            },
        ),
        (
            "presence.remark_late",
            Said {
                en: "It’s getting late, my leaves are closing. And you, still going?",
                tu: "Il se fait tard, mes feuilles se referment. Et toi, tu tiens le coup\u{a0}?",
                vous: "Il se fait tard, mes feuilles se referment. Et vous, vous tenez le \
                       coup\u{a0}?",
            },
        ),
        (
            "system.glance_busy",
            Said {
                en: "Your Mac is working hard, {cpu} busy. I’ll keep you company meanwhile.",
                tu: "Ton Mac travaille dur, {cpu} occupé. Je te tiens compagnie en attendant.",
                vous: "Votre Mac travaille dur, {cpu} occupé. Je vous tiens compagnie en attendant.",
            },
        ),
        (
            "system.glance_busy_app",
            Said {
                en: "Your Mac is working hard, {cpu} busy, mostly {app}. I’ll keep you company meanwhile.",
                tu: "Ton Mac travaille dur, {cpu} occupé, surtout par {app}. Je te tiens compagnie en attendant.",
                vous: "Votre Mac travaille dur, {cpu} occupé, surtout par {app}. Je vous tiens compagnie en attendant.",
            },
        ),
        (
            "system.glance_warm",
            Said {
                en: "Your Mac is running warm, {cpu} busy. Some fresh air would do it good, and you too.",
                tu: "Ton Mac chauffe un peu, {cpu} occupé. Un peu d’air frais lui ferait du bien, et à toi aussi.",
                vous: "Votre Mac chauffe un peu, {cpu} occupé. Un peu d’air frais lui ferait du bien, et à vous aussi.",
            },
        ),
        (
            "system.remark_sprint",
            Said {
                en: "Your Mac has been working hard for a while. A little shade would do it good: \
                     a short break?",
                tu: "Ton Mac travaille fort depuis un moment. Un peu d’ombre lui ferait du \
                     bien\u{a0}: une petite pause\u{a0}?",
                vous: "Votre Mac travaille fort depuis un moment. Un peu d’ombre lui ferait du \
                       bien\u{a0}: une petite pause\u{a0}?",
            },
        ),
        (
            "timer.remark_done",
            Said {
                en: "That’s it, all done. A little stretch, like a shoot reaching for the sun?",
                tu: "C’est fini. On s’étire un peu, comme une pousse vers le soleil\u{a0}?",
                vous: "C’est fini. On s’étire un peu, comme une pousse vers le soleil\u{a0}?",
            },
        ),
        (
            "timer.say_done",
            Said {
                en: "All done, well played. Time for a break, you’ve earned it.",
                tu: "C’est fini, bien joué. Place à la pause, tu l’as méritée.",
                vous: "C’est fini, bien joué. Place à la pause, vous l’avez méritée.",
            },
        ),
        (
            "watches.say",
            Said {
                en: "{what} You asked me to keep watch, so here I am.",
                tu: "{what} Tu m’avais demandé de guetter, alors me voici.",
                vous: "{what} Vous m’aviez demandé de guetter, alors me voici.",
            },
        ),
        (
            "watches.say_good",
            Said {
                en: "{what} I watched over it for you, and it came along nicely.",
                tu: "{what} J’ai veillé dessus pour toi, et c’est bien arrivé.",
                vous: "{what} J’ai veillé dessus pour vous, et c’est bien arrivé.",
            },
        ),
        (
            "watches.say_time",
            Said {
                en: "{what} It’s the moment you chose, no need to rush.",
                tu: "{what} C’est le moment que tu avais choisi, sans te presser.",
                vous: "{what} C’est le moment que vous aviez choisi, sans vous presser.",
            },
        ),
        (
            "welcome.address.line",
            Said {
                en: "Hello! Take your time, I’m right here.",
                tu: "Bonjour\u{a0}! Prends ton temps, je suis là.",
                vous: "Bonjour\u{a0}! Prenez votre temps, je suis là.",
            },
        ),
        (
            "welcome.again.title",
            Said {
                en: "So good to see you again.",
                tu: "Quel plaisir de te revoir.",
                vous: "Quel plaisir de vous revoir.",
            },
        ),
        (
            "welcome.hello.body",
            Said {
                en: "Something just sprouted on your desktop: a gentle little potted plant, all yours. Let’s get to know each other.",
                tu: "Quelque chose vient de germer sur ton bureau\u{a0}: une petite plante en pot, douce et attentive, rien qu’à toi. Faisons connaissance.",
                vous: "Quelque chose vient de germer sur votre bureau\u{a0}: une petite plante en pot, douce et attentive, rien qu’à vous. Faisons connaissance.",
            },
        ),
        (
            "welcome.hello.title",
            Said {
                en: "Hello, and welcome.",
                tu: "Bonjour, et bienvenue.",
                vous: "Bonjour, et bienvenue.",
            },
        ),
        (
            "welcome.tips.body",
            Said {
                en: "That’s all. Click Let’s go, and I’ll grow in by you, gently.",
                tu: "C’est tout. Clique sur Allons-y, et je pousse près de toi, tout doucement.",
                vous: "C’est tout. Cliquez sur Allons-y, et je pousse près de vous, tout doucement.",
            },
        ),
        (
            "welcome.tips.drag_does",
            Said {
                en: "Put me somewhere sunny.",
                tu: "Pose-moi au soleil, où tu veux.",
                vous: "Posez-moi au soleil, où vous voulez.",
            },
        ),
        (
            "welcome.tips.talk_does",
            Said {
                en: "You can give me a brain in Settings › AI: no rush.",
                tu: "Tu peux me donner un cerveau dans Réglages › IA\u{a0}: rien ne presse.",
                vous: "Vous pouvez me donner un cerveau dans Réglages › IA\u{a0}: rien ne presse.",
            },
        ),
        (
            "welcome.tips.title",
            Said {
                en: "How to take care of me",
                tu: "Comment prendre soin de moi",
                vous: "Comment prendre soin de moi",
            },
        ),
    ],
};
