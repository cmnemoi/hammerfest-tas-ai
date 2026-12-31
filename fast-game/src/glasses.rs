//! Glasses that turn the picture around for whoever plays. Nothing else changes for Igor, but their
//! stars roll dice until he picks them up.

use crate::geometry::{Position, Size};
use crate::gifts::Gifts;
use crate::stage::Stage;

const SIZE: Size = Size { width: 33.5, height: 13.1 };

#[derive(Clone, Copy, Debug)]
pub struct Glasses {
    place: Position,
    is_taken: bool,
}

impl Glasses {
    pub fn lying_at(place: Position) -> Glasses {
        Glasses { place, is_taken: false }
    }

    fn is_within_reach(&self, stage: &Stage) -> bool {
        let igor = stage.igor.body.position;
        let own_cell = self.place.cell();
        [own_cell, own_cell.left(), own_cell.right(), own_cell.above()].contains(&igor.cell())
            && stage.igor.overlaps(self.place, SIZE)
    }
}

pub fn let_igor_take_them(stage: &mut Stage) {
    let mut glasses = std::mem::take(&mut stage.glasses);
    for one in &mut glasses {
        one.is_taken |= one.is_within_reach(stage);
    }
    stage.glasses = glasses;
}

/// Those that Igor has just taken shine once more.
pub fn sparkle(stage: &mut Stage) {
    for _ in &stage.glasses {
        Gifts::sparkle(&mut stage.dice);
    }
    stage.glasses.retain(|glasses| !glasses.is_taken);
}
