//! Each kind's own play (docs/creature.md, "Own play"), from its
//! `<id>.play.json`: it parses against its meta, every beat's clip is in
//! its GLB at the beat's length, every socket a cue holds the toy at is
//! there, and every cue's point is where the clip has the toy at that
//! moment (the behaviour lets go of it from there). The jelly has none.
//! Every play file built in `assets/creatures/` is also read as plain data,
//! so a kind whose toys the app does not know yet (Sprig's, until it is in
//! `KINDS`) is held to the same points.

use glam::Vec3;
use wibble::creature::asset::CreatureAsset;
use wibble::creature::kind::{JELLY, KINDS};
use wibble::creature::play::{Action, Beat, PlayBook};
use wibble::motion::Animator;

/// How far a cue's point may be from where the clip has the toy (m).
const NEAR: f32 = 0.02;

fn beats(book: &PlayBook) -> impl Iterator<Item = &Beat> {
    book.notice
        .iter()
        .chain(book.acts.iter().map(|act| &act.beat))
        .chain(&book.finish)
        .chain(&book.give_up)
}

#[test]
fn the_jelly_plays_its_own_scripts() {
    assert!(JELLY.own_play().is_empty());
}

#[test]
fn every_play_fits_its_asset() {
    let mut checked = 0;
    for kind in KINDS {
        let plays = kind.own_play();
        let Some(path) = kind.asset_path().filter(|_| !plays.is_empty()) else {
            continue;
        };
        let asset = CreatureAsset::load(&path).unwrap();
        let animator = Animator::new(&asset);
        for toy in kind.toys {
            let Some(book) = plays.of(toy.look) else {
                continue;
            };
            for beat in beats(book) {
                let clip = asset
                    .clip(&beat.clip)
                    .unwrap_or_else(|| panic!("{}: no clip {}", kind.id, beat.clip));
                assert!(
                    (clip.duration as f64 - beat.seconds).abs() <= 1.5 / 30.0,
                    "{}: {} lasts {} s, its clip {}",
                    kind.id,
                    beat.name,
                    beat.seconds,
                    clip.duration
                );
                // The hold in effect at a let go: the cue before it.
                let mut holding = None;
                for cue in &beat.cues {
                    let (sockets, offset) = match &cue.action {
                        Action::Hold {
                            sockets, offset, ..
                        } => {
                            holding = Some((sockets, *offset));
                            (sockets, *offset)
                        }
                        _ => match holding {
                            Some(hold) => hold,
                            None => continue,
                        },
                    };
                    for socket in sockets {
                        assert!(asset.socket(socket).is_some(), "{}: no {socket}", kind.id);
                    }
                    let at = animator
                        .own_play_point(&beat.clip, cue.at as f32, sockets, Vec3::from(offset))
                        .unwrap();
                    let point = Vec3::from(cue.point);
                    assert!(
                        at.distance(point) <= NEAR,
                        "{}: {} at {:.3} s: the toy is at {at:.3}, the cue says {point:.3}",
                        kind.id,
                        beat.name,
                        cue.at
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 0, "no kind has a play to check");
}

/// Every `<id>.play.json` built in `assets/creatures/`, read as data: each
/// beat's clip is in its kind's GLB, and each cue's point is where the clip
/// has the toy then, within 2 cm, whether or not the app knows the kind and
/// its toys yet (Sprig's before it is in `KINDS`).
#[test]
fn every_built_play_file_fits_its_clips() {
    use serde_json::Value;
    use wibble::motion::meta::Meta;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/creatures");
    let mut folders: Vec<_> = std::fs::read_dir(&root)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_dir())
        .collect();
    folders.sort();
    let mut checked = 0;
    for folder in folders {
        let id = folder.file_name().unwrap().to_string_lossy().to_string();
        let (play, glb, meta) = (
            folder.join(format!("{id}.play.json")),
            folder.join(format!("{id}.glb")),
            folder.join(format!("{id}.meta.json")),
        );
        if !play.is_file() || !glb.is_file() {
            continue;
        }
        let asset = CreatureAsset::load(&glb).unwrap();
        let animator = Animator::with_meta(&asset, Meta::load(&meta).unwrap());
        let file: Value = serde_json::from_str(&std::fs::read_to_string(&play).unwrap()).unwrap();
        for (toy, book) in file["toys"].as_object().unwrap() {
            let singles = ["notice", "settle", "finish", "give_up"]
                .into_iter()
                .filter_map(|key| book.get(key));
            let acts = book["acts"].as_array().into_iter().flatten();
            for beat in singles.chain(acts) {
                let clip = beat["clip"].as_str().unwrap();
                assert!(asset.clip(clip).is_some(), "{id} {toy}: no clip {clip}");
                // The hold in effect at a let go: the cue before it.
                let mut holding: Option<(Vec<String>, Vec3)> = None;
                for cue in beat["cues"].as_array().into_iter().flatten() {
                    if let Some(hold) = cue.get("hold") {
                        let sockets = match hold {
                            Value::String(s) => vec![s.clone()],
                            other => other
                                .as_array()
                                .unwrap()
                                .iter()
                                .map(|s| s.as_str().unwrap().to_string())
                                .collect(),
                        };
                        let offset = cue
                            .get("offset_m")
                            .and_then(Value::as_array)
                            .map(|o| {
                                Vec3::new(
                                    o[0].as_f64().unwrap() as f32,
                                    o[1].as_f64().unwrap() as f32,
                                    o[2].as_f64().unwrap() as f32,
                                )
                            })
                            .unwrap_or(Vec3::ZERO);
                        holding = Some((sockets, offset));
                    }
                    let Some((sockets, offset)) = &holding else {
                        continue;
                    };
                    let seconds = match cue.get("frame") {
                        Some(f) => f.as_f64().unwrap() as f32 / 30.0,
                        None => continue,
                    };
                    let at = animator
                        .own_play_point(clip, seconds, sockets, *offset)
                        .unwrap_or_else(|| panic!("{id} {toy}: {clip} not in the engine's slots"));
                    let p = cue["at_m"].as_array().unwrap();
                    let point = Vec3::new(
                        p[0].as_f64().unwrap() as f32,
                        p[1].as_f64().unwrap() as f32,
                        p[2].as_f64().unwrap() as f32,
                    );
                    assert!(
                        at.distance(point) <= NEAR,
                        "{id} {toy}: {clip} at {seconds:.3} s: the toy is at {at:.3}, the cue says {point:.3}"
                    );
                    checked += 1;
                }
            }
        }
    }
    assert!(checked > 0, "no built play file to check");
}
