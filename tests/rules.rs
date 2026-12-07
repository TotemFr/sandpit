use sandpit::{Element, World};

fn run(world: &mut World, ticks: usize) {
    for _ in 0..ticks {
        world.step();
    }
}

fn column_height(world: &World, x: usize, element: Element) -> usize {
    (0..world.height())
        .filter(|&y| world.get(x, y) == element)
        .count()
}

#[test]
fn sand_piles_up_into_a_slope() {
    let mut world = World::new(61, 40, 1);
    for _ in 0..300 {
        world.set(30, 0, Element::Sand);
        world.step();
    }
    run(&mut world, 200);

    let peak = column_height(&world, 30, Element::Sand);
    assert!(peak > 5, "pile is only {peak} high");
    for x in 30..45 {
        let (inner, outer) = (
            column_height(&world, x, Element::Sand),
            column_height(&world, x + 1, Element::Sand),
        );
        assert!(outer <= inner, "pile rises again at x = {}", x + 1);
        assert!(inner - outer <= 2, "slope at x = {x} is a cliff");
    }
}

#[test]
fn sand_rests_on_stone() {
    let mut world = World::new(10, 10, 1);
    for x in 0..10 {
        world.set(x, 6, Element::Stone);
    }
    world.set(4, 0, Element::Sand);
    run(&mut world, 30);
    assert_eq!(world.get(4, 5), Element::Sand);
    assert_eq!(world.count(Element::Stone), 10);
}

fn fill(
    world: &mut World,
    xs: std::ops::Range<usize>,
    ys: std::ops::Range<usize>,
    element: Element,
) {
    for y in ys {
        for x in xs.clone() {
            world.set(x, y, element);
        }
    }
}

fn surface(world: &World, x: usize) -> usize {
    (0..world.height())
        .find(|&y| world.get(x, y) != Element::Empty)
        .unwrap_or(world.height())
}

#[test]
fn sand_sinks_through_water() {
    let mut world = World::new(20, 30, 2);
    fill(&mut world, 0..20, 15..30, Element::Water);
    fill(&mut world, 5..15, 0..4, Element::Sand);
    run(&mut world, 300);

    assert_eq!(world.count(Element::Sand), 40);
    assert_eq!(world.count(Element::Water), 300);
    for x in 0..20 {
        if let Some(top) = (0..30).find(|&y| world.get(x, y) == Element::Sand) {
            assert!(
                (top..30).all(|y| world.get(x, y) == Element::Sand),
                "water is trapped under sand in column {x}"
            );
        }
    }
    let settled = (20..30)
        .flat_map(|y| (0..20).map(move |x| (x, y)))
        .filter(|&(x, y)| world.get(x, y) == Element::Sand)
        .count();
    assert_eq!(settled, 40, "some sand is still floating");
}

#[test]
fn water_levels_out() {
    let mut world = World::new(40, 30, 3);
    fill(&mut world, 0..8, 0..30, Element::Water);
    run(&mut world, 1000);

    let heights: Vec<usize> = (0..40).map(|x| surface(&world, x)).collect();
    let (low, high) = (heights.iter().min().unwrap(), heights.iter().max().unwrap());
    assert!(high - low <= 1, "surface still uneven: {heights:?}");
}

#[test]
fn oil_floats_on_water() {
    let mut world = World::new(20, 30, 4);
    fill(&mut world, 0..20, 20..30, Element::Oil);
    fill(&mut world, 0..20, 5..15, Element::Water);
    run(&mut world, 600);

    for x in 0..20 {
        let lowest_oil = (0..30).rev().find(|&y| world.get(x, y) == Element::Oil);
        let highest_water = (0..30).find(|&y| world.get(x, y) == Element::Water);
        if let (Some(oil), Some(water)) = (lowest_oil, highest_water) {
            assert!(oil < water, "oil below water in column {x}");
        }
    }
}

#[test]
fn falling_sand_speeds_up() {
    let mut world = World::new(5, 100, 5);
    world.set(2, 0, Element::Sand);
    world.step();
    assert_eq!(world.get(2, 1), Element::Sand, "first tick moves one cell");
    run(&mut world, 19);
    let y = (0..100)
        .find(|&y| world.get(2, y) == Element::Sand)
        .unwrap();
    assert!(y > 40, "after 20 ticks the grain is only at row {y}");
}

#[test]
fn fire_burns_wood_away() {
    let mut world = World::new(30, 30, 6);
    fill(&mut world, 10..20, 15..25, Element::Wood);
    world.set(15, 14, Element::Fire);
    run(&mut world, 100);
    assert!(world.count(Element::Wood) < 100, "wood did not catch");

    run(&mut world, 3000);
    assert_eq!(world.count(Element::Wood), 0);
    assert_eq!(world.count(Element::Fire), 0);
}

#[test]
fn fire_dies_without_fuel() {
    let mut world = World::new(30, 30, 7);
    fill(&mut world, 10..20, 10..20, Element::Fire);
    run(&mut world, 300);
    assert_eq!(world.count(Element::Fire), 0);
    assert_eq!(world.count(Element::Smoke), 0, "smoke should fade too");
}

#[test]
fn water_puts_out_fire() {
    let mut world = World::new(30, 30, 8);
    fill(&mut world, 0..30, 20..30, Element::Wood);
    world.set(15, 19, Element::Fire);
    run(&mut world, 5);
    fill(&mut world, 0..30, 0..8, Element::Water);
    run(&mut world, 400);
    assert_eq!(world.count(Element::Fire), 0);
    assert!(world.count(Element::Wood) > 250, "the fire kept burning");
}

#[test]
fn lava_and_water_make_stone_and_steam() {
    let mut world = World::new(20, 30, 9);
    fill(&mut world, 0..20, 20..30, Element::Water);
    fill(&mut world, 5..15, 10..14, Element::Lava);
    run(&mut world, 40);
    assert!(world.count(Element::Stone) > 0);
    assert!(world.count(Element::Steam) > 0);
    assert!(world.count(Element::Lava) < 40);
}

#[test]
fn steam_condenses_back_into_water() {
    let mut world = World::new(20, 20, 10);
    fill(&mut world, 0..20, 15..20, Element::Steam);
    run(&mut world, 600);
    assert_eq!(world.count(Element::Steam), 0);
    assert_eq!(world.count(Element::Water), 100);
}

#[test]
fn ice_freezes_water_and_melts_next_to_lava() {
    let mut world = World::new(20, 20, 11);
    fill(&mut world, 0..20, 10..20, Element::Water);
    world.set(10, 15, Element::Ice);
    run(&mut world, 2000);
    assert!(world.count(Element::Ice) > 20, "the ice barely spread");

    let mut world = World::new(20, 20, 12);
    fill(&mut world, 0..20, 19..20, Element::Ice);
    fill(&mut world, 0..20, 17..19, Element::Lava);
    run(&mut world, 30);
    assert!(world.count(Element::Ice) < 20, "the ice never melted");
}

#[test]
fn plant_grows_into_water() {
    let mut world = World::new(20, 20, 13);
    fill(&mut world, 0..20, 10..20, Element::Water);
    world.set(10, 19, Element::Plant);
    run(&mut world, 1500);
    assert!(world.count(Element::Plant) > 50);
}

#[test]
fn acid_eats_wood_and_is_used_up() {
    let mut world = World::new(20, 30, 14);
    fill(&mut world, 0..20, 20..30, Element::Wood);
    fill(&mut world, 5..15, 0..3, Element::Acid);
    run(&mut world, 1000);
    assert!(world.count(Element::Wood) < 200, "acid left the wood alone");
    assert!(world.count(Element::Acid) < 30, "acid was never used up");
}

#[test]
fn acid_cannot_eat_stone() {
    let mut world = World::new(20, 20, 15);
    fill(&mut world, 0..20, 15..20, Element::Stone);
    fill(&mut world, 0..20, 10..15, Element::Acid);
    run(&mut world, 500);
    assert_eq!(world.count(Element::Stone), 100);
    assert_eq!(world.count(Element::Acid), 100);
}

#[test]
fn nothing_leaves_the_grid() {
    let mut world = World::new(32, 24, 16);
    let mix = [Element::Sand, Element::Water, Element::Oil, Element::Empty];
    for y in 0..24 {
        for x in 0..32 {
            world.set(x, y, mix[(x * 7 + y * 3) % 4]);
        }
    }
    let before = mix.map(|element| world.count(element));
    run(&mut world, 2000);
    let after = mix.map(|element| world.count(element));
    assert_eq!(before, after);
}

#[test]
fn rising_steam_moves_at_most_one_row_per_tick() {
    let mut world = World::new(10, 40, 17);
    world.set(5, 39, Element::Steam);
    for tick in 1..30 {
        world.step();
        let row = (0..40).find(|&y| (0..10).any(|x| world.get(x, y) == Element::Steam));
        assert!(
            row.unwrap() >= 39 - tick,
            "steam jumped ahead on tick {tick}"
        );
    }
}

#[test]
fn same_seed_gives_same_result() {
    let scene = |seed| {
        let mut world = World::new(48, 32, seed);
        for tick in 0..400 {
            let element = [Element::Sand, Element::Water, Element::Fire, Element::Oil][tick / 100];
            world.paint(24, 2, 3, element);
            world.step();
        }
        world.render().to_vec()
    };
    assert_eq!(scene(42), scene(42));
    assert_ne!(scene(42), scene(43));
}

#[test]
fn gunpowder_explodes_in_a_chain() {
    let mut world = World::new(80, 20, 18);
    fill(&mut world, 0..80, 19..20, Element::Stone);
    fill(&mut world, 5..75, 17..19, Element::Gunpowder);
    world.set(5, 16, Element::Fire);
    run(&mut world, 120);
    assert_eq!(world.count(Element::Gunpowder), 0);
    assert_eq!(world.count(Element::Stone), 80, "the blast broke stone");
}

#[test]
fn explosions_blow_holes_in_wood() {
    let mut world = World::new(40, 40, 19);
    fill(&mut world, 0..40, 20..40, Element::Wood);
    world.set(20, 19, Element::Gunpowder);
    world.set(21, 19, Element::Fire);
    world.step();
    assert!(world.count(Element::Wood) < 800 - 30);
}

#[test]
fn wind_pushes_loose_particles_but_not_stone() {
    let mut world = World::new(40, 20, 20);
    fill(&mut world, 10..14, 5..10, Element::Sand);
    fill(&mut world, 14..16, 5..10, Element::Stone);
    fill(&mut world, 10..14, 12..16, Element::Water);
    world.blow(12, 13, 4, 4, 0);
    world.blow(12, 7, 4, -3, 0);

    assert!((12..16).all(|y| (14..18).any(|x| world.get(x, y) == Element::Water)));
    assert!((5..10).all(|y| world.get(6, y) == Element::Sand || world.get(7, y) == Element::Sand));
    assert_eq!(world.count(Element::Stone), 10);
    assert_eq!(world.count(Element::Sand), 20);
    assert_eq!(world.count(Element::Water), 16);
}

#[test]
fn saved_scenes_load_back_the_same() {
    let mut world = World::new(64, 40, 21);
    fill(&mut world, 0..64, 30..40, Element::Stone);
    fill(&mut world, 5..60, 10..30, Element::Water);
    fill(&mut world, 20..30, 0..10, Element::Gunpowder);
    world.set(3, 3, Element::Lava);
    let scene = world.save();
    assert!(scene.len() < 200, "scene took {} bytes", scene.len());

    let mut copy = World::new(64, 40, 99);
    copy.load(&scene).unwrap();
    for y in 0..40 {
        for x in 0..64 {
            assert_eq!(copy.get(x, y), world.get(x, y), "mismatch at {x},{y}");
        }
    }
}

#[test]
fn broken_scenes_are_rejected() {
    let mut world = World::new(16, 16, 22);
    let scene = world.save();
    assert!(World::new(16, 8, 1).load(&scene).is_err());
    assert!(world.load(&scene[..scene.len() - 1]).is_err());
    assert!(world.load(&[]).is_err());
    let mut unknown = scene.clone();
    *unknown.last_mut().unwrap() = 200;
    assert!(world.load(&unknown).is_err());
}
