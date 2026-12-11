fn input() -> Option<String> {
    aoc_common::read_input(env!("CARGO_MANIFEST_DIR")).ok()
}

#[test]
fn part1_answer() {
    let Some(input) = input() else { return };
    assert_eq!(day_11::part1(&input).unwrap(), 8_326_563);
}

#[test]
fn part2_answer() {
    let Some(input) = input() else { return };
    assert_eq!(day_11::part2(&input).unwrap(), 133_540_831_879_376);
}
