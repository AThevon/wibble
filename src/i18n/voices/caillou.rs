//! The caillou's voice: shy and a little clumsy, short soft sentences, one
//! pause (…) at most, a small sorry now and then; never shy about a fact.

use super::{Said, Voice};

pub static VOICE: Voice = Voice {
    kind: "caillou",
    lines: &[
        (
            "agenda.glance_in",
            Said {
                en: "Um… {title} is in {time}.",
                tu: "Euh… {title}, c’est dans {time}.",
                vous: "Euh… {title}, c’est dans {time}.",
            },
        ),
        (
            "agenda.glance_now",
            Said {
                en: "Sorry to interrupt… {title} starts now.",
                tu: "Pardon de te déranger… {title} commence.",
                vous: "Pardon de vous déranger… {title} commence.",
            },
        ),
        (
            "agents.glance",
            Said {
                en: "Your coding agents have used {pct} of their quota… I thought you’d want to know.",
                tu: "Tes agents de code ont utilisé {pct} de leur quota… je préférais te le dire.",
                vous: "Vos agents de code ont utilisé {pct} de leur quota… je préférais vous le dire.",
            },
        ),
        (
            "battery.glance_low",
            Said {
                en: "Battery at {level}… a charger soon, if you can?",
                tu: "Batterie à {level}… un chargeur bientôt, si tu peux\u{a0}?",
                vous: "Batterie à {level}… un chargeur bientôt, si vous pouvez\u{a0}?",
            },
        ),
        (
            "battery.glance_low_for",
            Said {
                en: "Battery at {level}, about {time} left… a charger soon, if you can?",
                tu: "Batterie à {level}, encore {time} environ… un chargeur bientôt, si tu peux\u{a0}?",
                vous: "Batterie à {level}, encore {time} environ… un chargeur bientôt, si vous pouvez\u{a0}?",
            },
        ),
        (
            "battery.remark_full",
            Said {
                en: "The battery’s full… my crystals are glowing a little.",
                tu: "La batterie est pleine… mes cristaux brillent un peu.",
                vous: "La batterie est pleine… mes cristaux brillent un peu.",
            },
        ),
        (
            "brain.ask_remember",
            Said {
                en: "May I remember that {thing}? Only if you want.",
                tu: "Je peux retenir que {thing}\u{a0}? Seulement si tu veux.",
                vous: "Je peux retenir que {thing}\u{a0}? Seulement si vous voulez.",
            },
        ),
        (
            "brain.ask_remember_later",
            Said {
                en: "Um, by the way… may I remember that {thing}?",
                tu: "Euh, au fait… je peux retenir que {thing}\u{a0}?",
                vous: "Euh, au fait… je peux retenir que {thing}\u{a0}?",
            },
        ),
        (
            "brain.declined",
            Said {
                en: "All right, sorry. I’ll leave it.",
                tu: "D’accord, pardon. Je laisse.",
                vous: "D’accord, pardon. Je laisse.",
            },
        ),
        (
            "brain.done",
            Said {
                en: "Done. I hope that’s all right.",
                tu: "C’est fait. J’espère que ça te va.",
                vous: "C’est fait. J’espère que ça vous va.",
            },
        ),
        (
            "brain.empty",
            Said {
                en: "Oh… I don’t know what to say to that.",
                tu: "Oh… je ne sais pas quoi répondre à ça.",
                vous: "Oh… je ne sais pas quoi répondre à ça.",
            },
        ),
        (
            "brain.model_warn",
            Said {
                en: "Oh… {model}, just to chat with me? It’s a lot for a little pebble, sorry, and it uses up your Claude quota much faster. Only if you really want.",
                tu: "Oh… {model}, juste pour discuter avec moi\u{a0}? C’est beaucoup pour un petit caillou, pardon, et ça use ton quota Claude bien plus vite. Seulement si tu y tiens.",
                vous: "Oh… {model}, juste pour discuter avec moi\u{a0}? C’est beaucoup pour un petit caillou, pardon, et ça use votre quota Claude bien plus vite. Seulement si vous y tenez.",
            },
        ),
        (
            "brain.not_remembered",
            Said {
                en: "All right… I won’t keep it, promise.",
                tu: "D’accord… je ne le garde pas, promis.",
                vous: "D’accord… je ne le garde pas, promis.",
            },
        ),
        (
            "brain.remembered",
            Said {
                en: "All right, I’ll remember. Thank you for trusting me with it.",
                tu: "D’accord, je m’en souviendrai. Merci de me l’avoir confié.",
                vous: "D’accord, je m’en souviendrai. Merci de me l’avoir confié.",
            },
        ),
        (
            "core.pocket.chat.empty",
            Said {
                en: "You can ask me anything, even a little thing.",
                tu: "Tu peux me demander ce que tu veux, même un petit truc.",
                vous: "Vous pouvez me demander ce que vous voulez, même un petit truc.",
            },
        ),
        (
            "core.pocket.empty",
            Said {
                en: "Nothing in my pocket yet…",
                tu: "Rien dans ma poche pour l’instant…",
                vous: "Rien dans ma poche pour l’instant…",
            },
        ),
        (
            "core.talk.empty",
            Said {
                en: "You can ask me anything: your Mac, your day, something else.",
                tu: "Tu peux me demander ce que tu veux\u{a0}: ton Mac, ta journée, autre chose.",
                vous: "Vous pouvez me demander ce que vous voulez\u{a0}: votre Mac, votre journée, autre chose.",
            },
        ),
        (
            "core.talk.thinking",
            Said {
                en: "One second, I’m thinking…",
                tu: "Une seconde, je réfléchis…",
                vous: "Une seconde, je réfléchis…",
            },
        ),
        (
            "creature.muse",
            Said {
                en: "{reading}… that’s all, sorry.",
                tu: "{reading}… c’est tout, pardon.",
                vous: "{reading}… c’est tout, pardon.",
            },
        ),
        (
            "creature.welcome",
            Said {
                en: "Oh… hello. I’m {name}. If you click me, I’ll show you my pocket.",
                tu: "Oh… bonjour. Moi, c’est {name}. Si tu cliques sur moi, je te montre ma poche.",
                vous: "Oh… bonjour. Moi, c’est {name}. Si vous cliquez sur moi, je vous montre ma \
                       poche.",
            },
        ),
        (
            "creature.welcome_pocket",
            Said {
                en: "Oh… that was my pocket. Click me, and it comes out again.",
                tu: "Oh… c’était ma poche. Clique sur moi, et elle ressort.",
                vous: "Oh… c’était ma poche. Cliquez sur moi, et elle ressort.",
            },
        ),
        (
            "disk.glance_full",
            Said {
                en: "Sorry, your disk is nearly full: {free} left. A little tidy-up, maybe?",
                tu: "Pardon, ton disque est presque plein\u{a0}: il reste {free}. Un petit rangement, peut-être\u{a0}?",
                vous: "Pardon, votre disque est presque plein\u{a0}: il reste {free}. Un petit rangement, peut-être\u{a0}?",
            },
        ),
        (
            "keep_awake.low_battery_said",
            Said {
                en: "Sorry, the battery’s getting low, so I’m letting the Mac rest. If you plug it \
                     in, I’ll keep it awake.",
                tu: "Pardon, la batterie faiblit\u{a0}: je laisse le Mac se reposer. Si tu le \
                     branches, je le garde éveillé.",
                vous: "Pardon, la batterie faiblit\u{a0}: je laisse le Mac se reposer. Si vous le \
                       branchez, je le garde éveillé.",
            },
        ),
        (
            "network.glance_offline",
            Said {
                en: "Offline for now… I’m watching for it from behind my mittens.",
                tu: "Hors ligne pour l’instant… je guette son retour derrière mes moufles.",
                vous: "Hors ligne pour l’instant… je guette son retour derrière mes moufles.",
            },
        ),
        (
            "network.remark_back",
            Said {
                en: "Oh, we’re back online. I wanted to tell you.",
                tu: "Oh, on est de nouveau en ligne. Je voulais te le dire.",
                vous: "Oh, on est de nouveau en ligne. Je voulais vous le dire.",
            },
        ),
        (
            "presence.remark_late",
            Said {
                en: "It’s getting late… I think I’m nodding off a little.",
                tu: "Il se fait tard… je crois que je m’endors un peu.",
                vous: "Il se fait tard… je crois que je m’endors un peu.",
            },
        ),
        (
            "system.glance_busy",
            Said {
                en: "Your Mac is working hard, {cpu} busy… I’m staying out of its way.",
                tu: "Ton Mac travaille dur, {cpu} occupé… je me fais tout petit.",
                vous: "Votre Mac travaille dur, {cpu} occupé… je me fais tout petit.",
            },
        ),
        (
            "system.glance_busy_app",
            Said {
                en: "Your Mac is working hard, {cpu} busy, mostly {app}… I’m staying out of its way.",
                tu: "Ton Mac travaille dur, {cpu} occupé, surtout par {app}… je me fais tout petit.",
                vous: "Votre Mac travaille dur, {cpu} occupé, surtout par {app}… je me fais tout petit.",
            },
        ),
        (
            "system.glance_warm",
            Said {
                en: "Your Mac is running a little warm, {cpu} busy… a small rest, maybe?",
                tu: "Ton Mac chauffe un peu, {cpu} occupé… un petit repos, peut-être\u{a0}?",
                vous: "Votre Mac chauffe un peu, {cpu} occupé… un petit repos, peut-être\u{a0}?",
            },
        ),
        (
            "system.remark_sprint",
            Said {
                en: "Your Mac has been running hard for a while… maybe a little break?",
                tu: "Ton Mac court depuis un moment… une petite pause, peut-être\u{a0}?",
                vous: "Votre Mac court depuis un moment… une petite pause, peut-être\u{a0}?",
            },
        ),
        (
            "timer.remark_done",
            Said {
                en: "All done… a little stretch, if you feel like it?",
                tu: "C’est fini… on s’étire un peu, si ça te dit\u{a0}?",
                vous: "C’est fini… on s’étire un peu, si ça vous dit\u{a0}?",
            },
        ),
        (
            "timer.say_done",
            Said {
                en: "All done. Well played, truly. You can breathe a little.",
                tu: "C’est fini. Bien joué, vraiment. Tu peux souffler un peu.",
                vous: "C’est fini. Bien joué, vraiment. Vous pouvez souffler un peu.",
            },
        ),
        (
            "watches.say",
            Said {
                en: "Um, sorry… {what} You asked me to tell you.",
                tu: "Euh, pardon… {what} Tu m’avais demandé de te prévenir.",
                vous: "Euh, pardon… {what} Vous m’aviez demandé de vous prévenir.",
            },
        ),
        (
            "watches.say_good",
            Said {
                en: "Oh… {what} I kept watch, like you asked.",
                tu: "Oh… {what} J’ai guetté, comme tu voulais.",
                vous: "Oh… {what} J’ai guetté, comme vous vouliez.",
            },
        ),
        (
            "watches.say_time",
            Said {
                en: "Sorry to disturb… {what} It’s the moment you told me.",
                tu: "Pardon de te déranger… {what} C’est le moment que tu m’avais dit.",
                vous: "Pardon de vous déranger… {what} C’est le moment que vous m’aviez dit.",
            },
        ),
        (
            "welcome.address.line",
            Said {
                en: "Oh… hello. Can I show you my pocket?",
                tu: "Oh… bonjour. Je peux te montrer ma poche\u{a0}?",
                vous: "Oh… bonjour. Je peux vous montrer ma poche\u{a0}?",
            },
        ),
        (
            "welcome.again.title",
            Said {
                en: "Oh… hello again.",
                tu: "Oh… re-bonjour.",
                vous: "Oh… re-bonjour.",
            },
        ),
        (
            "welcome.hello.body",
            Said {
                en: "Something just cracked open on your desktop: a shy little pebble with crystals inside, all yours. Let’s get to know each other.",
                tu: "Quelque chose vient de s’ouvrir sur ton bureau\u{a0}: un petit caillou timide, des cristaux dedans, rien qu’à toi. Faisons connaissance.",
                vous: "Quelque chose vient de s’ouvrir sur votre bureau\u{a0}: un petit caillou timide, des cristaux dedans, rien qu’à vous. Faisons connaissance.",
            },
        ),
        (
            "welcome.hello.title",
            Said {
                en: "Oh… hello.",
                tu: "Oh… bonjour.",
                vous: "Oh… bonjour.",
            },
        ),
        (
            "welcome.tips.body",
            Said {
                en: "That’s all. Click Let’s go, and I’ll roll in.",
                tu: "C’est tout. Clique sur Allons-y, et j’arrive en roulant.",
                vous: "C’est tout. Cliquez sur Allons-y, et j’arrive en roulant.",
            },
        ),
        (
            "welcome.tips.drag_does",
            Said {
                en: "Set me down wherever you like, gently.",
                tu: "Pose-moi où tu veux, doucement.",
                vous: "Posez-moi où vous voulez, doucement.",
            },
        ),
        (
            "welcome.tips.talk_does",
            Said {
                en: "If you like, give me a brain in Settings › AI.",
                tu: "Si tu veux, donne-moi un cerveau dans Réglages › IA.",
                vous: "Si vous voulez, donnez-moi un cerveau dans Réglages › IA.",
            },
        ),
        (
            "welcome.tips.title",
            Said {
                en: "How I work… well, roll",
                tu: "Comment je marche… enfin, je roule",
                vous: "Comment je marche… enfin, je roule",
            },
        ),
    ],
};
