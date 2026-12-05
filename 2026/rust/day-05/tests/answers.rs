fn input() -> Option<String> {
    aoc_common::read_input(env!("CARGO_MANIFEST_DIR")).ok()
}

#[test]
fn part1_answer() {
    let Some(input) = input() else { return };
    assert_eq!(day_05::part1(&input).unwrap(), 26346);
}

#[test]
fn part2_answer() {
    let Some(input) = input() else { return };
    assert_eq!(day_05::part2(&input).unwrap(), 39_894_698);
}
