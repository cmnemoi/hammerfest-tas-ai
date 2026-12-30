/// The random numbers of the Flash player, as Ruffle makes them.
///
/// They look random but follow from each other: the same state always gives the same rolls.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dice {
    state: u32,
}

const FEEDBACK: u32 = 0x4800_0000;
const LARGEST_NUMBER: i32 = 0x7FFF_FFFF;

impl Dice {
    pub fn with_state(state: u32) -> Dice {
        Dice { state }
    }

    pub fn state(self) -> u32 {
        self.state
    }

    /// A number from 0 to `faces` - 1. The Flash player rolls nothing when there is no face.
    pub fn roll(&mut self, faces: i32) -> i32 {
        if faces <= 0 {
            return 0;
        }
        self.advance();
        scramble(self.state.cast_signed().wrapping_mul(71)) % faces
    }

    pub fn roll_a_side(&mut self) -> f64 {
        if self.roll(2) == 1 { 1.0 } else { -1.0 }
    }

    pub fn skip(&mut self, rolls: usize) {
        for _ in 0..rolls {
            self.advance();
        }
    }

    fn advance(&mut self) {
        let feedback = if self.state & 1 == 1 { FEEDBACK } else { 0 };
        self.state = (self.state >> 1) ^ feedback;
    }
}

/// See `MathUtils::RandomPureHasher` in the source of avmplus.
fn scramble(number: i32) -> i32 {
    let seed = mix(number);
    let polynomial = seed
        .wrapping_mul(seed)
        .wrapping_mul(15731)
        .wrapping_add(789_221)
        .wrapping_mul(seed)
        .wrapping_add(1_376_312_589);
    mix((polynomial & LARGEST_NUMBER).wrapping_add(seed)) & LARGEST_NUMBER
}

fn mix(number: i32) -> i32 {
    ((number << 13) ^ number).wrapping_sub(number >> 21)
}
