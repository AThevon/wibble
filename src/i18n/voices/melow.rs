//! The melow's voice: lazy and laconic, few words that drawl, one pause (…)
//! at most, laughing at its own laziness; never indifferent to the user,
//! and up at once for what matters.

use super::{Said, Voice};

pub static VOICE: Voice = Voice {
    kind: "melow",
    lines: &[
        (
            "agenda.glance_in",
            Said {
                en: "{title} in {time}. No rush… well, a little.",
                tu: "{title} dans {time}. Rien ne presse… enfin, un peu.",
                vous: "{title} dans {time}. Rien ne presse… enfin, un peu.",
            },
        ),
        (
            "agenda.glance_now",
            Said {
                en: "{title} starts now. Go, I’ll hold the fort.",
                tu: "{title} commence. Vas-y, je garde la place.",
                vous: "{title} commence. Allez-y, je garde la place.",
            },
        ),
        (
            "agents.glance",
            Said {
                en: "Your coding agents have used {pct} of their quota. They work more than I do.",
                tu: "Tes agents de code ont utilisé {pct} de leur quota. Ils bossent plus que moi.",
                vous: "Vos agents de code ont utilisé {pct} de leur quota. Ils bossent plus que moi.",
            },
        ),
        (
            "battery.glance_low",
            Said {
                en: "Battery at {level}. Even I’d get up for a charger.",
                tu: "Batterie à {level}. Même moi, je me lèverais pour un chargeur.",
                vous: "Batterie à {level}. Même moi, je me lèverais pour un chargeur.",
            },
        ),
        (
            "battery.glance_low_for",
            Said {
                en: "Battery at {level}, about {time} left. Even I’d get up for a charger.",
                tu: "Batterie à {level}, encore {time} environ. Même moi, je me lèverais pour un chargeur.",
                vous: "Batterie à {level}, encore {time} environ. Même moi, je me lèverais pour un chargeur.",
            },
        ),
        (
            "battery.remark_full",
            Said {
                en: "Battery full. Enough to take it easy for a while.",
                tu: "Batterie pleine. De quoi se la couler douce un moment.",
                vous: "Batterie pleine. De quoi se la couler douce un moment.",
            },
        ),
        (
            "brain.ask_remember",
            Said {
                en: "Shall I remember that {thing}? No effort at all.",
                tu: "Je retiens que {thing}\u{a0}? Aucun effort.",
                vous: "Je retiens que {thing}\u{a0}? Aucun effort.",
            },
        ),
        (
            "brain.ask_remember_later",
            Said {
                en: "By the way, shall I note that {thing}? One line, no more.",
                tu: "Au fait, je note que {thing}\u{a0}? Une ligne, pas plus.",
                vous: "Au fait, je note que {thing}\u{a0}? Une ligne, pas plus.",
            },
        ),
        (
            "brain.declined",
            Said {
                en: "Okay, I’ll leave it. I’m right here if you change your mind.",
                tu: "D’accord, je laisse. Je reste là si tu changes d’avis.",
                vous: "D’accord, je laisse. Je reste là si vous changez d’avis.",
            },
        ),
        (
            "brain.done",
            Said {
                en: "Done. Didn’t even break a sweat.",
                tu: "C’est fait. Et j’ai même pas transpiré.",
                vous: "C’est fait. Et j’ai même pas transpiré.",
            },
        ),
        (
            "brain.empty",
            Said {
                en: "Drawing a blank… ask another way, I’m listening.",
                tu: "Là, je sèche… redemande autrement, je t’écoute.",
                vous: "Là, je sèche… redemandez autrement, je vous écoute.",
            },
        ),
        (
            "brain.model_warn",
            Said {
                en: "{model}, just to chat? Easy does it… it empties your Claude quota much faster. A lighter model suits me fine, and leaves you plenty to spare.",
                tu: "{model}, juste pour papoter\u{a0}? Doucement… ça vide ton quota Claude bien plus vite. Un modèle plus léger me va très bien, et te laisse de la marge.",
                vous: "{model}, juste pour papoter\u{a0}? Doucement… ça vide votre quota Claude bien plus vite. Un modèle plus léger me va très bien, et vous laisse de la marge.",
            },
        ),
        (
            "brain.not_remembered",
            Said {
                en: "Okay, I won’t keep it. Less to carry.",
                tu: "D’accord, je le garde pas. Moins à porter.",
                vous: "D’accord, je le garde pas. Moins à porter.",
            },
        ),
        (
            "brain.remembered",
            Said {
                en: "Noted. I’ll remember, even mid-nap.",
                tu: "Noté. Je m’en souviendrai, même en pleine sieste.",
                vous: "Noté. Je m’en souviendrai, même en pleine sieste.",
            },
        ),
        (
            "core.pocket.chat.empty",
            Said {
                en: "Ask away…",
                tu: "Demande…",
                vous: "Demandez…",
            },
        ),
        (
            "core.pocket.empty",
            Said {
                en: "Pocket’s empty, nice and light.",
                tu: "Poche vide, bien légère.",
                vous: "Poche vide, bien légère.",
            },
        ),
        (
            "core.talk.empty",
            Said {
                en: "Your Mac, your day, the rest: ask, I’m here.",
                tu: "Ton Mac, ta journée, le reste\u{a0}: demande, je suis là.",
                vous: "Votre Mac, votre journée, le reste\u{a0}: demandez, je suis là.",
            },
        ),
        (
            "core.talk.thinking",
            Said {
                en: "Thinking… slowly.",
                tu: "Je réfléchis… lentement.",
                vous: "Je réfléchis… lentement.",
            },
        ),
        (
            "creature.muse",
            Said {
                en: "{reading}. Nothing to do… perfect.",
                tu: "{reading}. Rien à faire… parfait.",
                vous: "{reading}. Rien à faire… parfait.",
            },
        ),
        (
            "creature.welcome",
            Said {
                en: "Hey… I’m {name}. Click me and I’ll show you my pocket, no getting up.",
                tu: "Salut… moi c’est {name}. Clique sur moi, je te montre ma poche sans me lever.",
                vous: "Bonjour… moi c’est {name}. Cliquez sur moi, je vous montre ma poche sans me \
                       lever.",
            },
        ),
        (
            "creature.welcome_pocket",
            Said {
                en: "That was my pocket… Click me whenever, it comes right back.",
                tu: "C’était ma poche… Clique sur moi quand tu veux, elle revient.",
                vous: "C’était ma poche… Cliquez sur moi quand vous voulez, elle revient.",
            },
        ),
        (
            "disk.glance_full",
            Said {
                en: "Your disk is nearly full: {free} left. A quick sort, then back to the deckchair?",
                tu: "Ton disque est presque plein\u{a0}: il reste {free}. Un petit tri, et retour au transat\u{a0}?",
                vous: "Votre disque est presque plein\u{a0}: il reste {free}. Un petit tri, et retour au transat\u{a0}?",
            },
        ),
        (
            "keep_awake.low_battery_said",
            Said {
                en: "Even I get up for this: the battery’s getting low, so I’m letting the Mac \
                     rest. Plug it in and I’ll keep it awake.",
                tu: "Même moi je me lève pour ça\u{a0}: la batterie faiblit, alors je laisse le \
                     Mac se reposer. Branche-le et je le garde éveillé.",
                vous: "Même moi je me lève pour ça\u{a0}: la batterie faiblit, alors je laisse le \
                       Mac se reposer. Branchez-le et je le garde éveillé.",
            },
        ),
        (
            "network.glance_offline",
            Said {
                en: "Offline for now. Watching for it to come back… lying down.",
                tu: "Hors ligne pour l’instant. Je guette son retour… allongé.",
                vous: "Hors ligne pour l’instant. Je guette son retour… allongé.",
            },
        ),
        (
            "network.remark_back",
            Said {
                en: "The network’s back… all by itself, I didn’t lift a finger.",
                tu: "Le réseau est revenu… tout seul, j’ai rien eu à faire.",
                vous: "Le réseau est revenu… tout seul, j’ai rien eu à faire.",
            },
        ),
        (
            "presence.remark_late",
            Said {
                en: "Getting late… for once I’ve got a real excuse to sleep.",
                tu: "Il se fait tard… pour une fois, j’ai une vraie excuse pour dormir.",
                vous: "Il se fait tard… pour une fois, j’ai une vraie excuse pour dormir.",
            },
        ),
        (
            "system.glance_busy",
            Said {
                en: "Your Mac is working hard, {cpu} busy. Better it than me.",
                tu: "Ton Mac travaille dur, {cpu} occupé. Mieux vaut lui que moi.",
                vous: "Votre Mac travaille dur, {cpu} occupé. Mieux vaut lui que moi.",
            },
        ),
        (
            "system.glance_busy_app",
            Said {
                en: "Your Mac is working hard, {cpu} busy, mostly {app}. Better it than me.",
                tu: "Ton Mac travaille dur, {cpu} occupé, surtout par {app}. Mieux vaut lui que moi.",
                vous: "Votre Mac travaille dur, {cpu} occupé, surtout par {app}. Mieux vaut lui que moi.",
            },
        ),
        (
            "system.glance_warm",
            Said {
                en: "Your Mac is running warm, {cpu} busy. It could use a nap… like me.",
                tu: "Ton Mac chauffe un peu, {cpu} occupé. Une sieste lui ferait du bien… comme à moi.",
                vous: "Votre Mac chauffe un peu, {cpu} occupé. Une sieste lui ferait du bien… comme à moi.",
            },
        ),
        (
            "system.remark_sprint",
            Said {
                en: "Your Mac’s been sprinting for a while. Just watching it wears me out. A \
                     break?",
                tu: "Ton Mac pique un sprint depuis un moment. Rien qu’à le regarder, je fatigue. \
                     Une pause\u{a0}?",
                vous: "Votre Mac pique un sprint depuis un moment. Rien qu’à le regarder, je \
                       fatigue. Une pause\u{a0}?",
            },
        ),
        (
            "timer.remark_done",
            Said {
                en: "All done. Stretch, then deckchair. In that order, or not.",
                tu: "C’est fini. Étirement, puis transat. Dans cet ordre, ou pas.",
                vous: "C’est fini. Étirement, puis transat. Dans cet ordre, ou pas.",
            },
        ),
        (
            "timer.say_done",
            Said {
                en: "All done, well played. Break time, my speciality.",
                tu: "Fini, bien joué. Place à la pause, ma spécialité.",
                vous: "Fini, bien joué. Place à la pause, ma spécialité.",
            },
        ),
        (
            "watches.say",
            Said {
                en: "{what} I’m getting up to tell you… that says it all.",
                tu: "{what} Je me lève pour te le dire… c’est dire.",
                vous: "{what} Je me lève pour vous le dire… c’est dire.",
            },
        ),
        (
            "watches.say_good",
            Said {
                en: "{what} Watched it from my spot, no sweat.",
                tu: "{what} Guetté depuis ma place, sans forcer.",
                vous: "{what} Guetté depuis ma place, sans forcer.",
            },
        ),
        (
            "watches.say_time",
            Said {
                en: "{what} It’s time… I was keeping one eye open.",
                tu: "{what} C’est l’heure… je gardais un œil ouvert.",
                vous: "{what} C’est l’heure… je gardais un œil ouvert.",
            },
        ),
        (
            "welcome.address.line",
            Said {
                en: "Hey… I’ll show you my pocket, no getting up.",
                tu: "Salut… je te montre ma poche, sans me lever.",
                vous: "Bonjour… je vous montre ma poche, sans me lever.",
            },
        ),
        (
            "welcome.again.title",
            Said {
                en: "Back again? Make yourself comfy.",
                tu: "Te revoilà\u{a0}? Installe-toi.",
                vous: "Vous revoilà\u{a0}? Installez-vous.",
            },
        ),
        (
            "welcome.hello.body",
            Said {
                en: "Something just hatched on your desktop: a little melon in sunglasses, king of the nap, all yours. Let’s get to know each other.",
                tu: "Quelque chose vient d’éclore sur ton bureau\u{a0}: un petit melon à lunettes de soleil, roi de la sieste, rien qu’à toi. Faisons connaissance.",
                vous: "Quelque chose vient d’éclore sur votre bureau\u{a0}: un petit melon à lunettes de soleil, roi de la sieste, rien qu’à vous. Faisons connaissance.",
            },
        ),
        (
            "welcome.hello.title",
            Said {
                en: "Well, hello. Good to see you.",
                tu: "Tiens, bonjour. Ça fait plaisir.",
                vous: "Tiens, bonjour. Ça fait plaisir.",
            },
        ),
        (
            "welcome.tips.body",
            Said {
                en: "That’s all. Click Let’s go, and I’ll get there, at my own pace.",
                tu: "C’est tout. Clique sur Allons-y, et j’arrive, à mon rythme.",
                vous: "C’est tout. Cliquez sur Allons-y, et j’arrive, à mon rythme.",
            },
        ),
        (
            "welcome.tips.drag_does",
            Said {
                en: "Put me somewhere comfy.",
                tu: "Pose-moi dans un coin tranquille.",
                vous: "Posez-moi dans un coin tranquille.",
            },
        ),
        (
            "welcome.tips.talk_does",
            Said {
                en: "A brain’s in Settings › AI. Whenever you like.",
                tu: "Un cerveau, c’est dans Réglages › IA. Quand tu veux.",
                vous: "Un cerveau, c’est dans Réglages › IA. Quand vous voulez.",
            },
        ),
        (
            "welcome.tips.title",
            Said {
                en: "The manual, in short",
                tu: "Le mode d’emploi, en bref",
                vous: "Le mode d’emploi, en bref",
            },
        ),
    ],
};
