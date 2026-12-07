#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Element {
    Empty,
    Sand,
    Water,
    Oil,
    Stone,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Empty,
    Solid,
    Powder,
    Liquid,
}

const BACKGROUND: [u8; 3] = [16, 16, 20];

impl Element {
    pub const ALL: [Element; 5] = [
        Element::Empty,
        Element::Sand,
        Element::Water,
        Element::Oil,
        Element::Stone,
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
        }
    }

    pub(crate) fn kind(self) -> Kind {
        match self {
            Element::Empty => Kind::Empty,
            Element::Sand => Kind::Powder,
            Element::Water | Element::Oil => Kind::Liquid,
            Element::Stone => Kind::Solid,
        }
    }

    pub(crate) fn density(self) -> i8 {
        match self {
            Element::Empty => 0,
            Element::Sand => 6,
            Element::Water => 3,
            Element::Oil => 2,
            Element::Stone => 100,
        }
    }

    pub(crate) fn is_fluid(self) -> bool {
        matches!(self.kind(), Kind::Empty | Kind::Liquid)
    }

    pub(crate) fn spread(self) -> i32 {
        match self {
            Element::Water => 6,
            Element::Oil => 4,
            _ => 0,
        }
    }

    pub(crate) fn color(self, shade: u8) -> [u8; 3] {
        let (base, spread): ([u8; 3], i32) = match self {
            Element::Empty => return BACKGROUND,
            Element::Sand => ([212, 182, 112], 18),
            Element::Water => ([46, 96, 204], 8),
            Element::Oil => ([92, 66, 34], 10),
            Element::Stone => ([108, 108, 114], 14),
        };
        let offset = (shade as i32 - 128) * spread / 128;
        base.map(|c| (c as i32 + offset).clamp(0, 255) as u8)
    }
}
