use crate::dice::Dice;

/// The screen shakes for some cycles after a blast. It rolls dice at each frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shaking {
    pub left: f64,
    pub power: f64,
    pub total: f64,
}

impl Shaking {
    pub fn start(&mut self, cycles: f64, power: f64) {
        if cycles >= self.left && power >= self.power {
            *self = Shaking { left: cycles, power, total: cycles };
        }
    }

    pub fn shake(&mut self, cycles: f64, dice: &mut Dice) {
        if self.left <= 0.0 {
            return;
        }
        self.left -= cycles;
        if self.left <= 0.0 {
            self.left = 0.0;
            self.power = 0.0;
        }
        for _axis in 0..2 {
            dice.roll_a_side();
            dice.roll((self.power * 10.0).round() as i32);
        }
    }
}
