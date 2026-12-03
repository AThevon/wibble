//! The battery module's texts.

use crate::i18n::Strings;

pub static STRINGS: Strings = Strings {
    en: &[
        ("battery.title", "Battery"),
        ("battery.on", "Show the battery"),
        ("battery.on_about", "Nothing leaves your Mac."),
        ("battery.react", "{name} reacts to the charger"),
        ("battery.react_about", "When you plug it in, and below 20%."),
        (
            "battery.none",
            "This Mac has no battery: it lives on the wall socket, so there is nothing to show.",
        ),
        ("battery.percent", "{n}%"),
        ("battery.minutes", "{m}\u{a0}min"),
        ("battery.hours", "{h}\u{a0}h"),
        ("battery.hours_minutes", "{h}\u{a0}h\u{a0}{m}\u{a0}min"),
        ("battery.full", "Plugged in and full"),
        (
            "battery.resting",
            "Plugged in, the charge is taking a break",
        ),
        ("battery.charging", "Charging"),
        ("battery.charging_for", "Charging, full in {time}"),
        ("battery.on_battery", "On battery"),
        ("battery.on_battery_for", "On battery, about {time} left"),
        ("battery.low", "A little hungry: a charger soon?"),
        ("battery.low_for", "A little hungry, about {time} left"),
        ("battery.glance_charging", "Charging, {level} so far"),
        (
            "battery.glance_charging_for",
            "Charging: {level}, full in {time}",
        ),
        ("battery.glance_on", "Battery at {level}"),
        (
            "battery.glance_on_for",
            "Battery at {level}, about {time} left",
        ),
        ("battery.glance_low", "Battery at {level}. A charger soon?"),
        (
            "battery.glance_low_for",
            "Battery at {level}, about {time} left. A charger soon?",
        ),
        ("battery.remark_full", "All charged up. Ready when you are!"),
        ("battery.fact_level", "Charge"),
        ("battery.fact_left", "Time left"),
        ("battery.fact_full_in", "Full in"),
        ("battery.fact_health", "Maximum capacity"),
        ("battery.fact_cycles", "Charge cycles"),
        (
            "battery.unreadable",
            "The battery settings could not be read, so the defaults apply ({why}).",
        ),
        ("battery.unsaved", "A change could not be saved ({why})."),
        ("battery.card_about", "Its charge and the time it has left."),
    ],
    fr: &[
        ("battery.title", "Batterie"),
        ("battery.on", "Afficher la batterie"),
        ("battery.on_about", "Rien ne quitte votre Mac."),
        ("battery.react", "{name} réagit au chargeur"),
        (
            "battery.react_about",
            "Quand vous le branchez, et sous 20 %.",
        ),
        (
            "battery.none",
            "Ce Mac n’a pas de batterie\u{a0}: il vit sur le secteur, il n’y a donc rien à afficher.",
        ),
        ("battery.percent", "{n}\u{a0}%"),
        ("battery.minutes", "{m}\u{a0}min"),
        ("battery.hours", "{h}\u{a0}h"),
        ("battery.hours_minutes", "{h}\u{a0}h\u{a0}{m}"),
        ("battery.full", "Branché, batterie pleine"),
        ("battery.resting", "Branché, la charge fait une pause"),
        ("battery.charging", "En charge"),
        ("battery.charging_for", "En charge, pleine dans {time}"),
        ("battery.on_battery", "Sur batterie"),
        (
            "battery.on_battery_for",
            "Sur batterie, encore {time} environ",
        ),
        (
            "battery.low",
            "Un petit creux\u{a0}: un chargeur bientôt\u{a0}?",
        ),
        ("battery.low_for", "Un petit creux, encore {time} environ"),
        (
            "battery.glance_charging",
            "En charge, {level} pour l’instant",
        ),
        (
            "battery.glance_charging_for",
            "En charge\u{a0}: {level}, pleine dans {time}",
        ),
        ("battery.glance_on", "Batterie à {level}"),
        (
            "battery.glance_on_for",
            "Batterie à {level}, encore {time} environ",
        ),
        (
            "battery.glance_low",
            "Batterie à {level}. Un chargeur bientôt\u{a0}?",
        ),
        (
            "battery.glance_low_for",
            "Batterie à {level}, encore {time} environ. Un chargeur bientôt\u{a0}?",
        ),
        (
            "battery.remark_full",
            "Batterie pleine. Prêt quand vous l’êtes\u{a0}!",
        ),
        ("battery.fact_level", "Charge"),
        ("battery.fact_left", "Autonomie"),
        ("battery.fact_full_in", "Pleine dans"),
        ("battery.fact_health", "Capacité maximale"),
        ("battery.fact_cycles", "Cycles de charge"),
        (
            "battery.unreadable",
            "Les réglages de la batterie n’ont pas pu être lus\u{a0}: ceux par défaut s’appliquent ({why}).",
        ),
        (
            "battery.unsaved",
            "Un changement n’a pas pu être enregistré ({why}).",
        ),
        (
            "battery.card_about",
            "Sa charge et le temps qu’il lui reste.",
        ),
    ],
};
