# Advent of Code

My solutions for the [Advent of Code](http://adventofcode.com/)

## 2026
Solved this year's Advent of Code in Rust.

```
Progress:
  -    _||    -   __       - ///////  ///////// #
      /__\       /__\   -   ///////  ///////// #@   1 **
      |_n|  /\   |_n|      ///////  ///////// ###
IIIII#IIIII/__\IIIIIIIIIIIIIIIIIIIIIIIIIIIIIII/##  12 **
||_  H  *  |n_|      -     ////////// ____ ###H##
/__\ H  |         -    -  ////////// /|XX|\ ##H##   2 **
|_n| H   /\    ________  //////////  |_[]_| #@H@#
     H  /__\  |        |  -       ###@####@###H##  11 **
 -   H  |__|  |_n_[]_[]|    - \IIIIIIIIIIIIIII\##
     H                  - []  H  #######@###@###@   3 **
   - /IIIIIIIIIIIIIII/ - [][] H [] #@#####  ..  .
        -        -   H  []    H  .''''''...'  ''   10 **
-  ____      -       H [][]   H  ====  ~    ~   ~
  /____\  \IIIIIIIIII\ ... [] H .' ~     ~    ~     4 **
  |n_L-|  H  .'''..''.' - '.  H '..... ~ .''.  .'
          H '.  -    -   -.'  /IIIII/ ''' .  ''     9 **
  /\  /\  H   ''. -  ...'' |\|\|\|| H  ___|_    /
 /  \/  \ H   .' -.''   -  |_____n| H  \___/   /    5 **
/ [] \.'' H .'   .'  /~\      -     H   | |   / /
 /\'.'/\  H '...' - /'  \  -     -  H   | |  /      8 **
/  \ /  \ /III/\III/  .' \IIIIIIIIII\   | | / / /
 /\ /    \ /\/  \ / '   . \        -       /   /    6 **
/  \ /\   /  \   /.  '    .\   -       -  / / /
    /  \ /    \. '  . ' x  .' .   -      /   /      7 **
```

Prerequisites:
* [rustup](https://rustup.rs) (the toolchain is pinned in `2026/rust/rust-toolchain.toml`)
* `cargo install cargo-nextest bacon`

Daily workflow, from `2026/rust`:
1. `cargo xtask new N` creates `day-NN` from the template and downloads the input (put your session cookie into `.env` as `AOC_SESSION="..."`)
1. `bacon nextest` runs the tests on every save (put the examples for part 1 and part 2 in `day-NN/src/lib.rs`)
1. Solve the puzzle 😊 in `day-NN/src/lib.rs`
1. `cargo xtask solve N 1` / `cargo xtask solve N 2` runs a part on the input, and `cargo xtask bench N` benchmarks it.

## 2024
To celebrate [Deno](https://deno.com) hitting [2.0](https://deno.com/blog/v2.0), I decided to use it to solve this year’s Advent of Code.

```
Progress:
          .-----.          .------------------.
       .--'~ ~ ~|        .-' *       \  /     '-.   1 **
    .--'~  ,* ~ |        |  >o<   \_\_\|_/__/   |   2 **
.---': ~ '(~), ~|        | >@>O< o-_/.()__------|   3 **
|#..#'. ~ " ' ~ |        |>O>o<@< \____       .'|   4 **
|_.~._#'.. ~ ~ *|        | _| |_    ..\_\_ ..'* |   5 **
| ||| @  @'''...|        |...     .'  '.'''../..|   6 **
|#~~~##@# @   @ |        |/\ ''.  |    |   -/  :|   7 **
|~~..--. _____  |        |* /~\ '.|    | - /  .'|   8 **
'---'  ||[][]_\-|        |~/ * \ :|    |  *..'  |   9 **
       |------- |        |   /\ .'|    |'''~~~~~|  10 **
       |.......||        |/\ ..'  |    |   . .  |  11 **
       |  -  -  |        |''':::::|    |  .    .|  12 **
       |'. -   -|        |   :::::|    |  .'    |  13 **
       |...'..''|        |.  :::::|    |..|\..''|  14 **
       |.  ''.  |        |.. :::::|    |──┬┴┴┴┬─|  15 **
       | '.~  '.|        | :.:::::|    |──┤AoC├o|  16 **
       |. *'.~ :|        |  '.  ..|    |┬o┤ten├─|  17 **
       | '..' .'|        |   'o   |    |┘*┤yrs├─|  18 **
       | ~ ..'  |        |:.  '.  |    |─┘├┬┬┬┴─|  19 **
       |'''))   |        | o  * :.'.  .'──┘>>o<<|  20 **
.------'.-((---.'------. |  :|\| ~ _'' O> >>@<o<|  21 **
| .---_ '------'_  .~' | | . |\|\ / \ /~ >@<<*<O|  22 **
|/ / /\||      | )/~\  | |___|\|________>O>>o>>o|  23 **
|/ | \ *|      |// / \ | |  ----@  _|%%%=%%|_   |  24 **
|/  \ \ '------'/ / \ \| '-.! /^\ /  \.~~./  \.-'  25 **
'----------------------'   '------------------'
```

Prerequisites:
* `brew install deno`
* `brew install just`

Daily workflow:
1. `just create day-xx` creates a new deno project for the day and downloads the input (put your session cookie into `.env` as `AOC_SESSION="..."`)
1. `just test day-xx` runs tests in watch mode (put examples for part 1 and part 2 in `day-xx/test.ts`)
1. Solve the puzzle 😊 in `day-xx/mod.ts`
1. `just solve day-xx part1` / `just solve day-xx part2` runs the solution using the input.
