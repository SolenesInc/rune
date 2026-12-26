//! An isolated element capture holds the video and external surfaces in it, at the frame each shows.
use rune::native_surface::{ByteFrame, ColorInfo, Format, SurfaceDraw};
use rune::render::subtree_readback::SubtreeReadbackQueue;
use rune::render::{Gpu, OFFSCREEN_FORMAT, Offscreen, Renderer};
use rune::{Color, Cx, El, Env, NativeSurface, Pixels, Runtime, SurfaceFit, col, el};

const BLUE: [u8; 4] = [0, 0, 255, 255];
const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const SIZE: (u32, u32) = (64, 96);

fn film() -> NativeSurface {
    let film = NativeSurface::new();
    let frame = ByteFrame {
        width: 16,
        height: 16,
        format: Format::Bgra,
        color: ColorInfo::default(),
        planes: [[255, 0, 0, 255].repeat(16 * 16), vec![]],
    };
    film.push_bytes(frame, 1).unwrap();
    film
}

fn solid(r: f32, g: f32) -> Color {
    Color { r, g, b: 0.0, a: 1.0 }
}

/// A card that shows the film, with a red control over the film's corner, over a row of green cells.
fn view(film: &NativeSurface, _: &mut Cx<NativeSurface>) -> El {
    let control = el().size(8.0, 8.0).fill(solid(1.0, 0.0));
    let shown = el().size(64.0, 64.0).native_surface(film, SurfaceFit::Fill).child(control);
    let cells = (0..4).map(|_| el().size(64.0, 8.0).fill(solid(0.0, 1.0)));
    col()
        .size(64.0, 96.0)
        .fill(Color::BLACK)
        .child(col().key("card").size(64.0, 64.0).child(shown))
        .child(col().key("row").size(64.0, 32.0).children(cells))
}

fn window() -> Option<(Gpu, Renderer, Runtime<NativeSurface>)> {
    let gpu = Gpu::test_headless()?;
    let mut rt = Runtime::new(film(), view, (SIZE.0 as f32, SIZE.1 as f32), Env::new(true, 1.0));
    rt.frame(0.0);
    let renderer = Renderer::new(&gpu.device, OFFSCREEN_FORMAT);
    Some((gpu, renderer, rt))
}

fn draw(gpu: &Gpu, renderer: &mut Renderer, rt: &mut Runtime<NativeSurface>) -> Vec<u8> {
    let target = Offscreen::new(&gpu.device, SIZE.0, SIZE.1);
    renderer.render_runtime_to_offscreen(&gpu.device, &gpu.queue, &target, rt);
    target.read(&gpu.device)
}

fn at(rgba: &[u8], width: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * width + x) * 4) as usize;
    rgba[i..i + 4].try_into().unwrap()
}

fn assert_shows_the_card(pixels: &Pixels) {
    let (width, height, rgba) = pixels.to_rgba().unwrap();
    assert_eq!((width, height), (64, 64));
    assert_eq!(at(&rgba, width, 40, 40), BLUE, "the film's frame");
    assert_eq!(at(&rgba, width, 60, 2), BLUE, "the film up to the card's edge");
    assert_eq!(at(&rgba, width, 4, 4), RED, "the control over the film");
}

#[test]
fn a_captured_element_shows_the_film_in_it_under_its_controls() {
    let Some((gpu, mut renderer, mut rt)) = window() else { return };
    let first = renderer.capture_subtree_pixels(&gpu.device, &gpu.queue, &mut rt, "card").unwrap();
    assert_shows_the_card(&first);

    let drawn = draw(&gpu, &mut renderer, &mut rt);
    let again = renderer.capture_subtree_pixels(&gpu.device, &gpu.queue, &mut rt, "card").unwrap();
    assert_shows_the_card(&again);
    assert_eq!(draw(&gpu, &mut renderer, &mut rt), drawn, "the window draws as before the capture");
}

#[test]
fn a_capture_shows_the_film_while_the_window_s_own_pipelines_still_compile() {
    let Some((gpu, mut renderer, mut rt)) = window() else { return };
    let drawn = SurfaceDraw::new(film(), [0.0, 0.0, 64.0, 64.0]);
    renderer.build_surfaces(&gpu.device, std::slice::from_ref(&drawn), || {});
    let shown = renderer.capture_subtree_pixels(&gpu.device, &gpu.queue, &mut rt, "card").unwrap();
    assert_shows_the_card(&shown);
}

#[test]
fn a_captured_element_without_a_film_shows_none_of_the_window_s() {
    let Some((gpu, mut renderer, mut rt)) = window() else { return };
    draw(&gpu, &mut renderer, &mut rt);
    let row = renderer.capture_subtree_pixels(&gpu.device, &gpu.queue, &mut rt, "row").unwrap();
    let (width, _, rgba) = row.to_rgba().unwrap();
    assert!((0..32).all(|y| (0..64).all(|x| at(&rgba, width, x, y) == GREEN)));
}

#[test]
fn a_capture_that_a_live_window_reads_back_later_shows_the_film() {
    let Some((gpu, mut renderer, mut rt)) = window() else { return };
    draw(&gpu, &mut renderer, &mut rt);
    let core = rt.core_mut();
    let capture = core.prepare_subtree_capture("card").unwrap();
    let mut queue = SubtreeReadbackQueue::default();
    let (images, atlas) = (&mut core.images, &mut core.text.atlas);
    let failed = queue.submit(&gpu, &mut renderer, images, atlas, &[(7, capture)], || {});
    assert!(failed.is_empty());
    let (id, pixels) = loop {
        if let Some(done) = queue.poll(Some(&gpu.device), false).pop() {
            break done;
        }
    };
    assert_eq!(id, 7);
    assert_shows_the_card(&pixels.unwrap());
}
