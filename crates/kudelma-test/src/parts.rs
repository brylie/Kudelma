//! One check over many modules or patches, as many tests.
//!
//! The macro names the test attribute by its full path: it makes tests where it
//! is used, and this file has none (`scripts/check-test-placement.sh`).

/// How many tests a check over every module is split into. *Why:* one
/// test that loops over every module runs on one core and grows with the
/// catalogue; in parts, the test runner spreads it over cores
/// (docs/research/2026-11-test-health-review.md, finding 4). Sixteen keep each
/// part of the longest sweep well inside CI's limit for one test
/// (docs/dev/test-runs.md), also on a slow runner.
pub const PARTS: usize = 16;

/// Part `part` (0 to [`PARTS`] - 1) of `items`: every [`PARTS`]-th one,
/// from the `part`-th. Every item is in exactly one part, so the parts
/// together check every item, and the slow ones spread over the parts.
pub fn in_part<T>(items: impl Iterator<Item = T>, part: usize) -> impl Iterator<Item = T> {
    assert!(part < PARTS, "part {part} of {PARTS}");
    items
        .enumerate()
        .filter(move |(index, _)| index % PARTS == part)
        .map(|(_, item)| item)
}

/// A check over every module as [`PARTS`] tests, `part_1` to `part_16`, in a
/// module of the given name: `in_parts!(name, |part| check(part))` with
/// the doc comment first. Each test runs the check on its [`in_part`].
#[macro_export]
macro_rules! in_parts {
    ($(#[$doc:meta])* $name:ident, $check:expr) => {
        $(#[$doc])*
        mod $name {
            use super::*;

            const _: () = assert!($crate::PARTS == 16, "in_parts! makes sixteen tests");

            /// Runs the check on part `part` of the modules.
            fn run_part(part: usize) {
                let run: fn(usize) = $check;
                run(part);
            }

            /// The first part of the modules.
            #[::core::prelude::v1::test]
            fn part_1() {
                run_part(0);
            }

            /// The second part of the modules.
            #[::core::prelude::v1::test]
            fn part_2() {
                run_part(1);
            }

            /// The third part of the modules.
            #[::core::prelude::v1::test]
            fn part_3() {
                run_part(2);
            }

            /// The fourth part of the modules.
            #[::core::prelude::v1::test]
            fn part_4() {
                run_part(3);
            }

            /// The fifth part of the modules.
            #[::core::prelude::v1::test]
            fn part_5() {
                run_part(4);
            }

            /// The sixth part of the modules.
            #[::core::prelude::v1::test]
            fn part_6() {
                run_part(5);
            }

            /// The seventh part of the modules.
            #[::core::prelude::v1::test]
            fn part_7() {
                run_part(6);
            }

            /// The eighth part of the modules.
            #[::core::prelude::v1::test]
            fn part_8() {
                run_part(7);
            }

            /// The ninth part of the modules.
            #[::core::prelude::v1::test]
            fn part_9() {
                run_part(8);
            }

            /// The tenth part of the modules.
            #[::core::prelude::v1::test]
            fn part_10() {
                run_part(9);
            }

            /// The eleventh part of the modules.
            #[::core::prelude::v1::test]
            fn part_11() {
                run_part(10);
            }

            /// The twelfth part of the modules.
            #[::core::prelude::v1::test]
            fn part_12() {
                run_part(11);
            }

            /// The thirteenth part of the modules.
            #[::core::prelude::v1::test]
            fn part_13() {
                run_part(12);
            }

            /// The fourteenth part of the modules.
            #[::core::prelude::v1::test]
            fn part_14() {
                run_part(13);
            }

            /// The fifteenth part of the modules.
            #[::core::prelude::v1::test]
            fn part_15() {
                run_part(14);
            }

            /// The sixteenth part of the modules.
            #[::core::prelude::v1::test]
            fn part_16() {
                run_part(15);
            }
        }
    };
}
