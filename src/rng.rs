pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        let mut z = seed.wrapping_add(0x9e37_79b9_7f4a_7c15);
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        Rng((z ^ (z >> 31)) | 1)
    }

    pub fn next_u32(&mut self) -> u32 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        (self.0.wrapping_mul(0x2545_f491_4f6c_dd1d) >> 32) as u32
    }

    pub fn below(&mut self, n: u32) -> u32 {
        ((self.next_u32() as u64 * n as u64) >> 32) as u32
    }

    pub fn between(&mut self, low: u8, high: u8) -> u8 {
        low + self.below((high - low) as u32 + 1) as u8
    }

    pub fn chance(&mut self, p: f32) -> bool {
        ((self.next_u32() >> 8) as f32) < p * (1 << 24) as f32
    }

    pub fn sign(&mut self) -> i32 {
        if self.next_u32() & 1 == 0 { -1 } else { 1 }
    }
}
