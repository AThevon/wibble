//! The Settings page's arrangement: the groups in nav order, in each its
//! pages in order, and on each page the sections every module gave it, in
//! registry order.

use crate::i18n::Tr;
use crate::module::Section;
use crate::ui::settings_page::{self, Given, SettingsGroup};

use super::host::Slot;

/// The page's groups (`settings_page::arrange`) from what every module
/// gave: `sections[i]` is what `slots[i]` gave, with its problem.
pub(crate) fn arrange<'a>(
    slots: &'a [Slot],
    sections: &'a [Vec<Section>],
    tr: &Tr,
) -> Vec<SettingsGroup<'a>> {
    let given: Vec<Given<'a>> = slots
        .iter()
        .zip(sections)
        .map(|(slot, sections)| Given {
            module: slot.module.id(),
            problem: slot.problem.as_deref(),
            sections,
        })
        .collect();
    settings_page::arrange(&given, tr)
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::i18n::{Lang, Strings};
    use crate::module::{Control, Group, Host, Input, Module, Page};

    static NO_STRINGS: Strings = Strings { en: &[], fr: &[] };

    /// A module that only has an id.
    struct Named(&'static str);

    impl Module for Named {
        fn id(&self) -> &'static str {
            self.0
        }
        fn strings(&self) -> &'static Strings {
            &NO_STRINGS
        }
        fn name(&self, _tr: &Tr) -> String {
            self.0.to_string()
        }
        fn start(&mut self, _host: &mut dyn Host) {}
        fn poll(&mut self, _host: &mut dyn Host, _now: Instant) {}
        fn input(&mut self, _input: Input, _host: &mut dyn Host) {}
    }

    fn slot(id: &'static str, problem: Option<&str>) -> Slot {
        let mut slot = Slot::new(Box::new(Named(id)));
        slot.problem = problem.map(str::to_string);
        slot
    }

    fn section(page: Page, title: &str) -> Section {
        Section::new(page, title, vec![Control::Say(title.to_string())])
    }

    /// "group › page: module/section(!problem) ..." per page.
    fn outline(groups: &[SettingsGroup<'_>]) -> Vec<String> {
        groups
            .iter()
            .flat_map(|group| {
                group.pages.iter().map(|page| {
                    let mut line = format!("{} › {}:", group.label, page.title);
                    for placed in &page.sections {
                        line.push_str(&format!(" {}/{}", placed.module, placed.section.title));
                        if let Some(problem) = placed.problem {
                            line.push_str(&format!("(!{problem})"));
                        }
                    }
                    line
                })
            })
            .collect()
    }

    #[test]
    fn groups_keep_nav_order_pages_their_order_and_modules_registry_order() {
        let tr = Tr::new(Lang::En, &[&crate::i18n::core::STRINGS]);
        let slots = vec![
            slot("creature", None),
            slot("calls", None),
            slot("focus", None),
            slot("battery", None),
            slot("brain", None),
        ];
        let sections = vec![
            vec![
                section(Page::Captures, "shield"),
                section(Page::Character, "character"),
                section(Page::Looks, "looks"),
            ],
            vec![section(Page::Reactions, "calls")],
            vec![section(Page::Reactions, "focus")],
            vec![section(Page::Services, "battery")],
            vec![
                section(Page::Character, "words"),
                section(Page::Mind, "brain"),
                section(Page::Memory, "memory"),
            ],
        ];
        let groups = arrange(&slots, &sections, &tr);
        assert_eq!(
            outline(&groups),
            vec![
                "Wibble › Looks: creature/looks",
                "Wibble › Character: creature/character brain/words",
                "Wibble › Reactions and calm: calls/calls focus/focus",
                "Services › Services: battery/battery",
                "AI › Brain: brain/brain",
                "AI › Memory: brain/memory",
                "Privacy › Screenshots and screen sharing: creature/shield",
            ]
        );
        let order: Vec<Group> = groups.iter().map(|g| g.group).collect();
        assert_eq!(
            order,
            [Group::Wibble, Group::Services, Group::Brain, Group::Privacy]
        );
        // A page whose title says it all has no line under it.
        assert_eq!(groups[0].pages[0].about, "");
    }

    #[test]
    fn a_problem_comes_first_once_and_empty_pages_go() {
        let tr = Tr::new(Lang::Fr, &[&crate::i18n::core::STRINGS]);
        let slots = vec![
            slot("calls", Some("unreadable")),
            slot("music", None),
            slot("presence", Some("never placed")),
        ];
        let sections = vec![
            vec![
                section(Page::Reactions, "first"),
                section(Page::Reactions, "second"),
            ],
            vec![section(Page::Reactions, "music")],
            Vec::new(),
        ];
        let groups = arrange(&slots, &sections, &tr);
        assert_eq!(
            outline(&groups),
            vec!["Wibble › Réactions et calme: calls/first(!unreadable) calls/second music/music"]
        );
    }

    #[test]
    fn nothing_given_is_an_empty_page() {
        let tr = Tr::new(Lang::En, &[&crate::i18n::core::STRINGS]);
        let slots = vec![slot("creature", Some("oops"))];
        let sections = vec![Vec::new()];
        assert!(arrange(&slots, &sections, &tr).is_empty());
    }
}
