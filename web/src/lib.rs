use sandpit::{Element, World};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct Sandbox {
    world: World,
}

#[wasm_bindgen]
impl Sandbox {
    #[wasm_bindgen(constructor)]
    pub fn new(width: usize, height: usize, seed: u32) -> Sandbox {
        Sandbox {
            world: World::new(width, height, seed as u64),
        }
    }

    pub fn step(&mut self) {
        self.world.step();
    }

    pub fn paint(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, radius: i32, element: u8) {
        if let Some(element) = Element::from_id(element) {
            self.world.paint_line((x0, y0), (x1, y1), radius, element);
        }
    }

    pub fn blow(&mut self, x: i32, y: i32, radius: i32, dx: i32, dy: i32) {
        self.world.blow(x, y, radius, dx, dy);
    }

    pub fn clear(&mut self) {
        self.world.clear();
    }

    pub fn save(&self) -> Vec<u8> {
        self.world.save()
    }

    pub fn load(&mut self, scene: &[u8]) -> Result<(), JsError> {
        self.world.load(scene).map_err(JsError::new)
    }

    pub fn particle_count(&self) -> usize {
        self.world.particle_count()
    }

    pub fn render(&mut self) -> *const u8 {
        self.world.render().as_ptr()
    }
}

#[wasm_bindgen]
pub fn element_names() -> Vec<String> {
    Element::ALL.iter().map(|e| e.name().to_string()).collect()
}

#[wasm_bindgen]
pub fn element_swatch(id: u8) -> String {
    let [r, g, b] = Element::from_id(id).unwrap_or(Element::Empty).swatch();
    format!("#{r:02x}{g:02x}{b:02x}")
}
