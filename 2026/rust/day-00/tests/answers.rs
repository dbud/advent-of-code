fn input() -> Option<String> {
    aoc_common::read_input(env!("CARGO_MANIFEST_DIR")).ok()
}

#[test]
#[ignore = "fill in the answer once solved"]
fn part1_answer() {
    let Some(input) = input() else { return };
    assert_eq!(day_00::part1(&input).unwrap(), 0);
}

#[test]
#[ignore = "fill in the answer once solved"]
fn part2_answer() {
    let Some(input) = input() else { return };
    assert_eq!(day_00::part2(&input).unwrap(), 0);
}
