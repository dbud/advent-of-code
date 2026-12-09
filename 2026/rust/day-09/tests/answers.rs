fn input() -> Option<String> {
    aoc_common::read_input(env!("CARGO_MANIFEST_DIR")).ok()
}

#[test]
fn part1_answer() {
    let Some(input) = input() else { return };
    assert_eq!(day_09::part1(&input).unwrap(), 8_020_142_987);
}

#[test]
fn part2_answer() {
    let Some(input) = input() else { return };
    assert_eq!(day_09::part2(&input).unwrap(), 8_785_514_260);
}
