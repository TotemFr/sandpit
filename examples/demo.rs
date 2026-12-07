use std::fs::File;

use sandpit::{Element, World};

const WIDTH: usize = 320;
const HEIGHT: usize = 200;
const SCALE: usize = 2;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "demo.gif".into());
    let mut world = World::new(WIDTH, HEIGHT, 7);
    build_scene(&mut world);

    let mut encoder = gif::Encoder::new(
        File::create(&path)?,
        (WIDTH * SCALE) as u16,
        (HEIGHT * SCALE) as u16,
        &[],
    )?;
    encoder.set_repeat(gif::Repeat::Infinite)?;

    let mut previous = vec![0; WIDTH * HEIGHT * 4];
    for tick in 0..900 {
        pour(&mut world, tick);
        world.step();
        if tick % 3 != 0 {
            continue;
        }
        let pixels = world.render();
        let mut changed = pixels.to_vec();
        let (new_pixels, _) = changed.as_chunks_mut::<4>();
        for (new, old) in new_pixels.iter_mut().zip(previous.as_chunks::<4>().0) {
            if new == old {
                new[3] = 0;
            }
        }
        previous.copy_from_slice(pixels);

        let mut frame = gif::Frame::from_rgba_speed(
            (WIDTH * SCALE) as u16,
            (HEIGHT * SCALE) as u16,
            &mut upscale(&changed),
            10,
        );
        frame.delay = 5;
        encoder.write_frame(&frame)?;
    }
    println!("wrote {path}");
    Ok(())
}

fn build_scene(world: &mut World) {
    let stone = Element::Stone;
    world.paint_line((0, 150), (70, 185), 3, stone);
    world.paint_line((70, 185), (140, 185), 3, stone);
    world.paint_line((140, 185), (150, 140), 3, stone);
    world.paint_line((190, 199), (319, 199), 3, stone);
    world.paint_line((60, 95), (110, 105), 2, stone);
    world.paint_line((150, 140), (175, 140), 2, stone);
    world.paint_line((152, 134), (172, 134), 2, Element::Gunpowder);

    for x in (215..300).step_by(14) {
        world.paint_line((x, 196), (x, 150), 2, Element::Wood);
    }
    world.paint_line((210, 150), (305, 150), 2, Element::Wood);
    world.paint_line((222, 120), (294, 120), 2, Element::Wood);
    world.paint_line((240, 120), (240, 150), 2, Element::Wood);
    world.paint_line((276, 120), (276, 150), 2, Element::Wood);

    world.paint_line((158, 196), (182, 196), 2, Element::Ice);

    for y in 186..197 {
        for x in 305..320 {
            world.set(x, y, Element::Gunpowder);
        }
    }
}

fn pour(world: &mut World, tick: usize) {
    if tick < 260 {
        world.paint(40, 6, 3, Element::Water);
    }
    if (40..320).contains(&tick) {
        world.paint(85, 4, 2, Element::Sand);
    }
    if (300..420).contains(&tick) {
        world.paint(110, 30, 2, Element::Oil);
    }
    if tick == 0 {
        world.paint(90, 181, 2, Element::Plant);
    }
    if (380..400).contains(&tick) {
        world.paint(258, 196, 3, Element::Fire);
    }
    if tick == 700 {
        world.paint(310, 186, 4, Element::Fire);
    }
    if tick == 760 {
        world.paint(176, 134, 3, Element::Fire);
    }
    if (480..640).contains(&tick) {
        world.paint(120, 8, 3, Element::Lava);
    }
}

fn upscale(pixels: &[u8]) -> Vec<u8> {
    let mut scaled = Vec::with_capacity(pixels.len() * SCALE * SCALE);
    for row in pixels.as_chunks::<{ WIDTH * 4 }>().0 {
        let mut line = Vec::with_capacity(row.len() * SCALE);
        for pixel in row.as_chunks::<4>().0 {
            for _ in 0..SCALE {
                line.extend_from_slice(pixel);
            }
        }
        for _ in 0..SCALE {
            scaled.extend_from_slice(&line);
        }
    }
    scaled
}
