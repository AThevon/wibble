use super::*;
use crate::creature::face::{FaceParams, MouthShape};
use crate::creature::pose::{Pose, socket_matrix, socket_position};

/// Made by tools/blender/fixtures/make_fixture.py: bones root, cog, crown and
/// the non-deform ctrl_mouth; socket_chat on the crown; a skinned box wearing
/// M_body and M_eye_L; clips idle_breathe (30 frames) and think_loop (20).
const FIXTURE: &[u8] = include_bytes!("../../../tests/fixtures/mini_jelly.glb");
const FPS: f32 = 30.0;

fn fixture() -> CreatureAsset {
    CreatureAsset::from_glb(FIXTURE).unwrap()
}

fn close(a: Vec3, b: Vec3) -> bool {
    (a - b).length() < 1e-4
}

#[test]
fn every_bone_is_read_with_its_parent_and_rest() {
    let asset = fixture();
    let names: Vec<&str> = asset
        .skeleton
        .joints
        .iter()
        .map(|j| j.name.as_str())
        .collect();
    assert_eq!(names, ["root", "cog", "crown", "ctrl_mouth"]);
    let skeleton = &asset.skeleton;
    let parent = |name| skeleton.joints[skeleton.find(name).unwrap()].parent;
    assert_eq!(parent("root"), None);
    assert_eq!(parent("cog"), skeleton.find("root"));
    assert_eq!(parent("crown"), skeleton.find("cog"));
    assert_eq!(parent("ctrl_mouth"), skeleton.find("root"));
    // Blender (0.6, 0, 0.70) is glTF (0.6, 0.70, 0): Y up, nothing converted.
    let mouth = &skeleton.joints[skeleton.find("ctrl_mouth").unwrap()];
    assert!(
        close(mouth.rest.t, Vec3::new(0.6, 0.7, 0.0)),
        "{}",
        mouth.rest.t
    );
}

#[test]
fn rest_pose_skins_the_mesh_where_it_is() {
    let asset = fixture();
    let skin = Pose::rest(&asset.skeleton).skin(&asset.skeleton);
    assert_eq!(skin.len(), asset.skeleton.skin_joints);
    for matrix in &skin {
        assert!(matrix.abs_diff_eq(Mat4::IDENTITY, 1e-4), "{matrix}");
    }
}

#[test]
fn primitives_carry_every_attribute_and_their_material() {
    let asset = fixture();
    let materials: Vec<&MaterialKind> = asset.primitives.iter().map(|p| &p.material).collect();
    assert_eq!(
        materials,
        [&MaterialKind::Body, &MaterialKind::Eye(Some(Side::Left))]
    );
    for primitive in &asset.primitives {
        let n = primitive.positions.len();
        assert!(n > 0);
        assert_eq!(primitive.mesh, "jelly_body");
        for len in [
            primitive.normals.len(),
            primitive.uv0.len(),
            primitive.uv1.len(),
            primitive.colors.len(),
            primitive.joints.len(),
            primitive.weights.len(),
        ] {
            assert_eq!(len, n);
        }
        assert!(primitive.is_skinned());
        assert_eq!(primitive.indices.len() % 3, 0);
        for weights in &primitive.weights {
            assert!((weights.element_sum() - 1.0).abs() < 1e-4);
        }
        for color in &primitive.colors {
            assert!(
                (color.w - 0.25).abs() < 1e-3,
                "COLOR_0 keeps its alpha: {color}"
            );
        }
    }
}

#[test]
fn sockets_hang_from_their_bone() {
    let asset = fixture();
    let socket = asset.socket("socket_chat").unwrap();
    assert_eq!(asset.skeleton.joints[socket.joint].name, "crown");
    assert_eq!(socket.extras["purpose"], "chat");
    let world = Pose::rest(&asset.skeleton).world(&asset.skeleton);
    let at = socket_position(&world, socket);
    assert!(close(at, Vec3::new(0.0, 1.06, 0.0)), "{at}");
}

#[test]
fn mirrored_lookups_swap_the_sides() {
    assert_eq!(mirror_name("socket_hand_L"), "socket_hand_R");
    assert_eq!(mirror_name("socket_cling_R"), "socket_cling_L");
    assert_eq!(mirror_name("socket_cling_top"), "socket_cling_top");
    let mut asset = fixture();
    let crown = asset.skeleton.find("crown").unwrap();
    for name in ["socket_hand_L", "socket_hand_R"] {
        asset.sockets.push(Socket {
            name: name.to_string(),
            joint: crown,
            local: Transform::IDENTITY,
            extras: Value::Null,
        });
    }
    let shown = |name: &str, mirrored: bool| {
        asset
            .socket_mirrored(name, mirrored)
            .map(|socket| socket.name.as_str())
    };
    assert_eq!(shown("socket_hand_L", false), Some("socket_hand_L"));
    assert_eq!(shown("socket_hand_L", true), Some("socket_hand_R"));
    assert_eq!(shown("socket_chat", true), Some("socket_chat"));
}

#[test]
fn custom_properties_come_through_as_extras() {
    let asset = fixture();
    assert_eq!(asset.extras["jelly_rig"]["jelly_fixture"], 1);
    assert_eq!(asset.extras["socket_chat"]["purpose"], "chat");
}

#[test]
fn clips_have_their_length_and_sample_into_a_pose() {
    let asset = fixture();
    let idle = asset.clip("idle_breathe").unwrap();
    assert!(
        (idle.duration - 30.0 / FPS).abs() < 1e-4,
        "{}",
        idle.duration
    );
    let think = asset.clip("think_loop").unwrap();
    assert!(
        (think.duration - 20.0 / FPS).abs() < 1e-4,
        "{}",
        think.duration
    );

    let skeleton = &asset.skeleton;
    let crown = skeleton.find("crown").unwrap();
    let mut pose = Pose::rest(skeleton);
    idle.sample(15.0 / FPS, &mut pose);
    let rise = pose.locals[crown].t - skeleton.joints[crown].rest.t;
    assert!(close(rise, Vec3::new(0.0, 0.006, 0.0)), "{rise}");
}

#[test]
fn data_bones_round_trip_through_the_export() {
    let asset = fixture();
    let skeleton = &asset.skeleton;
    let think = asset.clip("think_loop").unwrap();
    let mouth = skeleton.find("ctrl_mouth").unwrap();
    let channel = think
        .channels
        .iter()
        .find(|c| c.joint == mouth && c.path() == ChannelPath::Translation)
        .unwrap();
    assert_eq!(
        channel.interpolation,
        Interpolation::Step,
        "enum channels are constant"
    );

    let face_at = |frame: f32| {
        let mut pose = Pose::rest(skeleton);
        think.sample(frame / FPS, &mut pose);
        FaceParams::from_pose(&pose, skeleton)
    };
    assert_eq!(face_at(5.0).mouth, MouthShape::Smile);
    let face = face_at(10.0);
    assert_eq!(face.mouth, MouthShape::OpenSmile);
    assert!((face.mouth_open - 0.5).abs() < 1e-4);
    assert!((face.mouth_curve + 0.25).abs() < 1e-4);
    // Step holds between keys.
    assert_eq!(face_at(14.5).mouth, MouthShape::OpenSmile);
}

#[test]
fn malformed_input_is_an_error() {
    assert!(CreatureAsset::from_glb(b"").is_err());
    assert!(CreatureAsset::from_glb(b"not a glb at all").is_err());
    for cut in [12, 100, FIXTURE.len() / 2, FIXTURE.len() - 1] {
        assert!(
            CreatureAsset::from_glb(&FIXTURE[..cut]).is_err(),
            "cut at {cut}"
        );
    }
    let missing = CreatureAsset::load(Path::new("/nonexistent/jelly.glb")).unwrap_err();
    assert!(missing.contains("/nonexistent/jelly.glb"), "{missing}");
}

#[test]
fn a_loaded_asset_finds_its_sidecars() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini_jelly.glb");
    let asset = CreatureAsset::load(&path).unwrap();
    assert_eq!(
        asset.sidecar("jelly_masks.png"),
        Some(path.with_file_name("jelly_masks.png"))
    );
    assert_eq!(
        fixture().sidecar("jelly_masks.png"),
        None,
        "from bytes, no folder"
    );
    // A kind's sidecars are named after its GLB's stem.
    assert_eq!(
        asset.meta_path(),
        Some(path.with_file_name("mini_jelly.meta.json"))
    );
    assert_eq!(
        asset.masks_path(),
        Some(path.with_file_name("mini_jelly_masks.png"))
    );
    assert_eq!(fixture().meta_path(), None);
}

/// A GLB from `json` and its binary chunk.
fn glb(json: &str, bin: &[u8]) -> Vec<u8> {
    let pad = |mut bytes: Vec<u8>, with: u8| {
        while !bytes.len().is_multiple_of(4) {
            bytes.push(with);
        }
        bytes
    };
    let json = pad(json.as_bytes().to_vec(), b' ');
    let bin = pad(bin.to_vec(), 0);
    let total = 12 + 8 + json.len() + 8 + bin.len();
    let mut out = Vec::new();
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(json.len() as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&json);
    out.extend_from_slice(&(bin.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(&bin);
    out
}

/// One triangle skinned to `root`; `ctrl_x` hangs from `root` but is not in
/// the skin, and `socket_tip` hangs from `ctrl_x`.
fn hand_made(skinned: bool) -> Vec<u8> {
    let mut bin = Vec::new();
    for v in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
        for c in v {
            bin.extend_from_slice(&c.to_le_bytes());
        }
    }
    for c in Mat4::IDENTITY.to_cols_array() {
        bin.extend_from_slice(&c.to_le_bytes());
    }
    let skin = if skinned { r#","skin":0"# } else { "" };
    let skins = if skinned {
        r#","skins":[{"joints":[1],"inverseBindMatrices":1}]"#
    } else {
        ""
    };
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],
"nodes":[{{"name":"rig","children":[1,4]}},{{"name":"root","children":[2]}},
{{"name":"ctrl_x","translation":[0.5,0.25,0],"children":[3]}},
{{"name":"socket_tip","translation":[0,0.1,0]}},{{"name":"body","mesh":0{skin}}}],
"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}}}}]}}],
"buffers":[{{"byteLength":{len}}}],
"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":64}}],
"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}},
{{"bufferView":1,"componentType":5126,"count":1,"type":"MAT4"}}]{skins}}}"#,
        len = bin.len(),
    );
    glb(&json, &bin)
}

#[test]
fn bones_outside_the_skin_are_found_under_the_armature() {
    let asset = CreatureAsset::from_glb(&hand_made(true)).unwrap();
    let skeleton = &asset.skeleton;
    assert_eq!(skeleton.skin_joints, 1);
    let names: Vec<&str> = skeleton.joints.iter().map(|j| j.name.as_str()).collect();
    assert_eq!(names, ["root", "ctrl_x"]);
    assert_eq!(skeleton.joints[1].parent, Some(0));
    let socket = asset.socket("socket_tip").unwrap();
    assert_eq!(socket.joint, 1);
    let world = Pose::rest(skeleton).world(skeleton);
    assert!(close(
        socket_position(&world, socket),
        Vec3::new(0.5, 0.35, 0.0)
    ));
    // Unnamed material, no indices: an `Other("")` triangle list 0, 1, 2.
    assert_eq!(
        asset.primitives[0].material,
        MaterialKind::Other(String::new())
    );
    assert_eq!(asset.primitives[0].indices, [0, 1, 2]);
    assert!(asset.clips.is_empty());
}

#[test]
fn nodes_in_a_loop_are_an_error_not_a_hang() {
    // `root` and `ctrl_x` are each other's child.
    let mut bin = Vec::new();
    for c in [0.0f32, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0] {
        bin.extend_from_slice(&c.to_le_bytes());
    }
    for c in Mat4::IDENTITY.to_cols_array() {
        bin.extend_from_slice(&c.to_le_bytes());
    }
    let json = format!(
        r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],
"nodes":[{{"name":"rig","children":[1,3]}},{{"name":"root","children":[2]}},
{{"name":"ctrl_x","children":[1]}},{{"name":"body","mesh":0,"skin":0}}],
"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}}}}]}}],
"skins":[{{"joints":[1],"inverseBindMatrices":1}}],
"buffers":[{{"byteLength":{len}}}],
"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":64}}],
"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]}},
{{"bufferView":1,"componentType":5126,"count":1,"type":"MAT4"}}]}}"#,
        len = bin.len(),
    );
    assert!(CreatureAsset::from_glb(&glb(&json, &bin)).is_err());
}

#[test]
fn a_creature_without_a_skin_is_refused() {
    let error = CreatureAsset::from_glb(&hand_made(false)).unwrap_err();
    assert!(error.contains("no skin"), "{error}");
}

#[test]
fn material_names_map_to_kinds() {
    assert_eq!(MaterialKind::from_name("M_film"), MaterialKind::Film);
    assert_eq!(
        MaterialKind::from_name("M_eye_R"),
        MaterialKind::Eye(Some(Side::Right))
    );
    assert_eq!(MaterialKind::from_name("M_eye"), MaterialKind::Eye(None));
    assert_eq!(
        MaterialKind::from_name("M_body.001"),
        MaterialKind::Other("M_body.001".into())
    );
}

/// docs/creature.md: every bone and its parent, in no particular order.
const BONES: [(&str, Option<&str>); 31] = [
    ("root", None),
    ("cog", Some("root")),
    ("belly_bar", Some("cog")),
    ("pillar_L", Some("cog")),
    ("pillar_R", Some("cog")),
    ("hole", Some("cog")),
    ("film_center", Some("hole")),
    ("crown", Some("cog")),
    ("cheek_L", Some("crown")),
    ("cheek_R", Some("crown")),
    ("eye_L", Some("crown")),
    ("eye_R", Some("crown")),
    ("antenna_01", Some("crown")),
    ("antenna_02", Some("antenna_01")),
    ("antenna_03", Some("antenna_02")),
    ("antenna_04", Some("antenna_03")),
    ("antenna_loop", Some("antenna_04")),
    ("arm_L_01", Some("pillar_L")),
    ("hand_L", Some("arm_L_01")),
    ("arm_R_01", Some("pillar_R")),
    ("hand_R", Some("arm_R_01")),
    ("leg_L", Some("cog")),
    ("foot_L", Some("leg_L")),
    ("leg_R", Some("cog")),
    ("foot_R", Some("leg_R")),
    ("ctrl_gaze", Some("root")),
    ("ctrl_lid_L", Some("root")),
    ("ctrl_lid_R", Some("root")),
    ("ctrl_mouth", Some("root")),
    ("ctrl_fx", Some("root")),
    ("ctrl_film", Some("root")),
];
/// docs/creature.md: each socket, the bone it hangs from, where it is at rest in
/// glTF space (Blender's (x, y, z) is glTF's (x, z, -y)) and, for a contact,
/// the way its +Y points.
const SOCKETS: [(&str, &str, Vec3, Option<Vec3>); 9] = [
    ("socket_mouth", "crown", Vec3::new(0.0, 0.518, 0.16), None),
    (
        "socket_hand_L",
        "hand_L",
        Vec3::new(0.372, 0.25, 0.01),
        None,
    ),
    (
        "socket_hand_R",
        "hand_R",
        Vec3::new(-0.372, 0.25, 0.01),
        None,
    ),
    ("socket_grab", "hole", Vec3::new(0.0, 0.432, 0.0), None),
    (
        "socket_cling_L",
        "pillar_L",
        Vec3::new(0.316, 0.26, 0.0),
        Some(Vec3::new(1.0, 0.0, 0.0)),
    ),
    (
        "socket_cling_R",
        "pillar_R",
        Vec3::new(-0.316, 0.26, 0.0),
        Some(Vec3::new(-1.0, 0.0, 0.0)),
    ),
    (
        "socket_cling_top",
        "antenna_loop",
        Vec3::new(0.0, 0.948, 0.0),
        Some(Vec3::new(0.0, 1.0, 0.0)),
    ),
    (
        "socket_bubble",
        "film_center",
        Vec3::new(0.0, 0.31, 0.0),
        None,
    ),
    ("socket_chat", "crown", Vec3::new(0.0, 1.06, 0.0), None),
];
/// docs/creature.md: each clip and its frames at 30 fps.
const CLIPS: [(&str, u32); 30] = [
    ("idle_breathe", 90),
    ("idle_lookaround", 72),
    ("walk_waddle", 24),
    ("roll_loop", 16),
    ("dizzy", 45),
    ("sleep_enter", 60),
    ("sleep_loop", 120),
    ("sleepy_yawn", 60),
    ("pet_loop", 40),
    ("grabbed_kick", 30),
    ("grabbed_dangle", 60),
    ("fall_tumble", 20),
    ("land_bounce", 24),
    ("cling_wall_loop", 60),
    ("wall_hop_down", 24),
    ("hang_top_loop", 60),
    ("hang_snap_drop", 30),
    ("chase_hoop_jump", 36),
    ("eat_berry", 84),
    ("play_marble", 120),
    ("suds_hiccup", 48),
    ("think_loop", 90),
    ("proud_bubble", 54),
    ("sad_droop", 45),
    ("nudge_knock", 30),
    ("surprised_pop", 24),
    ("dance_loop", 240),
    ("quiet_call_loop", 120),
    ("focus_loop", 180),
    ("recolor_wash", 48),
];

/// The acceptance test of the asset track's build: runs on
/// assets/creatures/jelly/jelly.glb once it exists, and passes before.
#[test]
fn the_built_creature_follows_its_reference() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(DEV_PATH);
    if !path.is_file() {
        eprintln!("{} not built yet: skipped", path.display());
        return;
    }
    let asset = CreatureAsset::load(&path).unwrap();
    let skeleton = &asset.skeleton;
    for (bone, parent) in BONES {
        let joint = skeleton.find(bone).unwrap_or_else(|| panic!("bone {bone}"));
        let found = skeleton.joints[joint]
            .parent
            .map(|p| skeleton.joints[p].name.as_str());
        assert_eq!(found, parent, "{bone}'s parent");
    }
    assert_eq!(skeleton.joints.len(), BONES.len(), "no other bones");
    assert_eq!(
        skeleton.skin_joints,
        BONES.len(),
        "every bone in the skin (export_def_bones=False)"
    );
    let world = Pose::rest(skeleton).world(skeleton);
    for (name, bone, at, normal) in SOCKETS {
        let socket = asset
            .socket(name)
            .unwrap_or_else(|| panic!("socket {name}"));
        assert_eq!(skeleton.joints[socket.joint].name, bone, "{name}'s bone");
        // The empty itself, not its bone's tail.
        let found = socket_position(&world, socket);
        assert!((found - at).length() < 1e-3, "{name} at {found}, not {at}");
        if let Some(normal) = normal {
            let up = socket_matrix(&world, socket)
                .transform_vector3(Vec3::Y)
                .normalize_or_zero();
            assert!(up.dot(normal) > 0.999, "{name}'s +Y is {up}, not {normal}");
        }
    }
    for (name, frames) in CLIPS {
        let clip = asset.clip(name).unwrap_or_else(|| panic!("clip {name}"));
        let expected = frames as f32 / FPS;
        assert!(
            (clip.duration - expected).abs() <= 1.0 / FPS,
            "{name}: {}",
            clip.duration
        );
    }
    let materials: Vec<&MaterialKind> = asset.primitives.iter().map(|p| &p.material).collect();
    for kind in [
        MaterialKind::Body,
        MaterialKind::Feet,
        MaterialKind::AntennaLoop,
        MaterialKind::Eye(Some(Side::Left)),
        MaterialKind::Eye(Some(Side::Right)),
        MaterialKind::Film,
    ] {
        assert!(materials.contains(&&kind), "material {kind:?}");
    }
    let body = asset
        .primitives
        .iter()
        .find(|p| p.material == MaterialKind::Body)
        .unwrap();
    assert!(
        !body.uv1.is_empty() && !body.colors.is_empty(),
        "body UV1 and COLOR_0"
    );
    let top = asset
        .primitives
        .iter()
        .flat_map(|p| p.positions.iter())
        .fold(f32::MIN, |top, p| top.max(p.y));
    assert!(
        (top - 1.0).abs() <= 0.01,
        "1 m tall, antenna loop included: {top}"
    );
}
