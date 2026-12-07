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
