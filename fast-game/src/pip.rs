use crate::geometry::{Cell, Position, Size};
use crate::igor::Igor;
use crate::keys::Direction;
use crate::stage::Stage;

const SPEED: f64 = 5.0;
const SIZE: Size = Size { width: 14.3, height: 8.65 };

/// What an apple spits. It flies straight through everything and kills Igor.
#[derive(Clone, Copy, Debug)]
pub struct Pip {
    position: Position,
    direction: Direction,
    is_gone: bool,
}

impl Pip {
    pub fn spat_from(mouth: Position, direction: Direction) -> Pip {
        Pip { position: mouth.lowered(-1.0), direction, is_gone: false }
    }

    fn update(&mut self, stage: &mut Stage) {
        let left = self.position.cell();
        self.position.x += self.direction.sign() * SPEED * stage.clock.cycles_per_frame();
        let entered = self.position.cell();
        if entered != left && stage.igor.occupies(entered) && stage.igor.overlaps(self.position, SIZE) {
            stage.igor.die();
        }
        self.is_gone = !entered.is_on_the_screen();
    }

    fn occupies(&self, cell: Cell) -> bool {
        let center = self.position.cell();
        cell.is_on_the_screen() && [center, center.left(), center.right(), center.above()].contains(&cell)
    }
}

/// Things touch each other when one of them enters a cell that the other occupies.
pub fn meet_igor(igor: &mut Igor, stage: &Stage) {
    let cell = igor.body.position.cell();
    if stage.pips.iter().any(|pip| pip.occupies(cell) && igor.overlaps(pip.position, SIZE)) {
        igor.die();
    }
}

pub fn update_all(stage: &mut Stage) {
    for index in 0..stage.pips.len() {
        let mut pip = stage.pips[index];
        pip.update(stage);
        stage.pips[index] = pip;
    }
}

pub fn clean_up(pips: &mut Vec<Pip>) {
    pips.retain(|pip| !pip.is_gone);
}
