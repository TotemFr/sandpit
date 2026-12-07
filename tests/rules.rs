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
    run(&mut world, 500);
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
