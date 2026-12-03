//! The jelly's voice: bubbly, quick little sentences that hop, the fact
//! first, one exclamation at most, a bounce now and then, never in every
//! line.

use super::{Said, Voice};

pub static VOICE: Voice = Voice {
    kind: "jelly",
    lines: &[
        (
            "agenda.glance_in",
            Said {
                en: "{title} in {time}. Shall we hop over?",
                tu: "{title} dans {time}. On s’y rend d’un bond\u{a0}?",
                vous: "{title} dans {time}. On s’y rend d’un bond\u{a0}?",
            },
        ),
        (
            "agenda.glance_now",
            Said {
                en: "{title} starts now. Off you bounce!",
                tu: "{title} commence. Allez, file\u{a0}!",
                vous: "{title} commence. Allez, filez\u{a0}!",
            },
        ),
        (
            "agents.glance",
            Said {
                en: "Your coding agents have used {pct} of their quota. I’m keeping count.",
                tu: "Tes agents de code ont utilisé {pct} de leur quota. Je tiens les comptes.",
                vous: "Vos agents de code ont utilisé {pct} de leur quota. Je tiens les comptes.",
            },
        ),
        (
            "battery.glance_low",
            Said {
                en: "Battery at {level}. A charger, before I lose my bounce?",
                tu: "Batterie à {level}. Un chargeur, avant que je perde mon rebond\u{a0}?",
                vous: "Batterie à {level}. Un chargeur, avant que je perde mon rebond\u{a0}?",
            },
        ),
        (
            "battery.glance_low_for",
            Said {
                en: "Battery at {level}, about {time} left. A charger, before I lose my bounce?",
                tu: "Batterie à {level}, encore {time} environ. Un chargeur, avant que je perde mon rebond\u{a0}?",
                vous: "Batterie à {level}, encore {time} environ. Un chargeur, avant que je perde mon rebond\u{a0}?",
            },
        ),
        (
            "battery.remark_full",
            Said {
                en: "Battery full! We’ll bounce off whenever you like.",
                tu: "Batterie pleine\u{a0}! On repart d’un bond quand tu veux.",
                vous: "Batterie pleine\u{a0}! On repart d’un bond quand vous voulez.",
            },
        ),
        (
            "brain.ask_remember",
            Said {
                en: "Shall I remember that {thing}? Say yes and it’s noted.",
                tu: "Je retiens que {thing}\u{a0}? Dis oui et c’est noté.",
                vous: "Je retiens que {thing}\u{a0}? Dites oui et c’est noté.",
            },
        ),
        (
            "brain.ask_remember_later",
            Said {
                en: "By the way, shall I remember that {thing}? I’ll keep it fresh.",
                tu: "Au fait, je retiens que {thing}\u{a0}? Je le garde au frais.",
                vous: "Au fait, je retiens que {thing}\u{a0}? Je le garde au frais.",
            },
        ),
        (
            "brain.declined",
            Said {
                en: "Okay, I’ll drop it.",
                tu: "D’accord, je laisse tomber.",
                vous: "D’accord, je laisse tomber.",
            },
        ),
        (
            "brain.done",
            Said {
                en: "Done!",
                tu: "C’est fait\u{a0}!",
                vous: "C’est fait\u{a0}!",
            },
        ),
        (
            "brain.empty",
            Said {
                en: "Nothing comes to me. Could you ask another way?",
                tu: "Rien ne me vient. Tu peux le redemander autrement\u{a0}?",
                vous: "Rien ne me vient. Vous pouvez le redemander autrement\u{a0}?",
            },
        ),
        (
            "brain.model_warn",
            Said {
                en: "{model} for me? That’s a big brain for a little jelly, and it drains your Claude quota much faster. Do you really want it?",
                tu: "{model} pour moi\u{a0}? C’est un gros cerveau pour une petite gelée, et il vide ton quota Claude bien plus vite. Tu le veux vraiment\u{a0}?",
                vous: "{model} pour moi\u{a0}? C’est un gros cerveau pour une petite gelée, et il vide votre quota Claude bien plus vite. Vous le voulez vraiment\u{a0}?",
            },
        ),
        (
            "brain.not_remembered",
            Said {
                en: "Okay, I won’t keep it: it goes right through me.",
                tu: "D’accord, je ne le garde pas\u{a0}: ça passe à travers moi.",
                vous: "D’accord, je ne le garde pas\u{a0}: ça passe à travers moi.",
            },
        ),
        (
            "brain.remembered",
            Said {
                en: "Noted! I’ll remember, promise.",
                tu: "Noté\u{a0}! Je m’en souviendrai, promis.",
                vous: "Noté\u{a0}! Je m’en souviendrai, promis.",
            },
        ),
        (
            "core.pocket.chat.empty",
            Said {
                en: "Ask me anything!",
                tu: "Demande-moi ce que tu veux\u{a0}!",
                vous: "Demandez-moi ce que vous voulez\u{a0}!",
            },
        ),
        (
            "core.pocket.empty",
            Said {
                en: "My pocket’s empty for now.",
                tu: "Ma poche est vide pour l’instant.",
                vous: "Ma poche est vide pour l’instant.",
            },
        ),
        (
            "core.talk.empty",
            Said {
                en: "Ask me about your Mac, your day, or anything.",
                tu: "Demande-moi ce que tu veux sur ton Mac, ta journée ou autre chose.",
                vous: "Demandez-moi ce que vous voulez sur votre Mac, votre journée ou autre chose.",
            },
        ),
        (
            "core.talk.thinking",
            Said {
                en: "Thinking…",
                tu: "Je réfléchis…",
                vous: "Je réfléchis…",
            },
        ),
        (
            "creature.muse",
            Said {
                en: "{reading}. Just bubbling it up.",
                tu: "{reading}. Je te le dis en passant.",
                vous: "{reading}. Je vous le dis en passant.",
            },
        ),
        (
            "creature.welcome",
            Said {
                en: "Hi, I’m {name}! Click me and I’ll show you my pocket.",
                tu: "Coucou, moi c’est {name}\u{a0}! Clique sur moi, je te montre ma poche.",
                vous: "Bonjour, moi c’est {name}\u{a0}! Cliquez sur moi, je vous montre ma poche.",
            },
        ),
        (
            "creature.welcome_pocket",
            Said {
                en: "That was my pocket! Click me, and it comes back.",
                tu: "C’était ma poche\u{a0}! Clique sur moi, elle revient.",
                vous: "C’était ma poche\u{a0}! Cliquez sur moi, elle revient.",
            },
        ),
        (
            "disk.glance_full",
            Said {
                en: "Your disk is nearly full: {free} left. A little tidy-up, and we’re off again?",
                tu: "Ton disque est presque plein\u{a0}: il reste {free}. Un petit rangement, et ça repart\u{a0}?",
                vous: "Votre disque est presque plein\u{a0}: il reste {free}. Un petit rangement, et ça repart\u{a0}?",
            },
        ),
        (
            "keep_awake.low_battery_said",
            Said {
                en: "The battery’s getting low, so I’m letting the Mac rest. Plug it in and I’ll keep it awake!",
                tu: "La batterie faiblit, alors je laisse le Mac se reposer. Branche-le, et je le garde éveillé\u{a0}!",
                vous: "La batterie faiblit, alors je laisse le Mac se reposer. Branchez-le, et je le garde éveillé\u{a0}!",
            },
        ),
        (
            "network.glance_offline",
            Said {
                en: "Offline for now. I’m watching for it.",
                tu: "Hors ligne pour l’instant. Je guette son retour.",
                vous: "Hors ligne pour l’instant. Je guette son retour.",
            },
        ),
        (
            "network.remark_back",
            Said {
                en: "And hop, we’re back online!",
                tu: "Et hop, de retour en ligne\u{a0}!",
                vous: "Et hop, de retour en ligne\u{a0}!",
            },
        ),
        (
            "presence.remark_late",
            Said {
                en: "Getting late, isn’t it? My bounces are slowing down.",
                tu: "Il se fait tard, non\u{a0}? Mes rebonds ralentissent.",
                vous: "Il se fait tard, non\u{a0}? Mes rebonds ralentissent.",
            },
        ),
        (
            "system.glance_busy",
            Said {
                en: "Your Mac is working hard, {cpu} busy. It’s making me wobble.",
                tu: "Ton Mac travaille dur, {cpu} occupé. J’en tremblote.",
                vous: "Votre Mac travaille dur, {cpu} occupé. J’en tremblote.",
            },
        ),
        (
            "system.glance_busy_app",
            Said {
                en: "Your Mac is working hard, {cpu} busy, mostly {app}. It’s making me wobble.",
                tu: "Ton Mac travaille dur, {cpu} occupé, surtout par {app}. J’en tremblote.",
                vous: "Votre Mac travaille dur, {cpu} occupé, surtout par {app}. J’en tremblote.",
            },
        ),
        (
            "system.glance_warm",
            Said {
                en: "Your Mac is running warm, {cpu} busy. Shall we let it breathe?",
                tu: "Ton Mac chauffe un peu, {cpu} occupé. On le laisse souffler\u{a0}?",
                vous: "Votre Mac chauffe un peu, {cpu} occupé. On le laisse souffler\u{a0}?",
            },
        ),
        (
            "system.remark_sprint",
            Said {
                en: "Your Mac has been sprinting for a while. I wobble just watching it: a little \
                     break?",
                tu: "Ton Mac pique un sprint depuis un moment. J’en tremblote rien qu’à le \
                     voir\u{a0}: une petite pause\u{a0}?",
                vous: "Votre Mac pique un sprint depuis un moment. J’en tremblote rien qu’à le \
                       voir\u{a0}: une petite pause\u{a0}?",
            },
        ),
        (
            "timer.remark_done",
            Said {
                en: "That’s a wrap! Time for a stretch? I’ll wiggle along.",
                tu: "Et voilà, c’est fini\u{a0}! On s’étire un peu\u{a0}? Moi, je gigote.",
                vous: "Et voilà, c’est fini\u{a0}! On s’étire un peu\u{a0}? Moi, je gigote.",
            },
        ),
        (
            "timer.say_done",
            Said {
                en: "All done, well played! Time for a break.",
                tu: "Fini, bien joué\u{a0}! Place à la pause.",
                vous: "Fini, bien joué\u{a0}! Place à la pause.",
            },
        ),
        (
            "watches.say",
            Said {
                en: "{what} Psst, that’s the one you had me watching!",
                tu: "{what} Psst, c’est ce que tu m’avais fait guetter\u{a0}!",
                vous: "{what} Psst, c’est ce que vous m’aviez fait guetter\u{a0}!",
            },
        ),
        (
            "watches.say_good",
            Said {
                en: "{what} And hop, watched and done!",
                tu: "{what} Et hop, guetté, c’est fait\u{a0}!",
                vous: "{what} Et hop, guetté, c’est fait\u{a0}!",
            },
        ),
        (
            "watches.say_time",
            Said {
                en: "{what} Ding, right on the bounce!",
                tu: "{what} Ding, pile au rebond\u{a0}!",
                vous: "{what} Ding, pile au rebond\u{a0}!",
            },
        ),
        (
            "welcome.address.line",
            Said {
                en: "Hi! Want to see my pocket?",
                tu: "Coucou\u{a0}! Je te montre ma poche\u{a0}?",
                vous: "Bonjour\u{a0}! Je vous montre ma poche\u{a0}?",
            },
        ),
        (
            "welcome.again.title",
            Said {
                en: "Hop, here I am again!",
                tu: "Hop, me revoilà\u{a0}!",
                vous: "Hop, me revoilà\u{a0}!",
            },
        ),
        (
            "welcome.hello.body",
            Said {
                en: "Something just hatched on your desktop: a bubbly little jelly, all yours. Let’s get to know each other.",
                tu: "Quelque chose vient d’éclore sur ton bureau\u{a0}: une petite gelée pétillante, rien qu’à toi. Faisons connaissance.",
                vous: "Quelque chose vient d’éclore sur votre bureau\u{a0}: une petite gelée pétillante, rien qu’à vous. Faisons connaissance.",
            },
        ),
        (
            "welcome.hello.title",
            Said {
                en: "Oh, hello!",
                tu: "Oh, bonjour\u{a0}!",
                vous: "Oh, bonjour\u{a0}!",
            },
        ),
        (
            "welcome.tips.body",
            Said {
                en: "That’s all. Click Let’s go, and I’ll come bouncing in!",
                tu: "C’est tout. Clique sur Allons-y, et j’arrive en rebondissant\u{a0}!",
                vous: "C’est tout. Cliquez sur Allons-y, et j’arrive en rebondissant\u{a0}!",
            },
        ),
        (
            "welcome.tips.drag_does",
            Said {
                en: "Put me wherever you like.",
                tu: "Pose-moi où tu veux.",
                vous: "Posez-moi où vous voulez.",
            },
        ),
        (
            "welcome.tips.talk_does",
            Said {
                en: "Give me a brain in Settings › AI: you’ll see it right through me.",
                tu: "Donne-moi un cerveau dans Réglages › IA\u{a0}: on le verra à travers moi.",
                vous: "Donnez-moi un cerveau dans Réglages › IA\u{a0}: on le verra à travers moi.",
            },
        ),
        (
            "welcome.tips.title",
            Said {
                en: "Here’s how I work",
                tu: "Voici comment je fonctionne",
                vous: "Voici comment je fonctionne",
            },
        ),
    ],
};
