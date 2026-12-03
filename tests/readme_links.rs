//! The README's pictures and links: every relative path it names (a
//! Markdown link, an `src`, an `srcset`, an `href`) is a file or a folder
//! of the repository, every anchor inside the page is one of its
//! headings, every picture kept for it in `docs/images/readme` is shown,
//! and it holds no em dash. Addresses on the web are left alone.

use std::path::Path;

/// What follows each `opening` in `text`, up to the next `closing`.
fn after<'a>(text: &'a str, opening: &str, closing: char) -> Vec<&'a str> {
    text.match_indices(opening)
        .filter_map(|(at, _)| {
            let rest = &text[at + opening.len()..];
            rest.find(closing).map(|end| &rest[..end])
        })
        .collect()
}

#[test]
fn every_relative_path_of_the_readme_exists() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).expect("README.md");
    let mut targets = after(&readme, "](", ')');
    for attribute in ["src=\"", "srcset=\"", "href=\""] {
        targets.extend(after(&readme, attribute, '"'));
    }
    let local: Vec<&str> = targets
        .into_iter()
        .filter(|target| !target.contains(':') && !target.starts_with('#'))
        .collect();
    assert!(local.len() > 40, "the README names its pictures and pages");
    let missing: Vec<&str> = local
        .into_iter()
        .filter(|target| {
            let path = target.split('#').next().unwrap_or(target);
            !root.join(path).exists()
        })
        .collect();
    assert!(missing.is_empty(), "not in the repository: {missing:?}");
}

#[test]
fn every_anchor_of_the_readme_is_a_heading() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).expect("README.md");
    // A heading's anchor as GitHub makes it: lowercase, letters, digits and
    // hyphens kept, spaces to hyphens, the rest dropped.
    let headings: Vec<String> = readme
        .lines()
        .filter(|line| line.starts_with('#'))
        .map(|line| {
            line.trim_start_matches('#')
                .trim()
                .to_lowercase()
                .chars()
                .filter_map(|c| match c {
                    ' ' => Some('-'),
                    c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
                    _ => None,
                })
                .collect()
        })
        .collect();
    let mut targets = after(&readme, "](", ')');
    targets.extend(after(&readme, "href=\"", '"'));
    let lost: Vec<&str> = targets
        .into_iter()
        .filter_map(|target| target.strip_prefix('#'))
        .filter(|anchor| !headings.iter().any(|heading| heading == anchor))
        .collect();
    assert!(lost.is_empty(), "no such heading: {lost:?}");
}

#[test]
fn every_picture_kept_for_the_readme_is_shown() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).expect("README.md");
    let folder = "docs/images/readme";
    let unused: Vec<String> = std::fs::read_dir(root.join(folder))
        .expect("the README's pictures")
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| !readme.contains(&format!("{folder}/{name}")))
        .collect();
    assert!(unused.is_empty(), "kept but not shown: {unused:?}");
}

#[test]
fn the_readme_has_no_em_dash() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md")).expect("README.md");
    assert!(!readme.contains('\u{2014}'));
}
