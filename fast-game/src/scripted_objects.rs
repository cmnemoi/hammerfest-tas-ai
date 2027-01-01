//! The special objects that the script of a level gives after some time.

use crate::level::ScriptedObject;
use crate::special_object::SpecialObject;
use crate::stage::Stage;

#[derive(Clone, Copy, Debug, Default)]
pub struct ScriptedObjects {
    age_of_the_level: f64,
    given: usize,
}

impl ScriptedObjects {
    pub fn age_of_the_level(&self) -> f64 {
        self.age_of_the_level
    }
}

pub fn update(stage: &mut Stage) {
    stage.scripted_objects.age_of_the_level += stage.clock.cycles_per_frame();
    let ScriptedObjects { age_of_the_level, given } = stage.scripted_objects;
    let left_to_give = &stage.level.objects_of_the_script()[given..];
    for object in left_to_give.iter().take_while(|object| age_of_the_level >= object.cycles_before) {
        stage.scripted_objects.given += 1;
        if stage.can_have_objects() {
            give(*object, stage);
        }
    }
}

pub fn give(object: ScriptedObject, stage: &mut Stage) {
    SpecialObject::put(object.kind, object.cell.standing_position(), f64::INFINITY, stage);
}
