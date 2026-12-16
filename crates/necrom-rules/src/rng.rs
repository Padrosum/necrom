/// Zar yüzü üreten kaynak. Testler kendi dizisini verebilsin diye küçük.
pub trait DieRng {
    /// `1..=sides`. `sides` en az 1.
    fn face(&mut self, sides: u32) -> u32;
}

/// PCG-XSH-RR, 64 bit durum. Bağımlılık yok; aynı tohum aynı yüzleri verir.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    pub fn new(seed: u64) -> Self {
        let mut rng = Self {
            state: 0,
            inc: seed.wrapping_shl(1) | 1,
        };
        let _ = rng.next_u32();
        rng.state = rng.state.wrapping_add(seed);
        let _ = rng.next_u32();
        rng
    }

    fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }
}

impl DieRng for Pcg32 {
    fn face(&mut self, sides: u32) -> u32 {
        let sides = sides.max(1);
        // Lemire'nin neredeyse önyargısız aralığı, reddetme ile.
        let mut x = self.next_u32();
        let mut multi = (x as u64) * (sides as u64);
        let mut low = multi as u32;
        if low < sides {
            let threshold = sides.wrapping_neg() % sides;
            while low < threshold {
                x = self.next_u32();
                multi = (x as u64) * (sides as u64);
                low = multi as u32;
            }
        }
        (multi >> 32) as u32 + 1
    }
}
