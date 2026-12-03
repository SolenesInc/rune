use super::*;

/// attn's glyph atlases take new glyphs between frames into a texture that earlier frames
/// sampled, through `Queue::write_texture` and `Staging`, while the GPU is idle and while a
/// recorded frame still holds the atlas. Each write shows in the next draw, and every earlier
/// write stays.
#[test]
fn each_write_into_a_texture_the_gpu_sampled_shows_in_the_next_draw() {
    use wgpu::TextureUsages as U;
    const TILE: u32 = 32;
    const COLS: u32 = 8;
    const SIZE: u32 = TILE * COLS;
    let (device, queue) = gpu();
    let harness = SamplerHarness::new(&device);
    let atlas = make_texture(&device, (SIZE, SIZE), U::TEXTURE_BINDING | U::COPY_DST);
    let group = harness.bind(&device, &atlas);
    let target = make_texture(&device, (SIZE, SIZE), U::RENDER_ATTACHMENT | U::COPY_SRC);
    let view = target.create_view(&Default::default());
    let staging = rune_staging::Staging::new(&device, &queue);
    let color = |i: u32| [(i * 37 + 13) as u8, (i * 73 + 59) as u8, 255 - (i * 19) as u8, 255];
    let center = |i: u32| ((((i / COLS) * TILE + TILE / 2) * SIZE + (i % COLS) * TILE + TILE / 2) * 4) as usize;
    for i in 0..COLS * COLS {
        let (x, y) = ((i % COLS) * TILE, (i / COLS) * TILE);
        let tile = fill_rgba(TILE, TILE, color(i));
        let held = (i % 2 == 1).then(|| {
            let mut frame = device.create_command_encoder(&Default::default());
            harness.draw_into(&mut frame, &view, &group, true, None, 1);
            frame
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        if i % 4 < 2 {
            queue.write_texture(
                wgpu::TexelCopyTextureInfo { texture: &atlas, mip_level: 0, origin: wgpu::Origin3d { x, y, z: 0 }, aspect: wgpu::TextureAspect::All },
                &tile,
                wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(TILE * 4), rows_per_image: None },
                wgpu::Extent3d { width: TILE, height: TILE, depth_or_array_layers: 1 },
            );
        } else {
            staging.write_texture_rect(&atlas, x, y, TILE, TILE, &tile);
            staging.flush(&mut encoder);
        }
        harness.draw_into(&mut encoder, &view, &group, true, None, 1);
        queue.submit(held.map(|frame| frame.finish()).into_iter().chain([encoder.finish()]));
        let pixels = read_texture(&device, &queue, &target);
        for j in 0..=i {
            assert_eq!(&pixels[center(j)..center(j) + 4], &color(j), "tile {j} after write {i}");
        }
    }
}
