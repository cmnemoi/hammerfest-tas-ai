//! Falls to pieces, then puts itself together somewhere else.

use super::look::Look;
use super::{Enemy, Gesture};
use crate::geometry::{COLUMNS, Cell, Position, ROWS};
use crate::particle::{Splinters, scatter};
use crate::piece::{self, PIECES};
use crate::stage::Stage;

/// It leaves as soon as a bomb of Igor is that close.
const SIGHT_OF_A_BOMB: f64 = 90.0;
const MOST_TRIES_TO_FIND_A_PLACE: usize = 1000;
/// In cells.
const SHORTEST_JOURNEY: f64 = 7.0;
/// Where it waits for its first piece.
const HIDDEN_PLACE: Position = Position { x: 100.0, y: -201.0 };
const FALL_THAT_SPLASHES: f64 = 40.0;

/// A raspberry in pieces.
#[derive(Clone, Copy, Debug)]
pub(super) struct Journey {
    destination: Cell,
    arrived: usize,
}

impl Journey {
    fn is_hidden(self) -> bool {
        self.arrived == 0
    }
}

impl Enemy {
    pub(super) fn wait_for_its_pieces_or_fear_the_bombs(&mut self, stage: &Stage) {
        if self.journey.is_some_and(Journey::is_hidden) {
            self.body.position = HIDDEN_PLACE;
        } else if self.habits.falls_to_pieces && self.is_ready() {
            let is_close = |position: Position| position.distance_to(self.body.position) <= SIGHT_OF_A_BOMB;
            if stage.bombs.iter().any(|bomb| bomb.is_from_igor() && is_close(bomb.position())) {
                self.take_aim();
            }
        }
    }

    pub(super) fn fall_to_pieces(&mut self, stage: &mut Stage) {
        let Some(destination) = self.choose_a_far_place(stage) else { return };
        let drops = stage.dice.roll(3) as usize + 2;
        scatter(Splinters::Juice, self.body.position, drops, stage);
        self.halt();
        self.journey = Some(Journey { destination, arrived: 0 });
        self.look.fall_to_pieces();
        piece::scatter_from(self.number, self.body.position, destination, self.anger, stage);
    }

    pub fn destination(&self) -> Option<Position> {
        self.journey.map(|journey| journey.destination.standing_position())
    }

    pub fn receive_a_piece(&mut self, rank: usize) {
        let Some(journey) = &mut self.journey else { return };
        journey.arrived += 1;
        self.body.position = journey.destination.standing_position().lowered(-1.0);
        self.look.grow_with_the_piece(rank);
        if journey.arrived == PIECES {
            self.put_itself_together();
        }
    }

    /// Its other pieces vanish.
    pub(super) fn put_itself_together(&mut self) {
        if self.journey.take().is_some() {
            self.look.be_whole_again();
        }
    }

    pub(super) fn splash_after_a_fall(&self, fallen_height: f64, stage: &mut Stage) {
        if self.habits.falls_to_pieces && fallen_height >= FALL_THAT_SPLASHES {
            let drops = stage.dice.roll(4) as usize + 2;
            scatter(Splinters::Juice, self.body.position, drops, stage);
        }
    }

    fn choose_a_far_place(&self, stage: &mut Stage) -> Option<Cell> {
        let own = self.body.position.cell();
        (0..MOST_TRIES_TO_FIND_A_PLACE)
            .map(|_| Cell { column: stage.dice.roll(COLUMNS as i32), row: stage.dice.roll(ROWS as i32) })
            .find(|&place| {
                own.distance_to(place) > SHORTEST_JOURNEY
                    && stage.level.is_ground(place.below())
                    && !stage.level.spot(place).is_on_a_lonely_tile
                    && !stage.level.spears().iter().any(|spear| spear.occupies(place))
            })
    }
}

/// The last pieces are its eyes: they do not make it any larger.
const PIECES_THAT_MAKE_IT_GROW: usize = 4;

impl Look {
    fn fall_to_pieces(&mut self) {
        self.change_to(Gesture::InPieces);
    }

    fn grow_with_the_piece(&mut self, rank: usize) {
        if rank < PIECES_THAT_MAKE_IT_GROW {
            self.show_the_next_picture();
        }
    }

    fn be_whole_again(&mut self) {
        self.go_on_as(Gesture::WholeAgain);
    }
}
