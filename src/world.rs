use crate::element::{Element, Kind};
use crate::rng::Rng;

#[derive(Clone, Copy)]
struct Cell {
    element: Element,
    shade: u8,
    speed: u8,
    clock: bool,
}

const EMPTY: Cell = Cell {
    element: Element::Empty,
    shade: 0,
    speed: 0,
    clock: false,
};

const TERMINAL_SPEED: u8 = 28;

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
        for y in cy - radius..=cy + radius {
            for x in cx - radius..=cx + radius {
                let (dx, dy) = (x - cx, y - cy);
                if dx * dx + dy * dy > radius * radius {
                    continue;
                }
                let Some(i) = self.index(x, y) else { continue };
                if element == Element::Empty {
                    self.cells[i] = EMPTY;
                } else if self.cells[i].element == Element::Empty {
                    self.cells[i] = self.spawn(element);
                }
            }
        }
    }

    pub fn step(&mut self) {
        self.clock = !self.clock;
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
        for (cell, pixel) in self.cells.iter().zip(self.pixels.chunks_exact_mut(4)) {
            pixel[..3].copy_from_slice(&cell.element.color(cell.shade));
        }
        &self.pixels
    }

    fn spawn(&mut self, element: Element) -> Cell {
        Cell {
            element,
            shade: self.rng.next_u32() as u8,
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
        match cell.element.kind() {
            Kind::Powder => self.update_powder(x, y),
            Kind::Liquid => self.update_liquid(x, y),
            Kind::Empty | Kind::Solid => {}
        }
    }

    fn update_powder(&mut self, x: i32, y: i32) {
        if self.fall(x, y) {
            return;
        }
        let dir = self.rng.sign();
        for dx in [dir, -dir] {
            if self.sink(x, y, x + dx, y + 1) {
                return;
            }
        }
    }

    fn update_liquid(&mut self, x: i32, y: i32) {
        if self.fall(x, y) {
            return;
        }
        let dir = self.rng.sign();
        for dx in [dir, -dir] {
            if self.sink(x, y, x + dx, y + 1) {
                return;
            }
        }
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
