//! The keep awake module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("keep_awake.title", "Keep awake"),
        ("keep_awake.on", "Offer to keep the Mac awake"),
        ("keep_awake.length", "For how long"),
        ("keep_awake.low_battery", "Let go when the battery runs low"),
        (
            "keep_awake.low_battery_about",
            "On battery with about a fifth left, the Mac may sleep again, so it never runs \
             itself flat.",
        ),
        (
            "keep_awake.low_battery_said",
            "The battery is getting low, so I let the Mac rest. Plug it in and I'll keep it up!",
        ),
        (
            "keep_awake.length_about",
            "Off again at each Wibble launch.",
        ),
        ("keep_awake.until_off", "Until I turn it off"),
        ("keep_awake.one_hour", "1 hour"),
        ("keep_awake.three_hours", "3 hours"),
        ("keep_awake.menu", "Keep awake"),
        ("keep_awake.reading_on", "Wide awake"),
        ("keep_awake.reading_off", "Sleeps as usual"),
        ("keep_awake.left", "For {time} more"),
        ("keep_awake.until_you", "Until you turn it off"),
        ("keep_awake.glance_on", "on"),
        (
            "keep_awake.glance_left",
            "Keeping the Mac awake for {time} more",
        ),
        (
            "keep_awake.glance_until",
            "Keeping the Mac awake until you turn it off",
        ),
        ("keep_awake.minutes", "{m}\u{a0}min"),
        ("keep_awake.hours", "{h}\u{a0}h"),
        ("keep_awake.hours_minutes", "{h}\u{a0}h\u{a0}{m}"),
        ("keep_awake.more_battery", "On a low battery"),
        ("keep_awake.more_holds", "Stays awake"),
        ("keep_awake.more_lets_go", "Lets the Mac sleep"),
        ("keep_awake.more_now", "Now"),
        (
            "keep_awake.refused",
            "macOS did not let Wibble keep the Mac awake ({why}).",
        ),
        (
            "keep_awake.unreadable",
            "The keep awake settings could not be read, so the defaults apply ({why}).",
        ),
        ("keep_awake.unsaved", "A change could not be saved ({why})."),
        (
            "keep_awake.card_about",
            "Keeps the Mac awake, in one click.",
        ),
        ("keep_awake.cup_left", "left"),
        ("keep_awake.cup_awake", "awake"),
        ("keep_awake.cup_no_end", "No end"),
        ("keep_awake.cup_rest", "At rest"),
        ("keep_awake.short_until", "No limit"),
        ("keep_awake.short_one", "1\u{a0}h"),
        ("keep_awake.short_three", "3\u{a0}h"),
    ],
    fr: &[
        ("keep_awake.title", "Rester éveillé"),
        ("keep_awake.on", "Proposer de garder le Mac éveillé"),
        ("keep_awake.length", "Pendant combien de temps"),
        (
            "keep_awake.low_battery",
            "Laisser dormir quand la batterie faiblit",
        ),
        (
            "keep_awake.low_battery_about",
            "Sur batterie, à un cinquième environ, le Mac peut se rendormir\u{a0}: il ne se vide \
             jamais tout seul.",
        ),
        (
            "keep_awake.low_battery_said",
            "La batterie faiblit, alors je laisse le Mac se reposer. Branchez-le et je le garde \
             éveillé\u{a0}!",
        ),
        (
            "keep_awake.length_about",
            "Éteint à chaque démarrage de Wibble.",
        ),
        ("keep_awake.until_off", "Jusqu’à ce que je l’éteigne"),
        ("keep_awake.one_hour", "1 heure"),
        ("keep_awake.three_hours", "3 heures"),
        ("keep_awake.menu", "Rester éveillé"),
        ("keep_awake.reading_on", "Bien réveillé"),
        ("keep_awake.reading_off", "Peut s’endormir"),
        ("keep_awake.left", "Encore {time}"),
        ("keep_awake.until_you", "Jusqu’à nouvel ordre"),
        ("keep_awake.glance_on", "actif"),
        (
            "keep_awake.glance_left",
            "Le Mac reste éveillé encore {time}",
        ),
        (
            "keep_awake.glance_until",
            "Le Mac reste éveillé jusqu’à ce que vous l’arrêtiez",
        ),
        ("keep_awake.minutes", "{m}\u{a0}min"),
        ("keep_awake.hours", "{h}\u{a0}h"),
        ("keep_awake.hours_minutes", "{h}\u{a0}h\u{a0}{m}"),
        ("keep_awake.more_battery", "Batterie faible"),
        ("keep_awake.more_holds", "Il reste éveillé"),
        ("keep_awake.more_lets_go", "Il laisse le Mac dormir"),
        ("keep_awake.more_now", "Maintenant"),
        (
            "keep_awake.refused",
            "macOS n’a pas laissé Wibble garder le Mac éveillé ({why}).",
        ),
        (
            "keep_awake.unreadable",
            "Les réglages de Rester éveillé n’ont pas pu être lus\u{a0}: ceux par défaut s’appliquent ({why}).",
        ),
        (
            "keep_awake.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
        ("keep_awake.cup_left", "encore"),
        ("keep_awake.cup_awake", "éveillé"),
        ("keep_awake.cup_no_end", "Sans fin"),
        ("keep_awake.cup_rest", "Au repos"),
        ("keep_awake.short_until", "Sans limite"),
        ("keep_awake.short_one", "1\u{a0}h"),
        ("keep_awake.short_three", "3\u{a0}h"),
        ("keep_awake.card_about", "Garde le Mac éveillé, en un clic."),
    ],
};
