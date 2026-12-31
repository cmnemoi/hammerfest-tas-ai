//! Most levels hide a special object. The dice choose it when Igor enters, so it is known long before it appears.

use std::collections::BTreeMap;

use fast_game::{Level, ODDS, Treasure, treasure_of};

const GAME: &str = "../hammerfest-tas/games/hammerfest-deluxe/src";
const FAMILIES_OF_A_COMPLETE_ACCOUNT: [u32; 9] = [0, 1, 2, 3, 4, 10, 11, 12, 19];
const WEIGHT_OF_EACH_RARITY: [i32; 8] = [0, 2000, 1000, 300, 100, 10, 1, 60];

#[test]
fn the_dice_choose_the_same_objects_as_in_the_real_game() {
    assert_eq!(number_of_the_treasure(10, 1_662_076_203), 74);
    assert_eq!(number_of_the_treasure(10, 1_429_279_826), 6);
    assert_eq!(number_of_the_treasure(10, 68_005_360), 81);
    assert_eq!(number_of_the_treasure(13, 1_180_042_784), 77);
    assert_eq!(number_of_the_treasure(10, 2_010_195_949), 108);
}

#[test]
fn only_umbrellas_skip_levels() {
    let levels = |number| Treasure { number, place: 0 }.levels_skipped();

    assert_eq!([11, 12, 108, 19].map(levels), [Some(1), Some(2), Some(3), None]);
}

#[test]
fn the_levels_of_the_bosses_hide_nothing() {
    assert_eq!(treasure_of(&level(30), 1, 1_662_076_203), None);
}

#[test]
fn the_odds_are_those_of_a_complete_account() {
    let file = std::fs::read_to_string(format!("{GAME}/special_items.xml")).unwrap();
    let mut weights = BTreeMap::new();
    for family in file.split("<family ").skip(1) {
        if FAMILIES_OF_A_COMPLETE_ACCOUNT.contains(&number_after("id=", family)) {
            for item in family.split("<item ").skip(1) {
                weights.insert(
                    number_after("id=", item),
                    WEIGHT_OF_EACH_RARITY[number_after("rarity=", item) as usize],
                );
            }
        }
    }
    weights.retain(|_, &mut weight| weight > 0);

    assert_eq!(BTreeMap::from(ODDS), weights);
}

fn number_after(name: &str, text: &str) -> u32 {
    let (_, value) = text.split_once(name).unwrap();
    value.split('"').nth(1).unwrap().parse().unwrap()
}

fn number_of_the_treasure(number: u32, dice: u32) -> u32 {
    treasure_of(&level(number), 1, dice).unwrap().number
}

fn level(number: u32) -> Level {
    Level::load(format!("{GAME}/levels/adventure/level{number:03}.lvl").as_ref()).unwrap()
}
