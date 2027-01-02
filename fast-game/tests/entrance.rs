use fast_game::{Direction, Entrance, Options};

const LINE: &str = "level 11 options nightmare,boost,noeffect igor 20.0 -201.0 speed 6.5 5.7 facing 1.0 falling_from 160.0 shield 1.0 \
                    cycles 0.8 friction 0.9 dice 1928837256 letters 2 rolls 4 shake 0.0 0.0 11.2";

#[test]
fn an_entrance_is_read_from_the_first_line_of_a_recording() {
    let entrance: Entrance = LINE.parse().unwrap();

    assert_eq!(entrance.options, Options { nightmare: true, boost: true, objects_have_effects: false });
    assert_eq!((entrance.position.x, entrance.position.y), (20.0, -201.0));
    assert_eq!((entrance.velocity.x, entrance.velocity.y), (6.5, 5.7));
    assert_eq!(entrance.facing, Direction::Right);
    assert_eq!(entrance.falling_from, Some(160.0));
    assert_eq!(entrance.dice, 1_928_837_256);
    assert_eq!(entrance.letters_to_draw, 2);
}

#[test]
fn igor_may_enter_without_having_fallen() {
    let entrance: Entrance = LINE.replace("falling_from 160.0", "falling_from -").parse().unwrap();

    assert_eq!(entrance.falling_from, None);
}

#[test]
fn an_entrance_without_its_dice_is_refused() {
    let error = LINE.replace("dice 1928837256", "").parse::<Entrance>().unwrap_err();

    assert_eq!(error.to_string(), "the entrance has no readable dice");
}

#[test]
fn an_entrance_cut_short_is_refused() {
    let error = LINE.replace(" 0.0 11.2", "").parse::<Entrance>().unwrap_err();

    assert_eq!(error.to_string(), "the entrance has no readable shake");
}

#[test]
fn an_entrance_that_does_not_tell_the_options_is_refused() {
    let error = LINE.replace("options nightmare,boost,noeffect", "").parse::<Entrance>().unwrap_err();

    assert_eq!(error.to_string(), "the entrance has no readable options");
}

#[test]
fn an_entrance_with_refused_options_tells_why() {
    let error = LINE.replace("noeffect", "mirror").parse::<Entrance>().unwrap_err();

    assert_eq!(error.to_string(), "the rules of the option mirror are not known");
}

#[test]
fn igor_has_no_letter_unless_the_entrance_says_otherwise() {
    let empty_handed: Entrance = LINE.parse().unwrap();
    let with_letters: Entrance = format!("{LINE} collected CIL").parse().unwrap();

    assert_eq!(empty_handed.letters_collected.to_string(), "");
    assert_eq!(with_letters.letters_collected.to_string(), "CIL");
}

#[test]
fn a_letter_that_is_not_in_the_word_is_refused() {
    let error = format!("{LINE} collected CXL").parse::<Entrance>().unwrap_err();

    assert_eq!(error.to_string(), "the entrance has no readable collected");
}

#[test]
fn igor_may_come_to_fetch_a_letter() {
    let entrance: Entrance = format!("{LINE} fetches letter").parse().unwrap();

    assert!(entrance.fetches_a_letter);
}

#[test]
fn igor_may_keep_the_last_letter_for_a_longer_level() {
    let entrance: Entrance = format!("{LINE} spares last_letter").parse().unwrap();

    assert!(entrance.spares_the_last_letter);
}
