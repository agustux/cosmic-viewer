// SPDX-License-Identifier: GPL-3.0-only

use image::{Delay, Frame, Rgba, RgbaImage, codecs::gif::GifEncoder};
use std::{fs::File, path::PathBuf, time::Duration};
use viewer_core::{is_animated, load_animation};

fn test_images_dir() -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../test_images"))
}

#[test]
fn load_animated_gif_loops() {
    let tmp = std::env::temp_dir().join("cosmic-viewer-test-animated.gif");
    let mut encoder = GifEncoder::new(File::create(&tmp).unwrap());
    for value in [0, 100, 200] {
        let image = RgbaImage::from_pixel(8, 8, Rgba([value, value, value, 255]));
        let delay = Delay::from_numer_denom_ms(50, 1);
        encoder
            .encode_frame(Frame::from_parts(image, 0, 0, delay))
            .unwrap();
    }
    drop(encoder);

    assert!(is_animated(&tmp));
    let frames: Vec<_> = load_animation(tmp.clone()).iter().take(7).collect();
    let _ = std::fs::remove_file(&tmp);
    assert_eq!(frames.len(), 7);
    assert!(frames.iter().all(|f| f.delay == Duration::from_millis(50)));
}

#[test]
fn load_static_images_has_no_frames() {
    for name in ["test_format.gif", "test_format.webp", "test_format.png"] {
        let path = test_images_dir().join(name);
        assert!(!is_animated(&path), "{name}");
        assert!(load_animation(path).recv().is_err(), "{name}");
    }
}

#[test]
fn load_nonexistent_animation_has_no_frames() {
    let path = test_images_dir().join("no_such_file_at_all.gif");
    assert!(load_animation(path).recv().is_err());
}
