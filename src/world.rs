use crate::element::{Element, Kind};
use crate::rng::Rng;

#[derive(Clone, Copy)]
struct Cell {
    element: Element,
    shade: u8,
    life: u8,
    speed: u8,
    clock: bool,
}

const EMPTY: Cell = Cell {
    element: Element::Empty,
    shade: 0,
    life: 0,
    speed: 0,
    clock: false,
};

const TERMINAL_SPEED: u8 = 28;

const SCENE_VERSION: u8 = 1;

const AROUND: [(i32, i32); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

const ADJACENT: [(i32, i32); 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];

pub struct World {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    pixels: Vec<u8>,
    rng: Rng,
    clock: bool,
    frame: u64,
}

impl World {
    pub fn new(width: usize, height: usize, seed: u64) -> World {
        World {
            width,
            height,
            cells: vec![EMPTY; width * height],
            pixels: vec![255; width * height * 4],
            rng: Rng::new(seed),
            clock: false,
            frame: 0,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn get(&self, x: usize, y: usize) -> Element {
        self.cells[y * self.width + x].element
    }

    pub fn set(&mut self, x: usize, y: usize, element: Element) {
        let cell = self.spawn(element);
        self.cells[y * self.width + x] = cell;
    }

    pub fn count(&self, element: Element) -> usize {
        self.cells.iter().filter(|c| c.element == element).count()
    }

    pub fn particle_count(&self) -> usize {
        self.cells.len() - self.count(Element::Empty)
    }

    pub fn clear(&mut self) {
        self.cells.fill(EMPTY);
    }

    pub fn paint(&mut self, cx: i32, cy: i32, radius: i32, element: Element) {
        let density = match element.kind() {
            Kind::Empty | Kind::Solid => 1.0,
            Kind::Powder | Kind::Liquid | Kind::Gas => 0.5,
        };
        for y in cy - radius..=cy + radius {
            for x in cx - radius..=cx + radius {
                let (dx, dy) = (x - cx, y - cy);
                if dx * dx + dy * dy > radius * radius {
                    continue;
                }
                let Some(i) = self.index(x, y) else { continue };
                if element == Element::Empty {
                    self.cells[i] = EMPTY;
                } else if self.cells[i].element == Element::Empty && self.rng.chance(density) {
                    self.cells[i] = self.spawn(element);
                }
            }
        }
    }

    pub fn paint_line(&mut self, from: (i32, i32), to: (i32, i32), radius: i32, element: Element) {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        let gap = (radius / 2).max(1);
        let steps = (dx.abs().max(dy.abs()) / gap).max(1);
        for step in 0..=steps {
            let x = from.0 + dx * step / steps;
            let y = from.1 + dy * step / steps;
            self.paint(x, y, radius, element);
        }
    }

    pub fn blow(&mut self, cx: i32, cy: i32, radius: i32, dx: i32, dy: i32) {
        let (dx, dy) = (dx.clamp(-4, 4), dy.clamp(-4, 4));
        let (sx, sy) = (dx.signum(), dy.signum());
        for row in 0..=radius * 2 {
            let y = if sy > 0 {
                cy + radius - row
            } else {
                cy - radius + row
            };
            for column in 0..=radius * 2 {
                let x = if sx > 0 {
                    cx + radius - column
                } else {
                    cx - radius + column
                };
                let (ox, oy) = (x - cx, y - cy);
                if ox * ox + oy * oy > radius * radius {
                    continue;
                }
                let Some(i) = self.index(x, y) else { continue };
                let loose = matches!(
                    self.cells[i].element.kind(),
                    Kind::Powder | Kind::Liquid | Kind::Gas
                );
                if !loose {
                    continue;
                }
                let (mut px, mut py) = (x, y);
                for step in 1..=dx.abs().max(dy.abs()) {
                    let nx = if step <= dx.abs() { px + sx } else { px };
                    let ny = if step <= dy.abs() { py + sy } else { py };
                    if self.element_at(nx, ny) != Element::Empty {
                        break;
                    }
                    self.swap(px, py, nx, ny);
                    (px, py) = (nx, ny);
                }
                let j = py as usize * self.width + px as usize;
                self.cells[j].speed = 0;
            }
        }
    }

    pub fn save(&self) -> Vec<u8> {
        let mut scene = vec![SCENE_VERSION];
        scene.extend_from_slice(&(self.width as u16).to_le_bytes());
        scene.extend_from_slice(&(self.height as u16).to_le_bytes());
        for run in self.cells.chunk_by(|a, b| a.element == b.element) {
            for piece in run.chunks(255) {
                scene.extend_from_slice(&[piece.len() as u8, piece[0].element.id()]);
            }
        }
        scene
    }

    pub fn load(&mut self, scene: &[u8]) -> Result<(), &'static str> {
        let [version, w0, w1, h0, h1, runs @ ..] = scene else {
            return Err("scene is too short");
        };
        if *version != SCENE_VERSION {
            return Err("scene is from a different version");
        }
        let (width, height) = (
            u16::from_le_bytes([*w0, *w1]),
            u16::from_le_bytes([*h0, *h1]),
        );
        if (width as usize, height as usize) != (self.width, self.height) {
            return Err("scene has a different size");
        }
        let (runs, []) = runs.as_chunks::<2>() else {
            return Err("scene ends halfway through a run");
        };
        if runs.iter().any(|[_, id]| Element::from_id(*id).is_none()) {
            return Err("scene has an unknown element");
        }
        if runs.iter().map(|[count, _]| *count as usize).sum::<usize>() != self.cells.len() {
            return Err("scene does not fill the grid");
        }
        let mut i = 0;
        for &[count, id] in runs {
            let element = Element::from_id(id).ok_or("scene has an unknown element")?;
            for _ in 0..count {
                self.cells[i] = self.spawn(element);
                i += 1;
            }
        }
        Ok(())
    }

    pub fn step(&mut self) {
        self.clock = !self.clock;
        // With a fixed sweep the particle on one side always gets first pick of
        // a free cell, so piles and puddles slowly creep in that direction.
        let left_to_right = self.frame.is_multiple_of(2);
        for y in (0..self.height as i32).rev() {
            for i in 0..self.width as i32 {
                let x = if left_to_right {
                    i
                } else {
                    self.width as i32 - 1 - i
                };
                self.update(x, y);
            }
        }
        self.frame += 1;
    }

    pub fn render(&mut self) -> &[u8] {
        for (cell, pixel) in self.cells.iter().zip(self.pixels.as_chunks_mut::<4>().0) {
            pixel[..3].copy_from_slice(&cell.element.color(cell.shade, cell.life));
        }
        &self.pixels
    }

    fn spawn(&mut self, element: Element) -> Cell {
        let (shortest, longest) = element.lifetime();
        Cell {
            element,
            shade: self.rng.next_u32() as u8,
            life: self.rng.between(shortest, longest),
            speed: 0,
            clock: self.clock,
        }
    }

    fn index(&self, x: i32, y: i32) -> Option<usize> {
        let inside = x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height;
        inside.then(|| y as usize * self.width + x as usize)
    }

    fn update(&mut self, x: i32, y: i32) {
        let i = y as usize * self.width + x as usize;
        let cell = self.cells[i];
        if cell.element == Element::Empty || cell.clock == self.clock {
            return;
        }
        self.cells[i].clock = self.clock;
        match cell.element {
            Element::Fire => self.update_fire(x, y),
            Element::Smoke | Element::Steam => self.update_vapour(x, y),
            Element::Lava => self.update_lava(x, y),
            Element::Ice => self.update_ice(x, y),
            Element::Plant => self.update_plant(x, y),
            Element::Acid => self.update_acid(x, y),
            _ => match cell.element.kind() {
                Kind::Powder => self.update_powder(x, y),
                Kind::Liquid => self.update_liquid(x, y),
                Kind::Empty | Kind::Solid | Kind::Gas => {}
            },
        }
    }

    fn update_fire(&mut self, x: i32, y: i32) {
        let i = y as usize * self.width + x as usize;
        for (dx, dy) in ADJACENT {
            if self.element_at(x + dx, y + dy) == Element::Water {
                self.cells[i] = self.spawn(Element::Smoke);
                return;
            }
        }
        for (dx, dy) in AROUND {
            let fuel = self.element_at(x + dx, y + dy);
            if fuel.flammability() > 0.0 && self.rng.chance(fuel.flammability()) {
                self.ignite(x + dx, y + dy);
            }
        }
        if self.cells[i].element != Element::Fire {
            return;
        }
        self.cells[i].shade = self.rng.next_u32() as u8;
        if self.cells[i].life == 0 {
            self.cells[i] = if self.rng.chance(0.4) {
                self.spawn(Element::Smoke)
            } else {
                EMPTY
            };
            return;
        }
        self.cells[i].life -= 1;
        if self.cells[i].life > 10 && self.rng.chance(0.25) {
            let tx = x + self.rng.sign();
            if let Some(j) = self.index(tx, y - 1)
                && self.cells[j].element == Element::Empty
            {
                self.cells[j] = self.spawn(Element::Fire);
                self.cells[j].life = self.rng.between(2, 8);
            }
        }
    }

    fn update_lava(&mut self, x: i32, y: i32) {
        let i = y as usize * self.width + x as usize;
        let glow = self.cells[i].shade as i32 + self.rng.below(41) as i32 - 20;
        self.cells[i].shade = glow.clamp(0, 255) as u8;
        for (dx, dy) in ADJACENT {
            let neighbour = self.element_at(x + dx, y + dy);
            if neighbour == Element::Water {
                self.cells[i] = self.spawn(Element::Stone);
                self.replace(x + dx, y + dy, Element::Steam);
                return;
            }
            if neighbour.flammability() > 0.0 && self.rng.chance(neighbour.flammability() * 2.0) {
                self.ignite(x + dx, y + dy);
            }
        }
        if !self.fall(x, y) && !self.slide(x, y) && self.rng.chance(0.5) {
            self.flow(x, y);
        }
    }

    fn update_ice(&mut self, x: i32, y: i32) {
        for (dx, dy) in ADJACENT {
            match self.element_at(x + dx, y + dy) {
                Element::Fire | Element::Lava if self.rng.chance(0.08) => {
                    self.replace(x, y, Element::Water);
                    return;
                }
                Element::Water if self.rng.chance(0.004) => {
                    self.replace(x + dx, y + dy, Element::Ice);
                }
                _ => {}
            }
        }
    }

    fn update_plant(&mut self, x: i32, y: i32) {
        let (dx, dy) = AROUND[self.rng.below(8) as usize];
        if self.element_at(x + dx, y + dy) == Element::Water && self.rng.chance(0.03) {
            self.replace(x + dx, y + dy, Element::Plant);
        }
    }

    fn update_acid(&mut self, x: i32, y: i32) {
        let (dx, dy) = ADJACENT[self.rng.below(4) as usize];
        if self.element_at(x + dx, y + dy).dissolves_in_acid() && self.rng.chance(0.2) {
            if self.rng.chance(0.3) {
                self.replace(x + dx, y + dy, Element::Smoke);
            } else {
                self.replace(x + dx, y + dy, Element::Empty);
            }
            if self.rng.chance(0.5) {
                self.replace(x, y, Element::Empty);
            }
            return;
        }
        self.update_liquid(x, y);
    }

    fn replace(&mut self, x: i32, y: i32, element: Element) {
        let i = y as usize * self.width + x as usize;
        self.cells[i] = self.spawn(element);
    }

    fn ignite(&mut self, x: i32, y: i32) {
        let i = y as usize * self.width + x as usize;
        if self.cells[i].element == Element::Gunpowder {
            self.explode(x, y);
            return;
        }
        let (shortest, longest) = self.cells[i].element.burn_time();
        self.cells[i] = self.spawn(Element::Fire);
        self.cells[i].life = self.rng.between(shortest, longest);
    }

    fn explode(&mut self, cx: i32, cy: i32) {
        let radius = 9;
        for y in cy - radius..=cy + radius {
            for x in cx - radius..=cx + radius {
                let (dx, dy) = (x - cx, y - cy);
                let Some(i) = self.index(x, y) else { continue };
                if dx * dx + dy * dy > radius * radius {
                    continue;
                }
                let element = self.cells[i].element;
                match element {
                    Element::Stone | Element::Lava => continue,
                    Element::Gunpowder if (dx, dy) != (0, 0) => continue,
                    Element::Sand | Element::Water | Element::Oil | Element::Acid => {
                        if let Some(j) = self.index(cx + dx * 2, cy + dy * 2 - radius / 2)
                            && self.cells[j].element == Element::Empty
                        {
                            self.cells[j] = self.cells[i];
                        }
                    }
                    _ => {}
                }
                let debris = match element {
                    Element::Water | Element::Ice => Element::Steam,
                    _ if self.rng.chance(0.7) => Element::Fire,
                    _ => Element::Smoke,
                };
                self.cells[i] = self.spawn(debris);
                if debris == Element::Fire {
                    self.cells[i].life = self.rng.between(4, 14);
                }
            }
        }
    }

    fn update_vapour(&mut self, x: i32, y: i32) {
        let i = y as usize * self.width + x as usize;
        if self.cells[i].life == 0 {
            self.cells[i] = match self.cells[i].element {
                Element::Steam => self.spawn(Element::Water),
                _ => EMPTY,
            };
            return;
        }
        self.cells[i].life -= 1;
        self.rise(x, y);
    }

    fn rise(&mut self, x: i32, y: i32) {
        if self.rng.chance(0.3) {
            return;
        }
        let drift = self.rng.below(3) as i32 - 1;
        for (dx, dy) in [(drift, -1), (0, -1), (self.rng.sign(), 0)] {
            if self.float(x, y, x + dx, y + dy) {
                return;
            }
        }
    }

    fn float(&mut self, x: i32, y: i32, tx: i32, ty: i32) -> bool {
        let i = y as usize * self.width + x as usize;
        let Some(j) = self.index(tx, ty) else {
            return false;
        };
        let (mover, target) = (self.cells[i].element, self.cells[j].element);
        if target.is_fluid() && target != Element::Fire && mover.density() < target.density() {
            self.cells.swap(i, j);
            true
        } else {
            false
        }
    }

    fn update_powder(&mut self, x: i32, y: i32) {
        if !self.fall(x, y) {
            self.slide(x, y);
        }
    }

    fn update_liquid(&mut self, x: i32, y: i32) {
        if !self.fall(x, y) && !self.slide(x, y) {
            self.flow(x, y);
        }
    }

    fn slide(&mut self, x: i32, y: i32) -> bool {
        let dir = self.rng.sign();
        self.sink(x, y, x + dir, y + 1) || self.sink(x, y, x - dir, y + 1)
    }

    fn flow(&mut self, x: i32, y: i32) {
        let dir = self.rng.sign();
        let spread = self.element_at(x, y).spread();
        for dx in [dir, -dir] {
            let mut reach = 0;
            for step in 1..=spread {
                let tx = x + dx * step;
                if self.element_at(tx, y) != Element::Empty {
                    break;
                }
                reach = step;
                if self.element_at(tx, y + 1) == Element::Empty {
                    break;
                }
            }
            if reach > 0 {
                self.swap(x, y, x + dx * reach, y);
                return;
            }
        }
    }

    fn fall(&mut self, x: i32, y: i32) -> bool {
        let i = y as usize * self.width + x as usize;
        let mut speed = (self.cells[i].speed + 1).min(TERMINAL_SPEED);
        let mut fallen = 0;
        for _ in 0..1 + speed / 4 {
            let below = self.element_at(x, y + fallen + 1);
            if !self.sink(x, y + fallen, x, y + fallen + 1) {
                break;
            }
            fallen += 1;
            if below != Element::Empty {
                speed = speed.min(4);
                break;
            }
        }
        let j = (y + fallen) as usize * self.width + x as usize;
        self.cells[j].speed = if fallen > 0 { speed } else { 0 };
        fallen > 0
    }

    fn element_at(&self, x: i32, y: i32) -> Element {
        self.index(x, y)
            .map_or(Element::Stone, |i| self.cells[i].element)
    }

    fn swap(&mut self, x: i32, y: i32, tx: i32, ty: i32) {
        let i = y as usize * self.width + x as usize;
        let j = ty as usize * self.width + tx as usize;
        self.cells.swap(i, j);
    }

    fn sink(&mut self, x: i32, y: i32, tx: i32, ty: i32) -> bool {
        let i = y as usize * self.width + x as usize;
        let Some(j) = self.index(tx, ty) else {
            return false;
        };
        let (mover, target) = (self.cells[i].element, self.cells[j].element);
        if target.is_fluid() && mover.density() > target.density() {
            self.cells.swap(i, j);
            true
        } else {
            false
        }
    }
}
