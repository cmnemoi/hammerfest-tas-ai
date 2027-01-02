//! Reads what happens in a level besides the usual rules: triggers, with their effects inside.

mod calls;
mod element;

use super::{EnemyKind, EnemySpawn, LevelError, Ray, Tile};
use crate::bomb::BombKind;
use crate::contrees::Contree;
use crate::geometry::{Cell, Position};
use crate::portal::{FloatingPortal, Opening};
use crate::special_object::ObjectKind;
use calls::Call;
use element::Element;

/// How close to a portal Igor goes through it.
const REACH_OF_A_PORTAL: f64 = 1.0;

/// Removes the arrow that shows the way out.
const HIDE_THE_WAY_OUT: f64 = 2.0;
const FREE_THE_FRUITS: f64 = 3.0;
const TAKE_THE_ELEVATOR: f64 = 4.0;
const OPEN_THE_DOOR_OF_THE_BOSS: f64 = 5.0;

const LAUGH_OF_TUBERCULOZ: f64 = 9.0;
/// What they trigger changes nothing for Igor.
const TRIGGERS_TO_BE_SEEN_OR_HEARD: [f64; 2] = [HIDE_THE_WAY_OUT, LAUGH_OF_TUBERCULOZ];
const LOSE_PATIENCE: f64 = 12.0;

/// The actions of the recent editor that change nothing for Igor, in every contrée.
const ACTIONS_TO_BE_SEEN: [&str; 6] = ["mc", "kill", "msg", "killMsg", "music", "playSound"];

const CARROT: f64 = 102.0;
/// They turn the picture from left to right, or upside down.
const GLASSES: [f64; 2] = [30.0, 31.0];

#[derive(Clone, Debug, Default)]
pub struct Script {
    pub changes_at_the_start: Vec<TileChange>,
    /// What changes after the last enemy.
    pub changes_at_the_end: Vec<TileChange>,
    pub passages: Vec<Passage>,
    /// Places where something happens whose rules have not been written yet.
    pub secrets_near: Vec<(Cell, f64)>,
    pub secrets_to_blow_up: Vec<Cell>,
    pub has_a_glint: bool,
    /// The cycles before each one is hung.
    pub torches: Vec<f64>,
    pub floating_portal: Option<FloatingPortal>,
    /// The number of each pair, and where it appears.
    pub glasses: Vec<(u32, Cell)>,
    /// The first given comes first.
    pub objects: Vec<ScriptedObject>,
    /// They are there before the enemies.
    pub objects_at_the_start: Vec<ScriptedObject>,
    /// Igor leaves the level of Tuberculoz by staying near a cell.
    pub door_of_the_boss: Option<(Cell, f64)>,
    /// Igor leaves the last level there, once the fruits are free.
    pub elevator: Option<(Cell, f64)>,
    /// A bomb frees the fruits from there.
    pub prison: Option<Cell>,
    /// When the game loses its patience at once, whatever the time that Igor has taken.
    pub cycles_before_the_ball_of_fire: Option<f64>,
    /// From a teleporter to another one, each given by one of its cells.
    pub links: Vec<(Cell, Cell)>,
}

#[derive(Clone, Copy, Debug)]
pub struct TileChange {
    pub cell: Cell,
    pub tile: Tile,
}

/// A special object that the level gives after some time.
#[derive(Clone, Copy, Debug)]
pub struct ScriptedObject {
    pub kind: ObjectKind,
    pub place: Position,
    pub cycles_before: f64,
}

/// A place where Igor moves platforms, the first time he comes near it. Enemies may come out too.
#[derive(Clone, Debug)]
pub struct Passage {
    cell: Cell,
    reach: f64,
    pub changes: Vec<TileChange>,
    pub ambush: Vec<EnemySpawn>,
    pub objects: Vec<ScriptedObject>,
}

impl Passage {
    pub fn is_near(&self, cell: Cell) -> bool {
        self.cell.distance_to(cell) <= self.reach
    }
}

#[derive(Clone, Copy)]
enum Moment {
    Start,
    End,
}

impl Script {
    pub fn read(text: &str) -> Result<Script, LevelError> {
        let mut script = Script::default();
        for trigger in element::read_all(text) {
            script.follow(&trigger, Moment::Start)?;
        }
        script.objects.sort_by(|one, other| one.cycles_before.total_cmp(&other.cycles_before));
        Ok(script)
    }

    pub fn read_from_the_recent_editor(text: &str, contree: &Contree) -> Result<Script, LevelError> {
        let calls = calls::read_all(text);
        if let Some(rule) = contree.unwritten_actions.iter().find(|rule| calls::contain(&calls, rule)) {
            return Err(LevelError::NotSupported(format!("script {rule}")));
        }
        let mut script = Script { torches: read_torches(&calls)?, ..Script::default() };
        script.follow_calls(calls.iter(), contree)?;
        Ok(script)
    }

    fn follow_calls<'text>(
        &mut self,
        mut calls: impl Iterator<Item = &'text Call<'text>>,
        contree: &Contree,
    ) -> Result<(), LevelError> {
        calls.try_for_each(|call| self.follow_call(call, contree))
    }

    fn follow_call(&mut self, call: &Call, contree: &Contree) -> Result<(), LevelError> {
        match call.name {
            "death" | "ninja" => Ok(()),
            "attach" | "if" => self.follow_calls(call.inside.iter(), contree),
            "birth" => {
                let (objects, others): (Vec<&Call>, Vec<&Call>) =
                    call.inside.iter().partition(|action| action.name == "spec");
                for object in objects {
                    self.objects_at_the_start.push(read_object_given_at_birth(object)?);
                }
                self.follow_calls(others.into_iter(), contree)
            }
            "timer" => {
                if call.inside.iter().any(loses_patience) {
                    self.cycles_before_the_ball_of_fire = Some(call.number("t")?);
                }
                self.links.extend(read_links(&call.inside)?);
                let has_been_read = |action: &&Call| loses_patience(action) || action.name == "addLink";
                self.follow_calls(call.inside.iter().filter(|action| !has_been_read(action)), contree)
            }
            "pos" | "enter" => {
                if !call.inside.iter().all(|action| is_only_to_be_seen(action, contree)) {
                    let reach = if call.name == "pos" { call.number("d")? } else { 0.0 };
                    self.secrets_near.push((call.cell()?, reach));
                }
                Ok(())
            }
            "end" => {
                let has_been_read = |action: &&Call| matches!(action.name, "rem" | "openPortal");
                for hole in call.inside.iter().filter(|action| action.name == "rem") {
                    self.changes_at_the_end.extend(read_hole(hole)?);
                }
                if let Some(portal) = call.inside.iter().find(|action| action.name == "openPortal") {
                    self.floating_portal =
                        Some(FloatingPortal { place: portal.cell()?, opening: Opening::AfterTheLastEnemy });
                }
                self.follow_calls(call.inside.iter().filter(|action| !has_been_read(action)), contree)
            }
            _ if is_only_to_be_seen(call, contree) => Ok(()),
            unknown => Err(LevelError::NotSupported(format!("script {unknown}"))),
        }
    }

    fn follow(&mut self, element: &Element, moment: Moment) -> Result<(), LevelError> {
        if element.has("$key") || !has_consequences(element) {
            return Ok(());
        }
        match element.name {
            "$t_timer" if element.children.iter().any(is_a_special_object) => {
                let cycles_before = element.number("$t")?;
                self.objects.extend(read_objects(element, cycles_before)?);
            }
            "$do" | "$attach" | "$birth" | "$t_timer" | "$night" => self.follow_inside(element, moment)?,
            "$end" => self.follow_inside(element, Moment::End)?,
            "$t_option" if element.has("$inv") || element.text("$n") == Some("deluxe") => {
                self.follow_inside(element, moment)?;
            }
            "$t_option" | "$multi" | "$mirror" | "$ninja" => {}
            "$t_pos" if only_opens_a_portal(element) => {
                let near =
                    Opening::WhenIgorIsNear { cell: element.cell("$x", "$y")?, reach: element.number("$d")? };
                self.hang_the_portals_of(element, near)?;
            }
            "$t_pos" if only_moves_platforms_once(element) => self.passages.push(read_passage(element)?),
            "$t_pos" if triggers(element, OPEN_THE_DOOR_OF_THE_BOSS) => {
                self.door_of_the_boss = Some((element.cell("$x", "$y")?, element.number("$d")?));
            }
            "$t_pos" if triggers(element, TAKE_THE_ELEVATOR) => {
                self.elevator = Some((element.cell("$x", "$y")?, element.number("$d")?));
            }
            "$exp" if only_opens_a_portal(element) => {
                let blast = Opening::WhenABombExplodesNear(element.cell("$x", "$y")?);
                self.hang_the_portals_of(element, blast)?;
            }
            "$exp" if triggers(element, FREE_THE_FRUITS) => self.prison = Some(element.cell("$x", "$y")?),
            "$t_pos" => self.secrets_near.push((element.cell("$x", "$y")?, element.number("$d")?)),
            "$enter" => self.secrets_near.push((element.cell("$x", "$y")?, 0.0)),
            "$e_openPortal" if matches!(moment, Moment::End) => {
                self.floating_portal = Some(FloatingPortal {
                    place: element.cell("$x", "$y")?,
                    opening: Opening::AfterTheLastEnemy,
                });
            }
            "$e_openPortal" => self.secrets_near.push((element.cell("$x", "$y")?, REACH_OF_A_PORTAL)),
            "$exp" => self.secrets_to_blow_up.push(element.cell("$x", "$y")?),
            _ if moves_platforms(element) => self.changes_at(moment).extend(read_changes(element)?),
            _ if is_a_pair_of_glasses(element) && matches!(moment, Moment::Start) => {
                self.glasses.push((element.number("$i")? as u32, element.cell("$x", "$y")?));
            }
            _ if is_a_picture_of("$ting", element) => self.has_a_glint = true,
            _ if is_a_picture_of("$torch", element) => self.torches.push(0.0),
            "$e_ctrigger" if TRIGGERS_TO_BE_SEEN_OR_HEARD.contains(&element.number("$id")?) => {}
            unknown => return Err(LevelError::NotSupported(format!("script {unknown}"))),
        }
        Ok(())
    }

    fn hang_the_portals_of(&mut self, trigger: &Element, opening: Opening) -> Result<(), LevelError> {
        for portal in trigger.children.iter().filter(|child| child.name == "$e_openPortal") {
            self.floating_portal = Some(FloatingPortal { place: portal.cell("$x", "$y")?, opening });
        }
        Ok(())
    }

    fn follow_inside(&mut self, trigger: &Element, moment: Moment) -> Result<(), LevelError> {
        trigger.children.iter().try_for_each(|child| self.follow(child, moment))
    }

    fn changes_at(&mut self, moment: Moment) -> &mut Vec<TileChange> {
        match moment {
            Moment::Start => &mut self.changes_at_the_start,
            Moment::End => &mut self.changes_at_the_end,
        }
    }
}

fn read_torches(triggers: &[Call]) -> Result<Vec<f64>, LevelError> {
    let mut torches = Vec::new();
    for trigger in triggers {
        let cycles_before = match trigger.name {
            "birth" => 0.0,
            "timer" => trigger.number("t")?,
            _ => continue,
        };
        let pictures = trigger.inside.iter().filter(|picture| picture.name == "mc");
        torches.extend(pictures.filter(|picture| picture.text("n") == Ok("$torch")).map(|_| cycles_before));
    }
    Ok(torches)
}

fn loses_patience(call: &Call) -> bool {
    call.name == "ctrigger" && call.number("id") == Ok(LOSE_PATIENCE)
}

/// `addLink(x=5, y=3, id="HH", to="HB")`
fn read_links(calls: &[Call]) -> Result<Vec<(Cell, Cell)>, LevelError> {
    let ends: Vec<&Call> = calls.iter().filter(|call| call.name == "addLink").collect();
    let mut links = Vec::new();
    for entrance in &ends {
        let name = entrance.text("to")?;
        for exit in ends.iter().filter(|exit| exit.text("id") == Ok(name)) {
            links.push((entrance.cell()?, exit.cell()?));
        }
    }
    Ok(links)
}

fn moves_platforms(element: &Element) -> bool {
    element.name == "$e_rem" || element.name == "$e_add" && read_added_tile(element).is_some()
}

fn read_added_tile(line: &Element) -> Option<Tile> {
    if !line.has("$type") {
        return Some(Tile::Ground);
    }
    match line.number("$type").ok()? {
        0.0 => Some(Tile::Ground),
        2.0 => Some(Tile::Ray(Ray::Bombs(BombKind::Black))),
        _ => None,
    }
}

/// The ambushes of the other kinds have not been compared with the real game yet.
fn read_ambusher(enemy: &Element) -> Option<EnemySpawn> {
    let kind = match enemy.number("$i").ok().filter(|_| enemy.name == "$e_bad")? {
        7.0 => EnemyKind::Pear,
        11.0 => EnemyKind::Lemon,
        12.0 => EnemyKind::Whale,
        _ => return None,
    };
    Some(EnemySpawn { kind, cell: enemy.cell("$x", "$y").ok()? })
}

fn read_changes(line: &Element) -> Result<Vec<TileChange>, LevelError> {
    let tile = read_added_tile(line).filter(|_| line.name == "$e_add").unwrap_or(Tile::Open);
    Ok(change_cells(line.cell("$x1", "$y1")?, line.cell("$x2", "$y2")?, tile))
}

/// `rem(x1=1, y1=15, x2=1, y2=16)`
fn read_hole(line: &Call) -> Result<Vec<TileChange>, LevelError> {
    Ok(change_cells(line.cell_at("x1", "y1")?, line.cell_at("x2", "y2")?, Tile::Open))
}

fn change_cells(first: Cell, last: Cell, tile: Tile) -> Vec<TileChange> {
    let cells = (first.row..=last.row)
        .flat_map(|row| (first.column..=last.column).map(move |column| Cell { column, row }));
    cells.map(|cell| TileChange { cell, tile }).collect()
}

fn triggers(element: &Element, consequence: f64) -> bool {
    let mut triggers = element.children.iter().filter(|child| child.name == "$e_ctrigger");
    triggers.any(|trigger| trigger.number("$id") == Ok(consequence))
}

fn only_opens_a_portal(place: &Element) -> bool {
    let mut consequences = place.children.iter().filter(|child| has_consequences(child)).peekable();
    consequences.peek().is_some() && consequences.all(|child| child.name == "$e_openPortal")
}

fn only_moves_platforms_once(place: &Element) -> bool {
    !place.has("$repeat")
        && place.children.iter().filter(|child| has_consequences(child)).all(|child| {
            moves_platforms(child)
                || read_ambusher(child).is_some()
                || read_object(child, 0.0).is_ok()
                || child.name == "$mirror"
        })
}

fn read_passage(place: &Element) -> Result<Passage, LevelError> {
    let mut changes = Vec::new();
    for line in place.children.iter().filter(|child| moves_platforms(child)) {
        changes.extend(read_changes(line)?);
    }
    let ambush = place.children.iter().filter_map(read_ambusher).collect();
    let objects = read_objects(place, 0.0)?;
    Ok(Passage { cell: place.cell("$x", "$y")?, reach: place.number("$d")?, changes, ambush, objects })
}

fn read_objects(giver: &Element, cycles_before: f64) -> Result<Vec<ScriptedObject>, LevelError> {
    let objects = giver.children.iter().filter(|child| is_a_special_object(child));
    objects.map(|object| read_object(object, cycles_before)).collect()
}

fn read_object_given_at_birth(object: &Call) -> Result<ScriptedObject, LevelError> {
    let number = object.number("i")?;
    let unknown = || LevelError::NotSupported(format!("nobody knows what the object {number} does"));
    let kind = ObjectKind::with_an_effect(number as u32).ok_or_else(unknown)?;
    Ok(ScriptedObject { kind, place: object.standing_position()?, cycles_before: 0.0 })
}

fn is_only_to_be_seen(call: &Call, contree: &Contree) -> bool {
    let is_known = ACTIONS_TO_BE_SEEN.contains(&call.name)
        || contree.actions_to_be_seen.contains(&call.name)
        || call.name == "timer"
        || call.name == "ctrigger" && call.number("id") == Ok(HIDE_THE_WAY_OUT);
    is_known && call.inside.iter().all(|action| is_only_to_be_seen(action, contree))
}

fn read_object(element: &Element, cycles_before: f64) -> Result<ScriptedObject, LevelError> {
    let number = element.number("$i")?;
    let unknown = || LevelError::NotSupported(format!("nobody knows what the object {number} does"));
    let kind = ObjectKind::with_an_effect(number as u32).ok_or_else(unknown)?;
    Ok(ScriptedObject { kind, place: element.cell("$x", "$y")?.standing_position(), cycles_before })
}

fn is_a_picture_of(name: &str, element: &Element) -> bool {
    element.name == "$e_mc" && element.text("$n") == Some(name)
}

/// Nothing depends on the dice in the level of the carrot.
fn is_a_special_object(element: &Element) -> bool {
    element.name == "$e_spec" && element.number("$i") != Ok(CARROT)
}

fn is_a_pair_of_glasses(element: &Element) -> bool {
    element.name == "$e_spec" && GLASSES.map(Ok).contains(&element.number("$i"))
}

/// Messages, music, other pictures and items do not change how a level is played.
fn has_consequences(element: &Element) -> bool {
    let is_effect = element.name.starts_with("$e_");
    let is_harmless = !is_a_picture_of("$ting", element)
        && !is_a_picture_of("$torch", element)
        && !is_a_special_object(element)
        && matches!(
            element.name,
            "$e_msg"
                | "$e_killMsg"
                | "$e_music"
                | "$e_mc"
                | "$e_pmc"
                | "$e_hide"
                | "$e_pointer"
                | "$e_killPt"
                | "$e_score"
                | "$e_spec"
                | "$e_specAndMsgIfAlreadyTriggered"
                | "$e_itemLine"
        );
    is_effect && !is_harmless || element.children.iter().any(has_consequences)
}
