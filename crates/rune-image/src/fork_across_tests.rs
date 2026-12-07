use std::sync::Arc;

use crate::{Image, ImageCache};

fn png(width: u32, height: u32) -> Vec<u8> {
    let source = image::RgbaImage::from_fn(width, height, |x, y| image::Rgba([(x % 251) as u8, (y % 241) as u8, ((x ^ y) % 239) as u8, 255]));
    let mut encoded = std::io::Cursor::new(Vec::new());
    source.write_to(&mut encoded, image::ImageFormat::Png).unwrap();
    encoded.into_inner()
}

fn clip(width: u32, height: u32, colors: &[[u8; 3]]) -> Vec<u8> {
    let mut encoded = Vec::new();
    {
        let mut encoder = image::codecs::gif::GifEncoder::new(&mut encoded);
        let frames = colors.iter().map(|[r, g, b]| {
            let still = image::RgbaImage::from_pixel(width, height, image::Rgba([*r, *g, *b, 255]));
            image::Frame::from_parts(still, 0, 0, image::Delay::from_numer_denom_ms(100, 1))
        });
        encoder.encode_frames(frames).unwrap();
    }
    encoded
}

fn held(image: &Image) -> usize {
    image.decoded().unwrap().unwrap().mips.iter().map(|m| m.pixels.len()).sum()
}

fn top(image: &Image) -> [u32; 2] {
    let mip = &image.decoded().unwrap().unwrap().mips[0];
    [mip.width, mip.height]
}

#[test]
fn a_wide_image_asked_across_keeps_the_level_as_wide_as_it_draws_not_as_tall() {
    let cache = ImageCache::new(Arc::new(|| {}));
    let bytes = png(5120, 2880);
    let screenshot = cache.load_across(bytes.clone(), 760.0, 2.0);
    let square = cache.load_mime(bytes, "image/png", 760.0, 2.0);
    assert_eq!((screenshot.wait(), square.wait()), (Ok([5120, 2880]), Ok([5120, 2880])));
    assert_eq!(top(&screenshot), [2560, 1440], "the smallest level at least 1520 pixels across");
    assert_eq!(top(&square), [5120, 2880], "a 1520 pixel square needs the whole height");
    assert!(held(&screenshot) < 2560 * 1440 * 4 * 2, "{} bytes held", held(&screenshot));
    assert_eq!(screenshot.pixels().sharpest(), Some((2560, 1440)));
    assert_eq!(square.pixels().sharpest(), Some((5120, 2880)));

    let tall = cache.load_across(png(1000, 4000), 200.0, 2.0);
    assert_eq!(tall.wait(), Ok([1000, 4000]));
    assert_eq!(top(&tall), [500, 2000], "a tall image is kept by its width too");
}

#[test]
fn a_clip_asked_across_still_holds_its_first_frame_alone_and_never_plays() {
    let cache = ImageCache::new(Arc::new(|| {}));
    let bytes = clip(64, 32, &[[220, 0, 0], [0, 220, 0], [0, 0, 220]]);
    let playing = cache.load_across(bytes.clone(), 32.0, 2.0);
    let still = cache.load_across_still(bytes, 32.0, 2.0);
    assert_eq!((playing.wait(), still.wait()), (Ok([64, 32]), Ok([64, 32])));
    assert!(playing.is_animated(), "load_across decodes every frame");
    assert!(!still.is_animated(), "load_across_still decodes the first frame only");
    assert!(still.decoded_bytes() * 2 < playing.decoded_bytes(), "{} bytes held, {} playing", still.decoded_bytes(), playing.decoded_bytes());
    let first = &still.decoded().unwrap().unwrap().mips[0].pixels[..4];
    assert!(first[0] > 0 && first[1] == 0 && first[2] == 0, "the first frame's red: {first:?}");
}
