use crate::dice::Dice;

/// How likely each letter of CRYSTAL is.
const WEIGHTS: [i32; 7] = [10, 10, 6, 5, 5, 10, 4];
const TOTAL_WEIGHT: i32 = 50;

/// Draws different letters. A letter drawn twice is drawn again, which rolls more dice: that is
/// all that matters here.
pub fn draw(count: usize, dice: &mut Dice) {
    let mut drawn = [false; WEIGHTS.len()];
    while drawn.iter().filter(|&&is_drawn| is_drawn).count() < count.min(WEIGHTS.len()) {
        drawn[letter_at(dice.roll(TOTAL_WEIGHT))] = true;
    }
}

fn letter_at(place: i32) -> usize {
    let mut end = 0;
    let is_reached = |weight: &i32| {
        end += weight;
        place < end
    };
    WEIGHTS.iter().position(is_reached).unwrap_or_default()
}
