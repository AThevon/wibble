//! What the example reels share about time: how many frames a second they
//! render and encode (`--fps`), and scripts written in thirtieths of a
//! second played at another rate.

/// Frames a second of a reel when `--fps` is not given.
pub const DEFAULT_FPS: u32 = 30;

/// The most frames a second a reel is made at.
const MOST_FPS: u32 = 240;

/// The value of `--fps`: a whole number of frames a second (30 by default,
/// 60 for the website's reels).
pub fn fps_option(value: Option<&str>) -> Result<u32, String> {
    let Some(value) = value else {
        return Err("--fps needs a number of frames a second (30, 60)".into());
    };
    match value.trim().parse::<u32>() {
        Ok(fps) if (1..=MOST_FPS).contains(&fps) => Ok(fps),
        _ => Err(format!(
            "--fps {value}: a whole number of frames a second, 1 to {MOST_FPS}"
        )),
    }
}

/// `ffmpeg`'s input rate for raw frames rendered at `fps`: the MP4 is
/// encoded at that rate, one picture a frame.
pub fn input_rate(fps: u32) -> [String; 2] {
    ["-r".into(), fps.to_string()]
}

/// Whether frame `index` of a reel at `fps` is the first of its thirtieth
/// of a second: an event scripted once every thirtieth (so many characters
/// of a reply "this tick") happens on these frames only, as often at 60
/// frames a second as at 30.
pub fn starts_a_thirtieth(index: usize, fps: u32) -> bool {
    let fps = fps.max(1) as usize;
    fps <= 30 || (index * 30) % fps < 30
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fps_option_is_a_whole_number() {
        assert_eq!(fps_option(Some("60")), Ok(60));
        assert_eq!(fps_option(Some(" 30 ")), Ok(30));
        assert_eq!(fps_option(Some("50")), Ok(50));
        for junk in ["", "fast", "59.94", "0", "-30", "1000"] {
            assert!(fps_option(Some(junk)).is_err(), "{junk:?}");
        }
        assert!(fps_option(None).is_err());
        assert_eq!(DEFAULT_FPS, 30);
    }

    #[test]
    fn the_encoder_takes_the_frames_at_the_rate_they_were_rendered() {
        assert_eq!(input_rate(30), ["-r", "30"]);
        assert_eq!(input_rate(60), ["-r", "60"]);
    }

    #[test]
    fn a_thirtieth_starts_as_often_at_any_rate() {
        // Over two seconds: 60 of them, whatever the frames a second.
        for fps in [30, 60, 90, 120] {
            let starts = (0..2 * fps as usize)
                .filter(|index| starts_a_thirtieth(*index, fps))
                .count();
            assert_eq!(starts, 60, "{fps} fps");
        }
        // At 60 they are the even frames: the same moments as at 30.
        assert!(starts_a_thirtieth(0, 60) && !starts_a_thirtieth(1, 60));
        assert!(starts_a_thirtieth(74, 60) && !starts_a_thirtieth(75, 60));
        // At 30 and under, every frame.
        assert!((0..50).all(|index| starts_a_thirtieth(index, 30)));
        assert!((0..50).all(|index| starts_a_thirtieth(index, 25)));
    }
}
