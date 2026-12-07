fn input() -> Option<String> {
    aoc_common::read_input(env!("CARGO_MANIFEST_DIR")).ok()
}

#[test]
fn part1_answer() {
    let Some(input) = input() else { return };
    assert_eq!(day_07::part1(&input).unwrap(), "13156,13841");
}

#[test]
fn part2_answer() {
    let Some(input) = input() else { return };
    assert_eq!(day_07::part2(&input).unwrap(), "18726,13976");
}
