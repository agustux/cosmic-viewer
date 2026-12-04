// SPDX-License-Identifier: GPL-3.0-only

use crate::loader::{MAX_TEX, fast_resize_rgba};
use cosmic::widget::image::Handle;
use image::{
    AnimationDecoder, Frame, Frames,
    codecs::{gif::GifDecoder, webp::WebPDecoder},
};
use std::{
    fs::File,
    io::BufReader,
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, SyncSender, sync_channel},
    thread,
    time::Duration,
};

// Browsers also slow down frames with a missing or near-zero delay.
const MIN_DELAY: Duration = Duration::from_millis(20);
const DEFAULT_DELAY: Duration = Duration::from_millis(100);

#[derive(Debug)]
pub struct AnimationFrame {
    pub handle: Handle,
    pub delay: Duration,
}

#[must_use]
pub fn load_animation(path: PathBuf) -> Receiver<AnimationFrame> {
    let (tx, rx) = sync_channel(1);

    thread::spawn(move || load_animation_sync(&path, &tx));

    rx
}

/// True when the file is a GIF or WebP with more than one frame.
#[must_use]
pub fn is_animated(path: &Path) -> bool {
    decode_frames(path).is_some_and(|mut frames| matches!(frames.nth(1), Some(Ok(_))))
}

fn load_animation_sync(path: &Path, tx: &SyncSender<AnimationFrame>) -> Option<()> {
    loop {
        let mut frames = decode_frames(path)?.map_while(Result::ok);
        let first = frames.next()?;
        let second = frames.next()?;

        for frame in [first, second].into_iter().chain(frames) {
            tx.send(display_frame(frame)?).ok()?;
        }
    }
}

fn decode_frames(path: &Path) -> Option<Frames<'static>> {
    let extension = path.extension()?.to_str()?.to_lowercase();

    match extension.as_str() {
        "gif" => {
            let reader = BufReader::new(File::open(path).ok()?);
            Some(GifDecoder::new(reader).ok()?.into_frames())
        }
        "webp" => {
            let reader = BufReader::new(File::open(path).ok()?);
            let decoder = WebPDecoder::new(reader).ok()?;
            decoder.has_animation().then(|| decoder.into_frames())
        }
        _ => None,
    }
}

fn display_frame(frame: Frame) -> Option<AnimationFrame> {
    let delay = Duration::from(frame.delay());
    let delay = if delay < MIN_DELAY {
        DEFAULT_DELAY
    } else {
        delay
    };

    let rgba = frame.into_buffer();
    let (width, height) = rgba.dimensions();
    let (width, height, pixels) = if width > MAX_TEX || height > MAX_TEX {
        fast_resize_rgba(rgba.as_raw(), width, height, MAX_TEX).ok()?
    } else {
        (width, height, rgba.into_raw())
    };

    Some(AnimationFrame {
        handle: Handle::from_rgba(width, height, pixels),
        delay,
    })
}
