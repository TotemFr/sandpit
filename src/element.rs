#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Element {
    Empty,
    Sand,
    Water,
    Oil,
    Stone,
    Wood,
    Fire,
    Smoke,
    Steam,
    Lava,
    Ice,
    Plant,
    Acid,
    Gunpowder,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Empty,
    Solid,
    Powder,
    Liquid,
    Gas,
}

const BACKGROUND: [u8; 3] = [16, 16, 20];

impl Element {
    pub const ALL: [Element; 14] = [
        Element::Empty,
        Element::Sand,
        Element::Water,
        Element::Oil,
        Element::Stone,
        Element::Wood,
        Element::Fire,
        Element::Smoke,
        Element::Steam,
        Element::Lava,
        Element::Ice,
        Element::Plant,
        Element::Acid,
        Element::Gunpowder,
    ];

    pub fn from_id(id: u8) -> Option<Element> {
        Element::ALL.get(id as usize).copied()
    }

    pub fn id(self) -> u8 {
        self as u8
    }

    pub fn name(self) -> &'static str {
        match self {
            Element::Empty => "empty",
            Element::Sand => "sand",
            Element::Water => "water",
            Element::Oil => "oil",
            Element::Stone => "stone",
            Element::Wood => "wood",
            Element::Fire => "fire",
            Element::Smoke => "smoke",
            Element::Steam => "steam",
            Element::Lava => "lava",
            Element::Ice => "ice",
            Element::Plant => "plant",
            Element::Acid => "acid",
            Element::Gunpowder => "gunpowder",
        }
    }

    pub fn swatch(self) -> [u8; 3] {
        self.color(128, 255)
    }

    pub(crate) fn kind(self) -> Kind {
        match self {
            Element::Empty => Kind::Empty,
            Element::Sand | Element::Gunpowder => Kind::Powder,
            Element::Water | Element::Oil | Element::Lava | Element::Acid => Kind::Liquid,
            Element::Stone | Element::Wood | Element::Ice | Element::Plant => Kind::Solid,
            Element::Fire | Element::Smoke | Element::Steam => Kind::Gas,
        }
    }

    pub(crate) fn density(self) -> i8 {
        match self {
            Element::Steam => -3,
            Element::Smoke => -2,
            Element::Fire => -1,
            Element::Empty => 0,
            Element::Oil => 2,
            Element::Water => 3,
            Element::Acid => 4,
            Element::Lava => 5,
            Element::Sand | Element::Gunpowder => 6,
            Element::Stone | Element::Wood | Element::Ice | Element::Plant => 100,
        }
    }

    pub(crate) fn is_fluid(self) -> bool {
        matches!(self.kind(), Kind::Empty | Kind::Liquid | Kind::Gas)
    }

    pub(crate) fn spread(self) -> i32 {
        match self {
            Element::Water => 6,
            Element::Oil | Element::Acid => 4,
            Element::Lava => 2,
            _ => 0,
        }
    }

    pub(crate) fn flammability(self) -> f32 {
        match self {
            Element::Gunpowder => 1.0,
            Element::Oil => 0.3,
            Element::Plant => 0.1,
            Element::Wood => 0.05,
            _ => 0.0,
        }
    }

    pub(crate) fn burn_time(self) -> (u8, u8) {
        match self {
            Element::Oil => (30, 60),
            Element::Wood => (150, 220),
            Element::Plant => (40, 80),
            _ => (15, 40),
        }
    }

    pub(crate) fn dissolves_in_acid(self) -> bool {
        matches!(
            self,
            Element::Sand
                | Element::Oil
                | Element::Wood
                | Element::Ice
                | Element::Plant
                | Element::Gunpowder
        )
    }

    pub(crate) fn lifetime(self) -> (u8, u8) {
        match self {
            Element::Fire => (15, 40),
            Element::Smoke => (40, 100),
            Element::Steam => (90, 220),
            _ => (0, 0),
        }
    }

    pub(crate) fn color(self, shade: u8, life: u8) -> [u8; 3] {
        let (base, spread): ([u8; 3], i32) = match self {
            Element::Empty => return BACKGROUND,
            Element::Fire => return mix([190, 40, 8], [255, 210, 70], shade),
            Element::Smoke => return mix(BACKGROUND, [72, 72, 78], life.min(60) * 4),
            Element::Steam => return mix(BACKGROUND, [196, 204, 214], 120 + life.min(45) * 3),
            Element::Lava => return mix([170, 30, 4], [255, 124, 22], shade),
            Element::Sand => ([212, 182, 112], 18),
            Element::Water => ([46, 96, 204], 8),
            Element::Oil => ([118, 94, 30], 10),
            Element::Stone => ([108, 108, 114], 14),
            Element::Wood => ([104, 64, 38], 16),
            Element::Ice => ([168, 212, 236], 10),
            Element::Plant => ([58, 150, 62], 22),
            Element::Acid => ([124, 228, 48], 14),
            Element::Gunpowder => ([58, 56, 60], 34),
        };
        let offset = (shade as i32 - 128) * spread / 128;
        base.map(|c| (c as i32 + offset).clamp(0, 255) as u8)
    }
}

fn mix(from: [u8; 3], to: [u8; 3], amount: u8) -> [u8; 3] {
    let t = amount as i32;
    [0, 1, 2].map(|c| (from[c] as i32 + (to[c] as i32 - from[c] as i32) * t / 255) as u8)
}
