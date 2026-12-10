fn input() -> Option<String> {
    aoc_common::read_input(env!("CARGO_MANIFEST_DIR")).ok()
}

#[test]
fn part1_answer() {
    let Some(input) = input() else { return };
    assert_eq!(day_10::part1(&input).unwrap(), 39_510_761_472);
}

#[test]
fn part2_answer() {
    let Some(input) = input() else { return };
    assert_eq!(day_10::part2(&input).unwrap(), 951_962_700);
}
