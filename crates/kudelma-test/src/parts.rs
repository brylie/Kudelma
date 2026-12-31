//! One check over many modules or patches, as many tests.
//!
//! The macro names the test attribute by its full path: it makes tests where it
//! is used, and this file has none (`scripts/check-test-placement.sh`).

/// How many tests a check over every module is split into. *Why:* one
/// test that loops over every module runs on one core and grows with the
/// catalogue; in parts, the test runner spreads it over cores
/// (docs/research/2026-11-test-health-review.md, finding 4). Thirty-two keep each
/// part of the longest sweep well inside CI's limit for one test
/// (docs/dev/test-runs.md), also on a slow runner.
pub const PARTS: usize = 32;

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

/// A check over every module as [`PARTS`] tests, `part_1` to `part_32`, in a
/// module of the given name: `in_parts!(name, |part| check(part))` with
/// the doc comment first. Each test runs the check on its [`in_part`].
#[macro_export]
macro_rules! in_parts {
    ($(#[$doc:meta])* $name:ident, $check:expr) => {
        $(#[$doc])*
        mod $name {
            use super::*;

            /// Runs the check on part `part` of the modules.
            fn run_part(part: usize) {
                let run: fn(usize) = $check;
                run(part);
            }

            $crate::part_tests! {
                part_1 = 0, part_2 = 1, part_3 = 2, part_4 = 3, part_5 = 4, part_6 = 5,
                part_7 = 6, part_8 = 7, part_9 = 8, part_10 = 9, part_11 = 10, part_12 = 11,
                part_13 = 12, part_14 = 13, part_15 = 14, part_16 = 15, part_17 = 16, part_18 = 17,
                part_19 = 18, part_20 = 19, part_21 = 20, part_22 = 21, part_23 = 22, part_24 = 23,
                part_25 = 24, part_26 = 25, part_27 = 26, part_28 = 27, part_29 = 28, part_30 = 29,
                part_31 = 30, part_32 = 31,
            }
        }
    };
}

/// The tests of [`in_parts!`], each with its name and its part.
#[doc(hidden)]
#[macro_export]
macro_rules! part_tests {
    ($($name:ident = $part:literal,)*) => {
        const _: () = assert!([$($part),*].len() == $crate::PARTS, "one test for each part");

        $(
            /// This part of the modules.
            #[::core::prelude::v1::test]
            fn $name() {
                run_part($part);
            }
        )*
    };
}

/// One check over a few named cases, as a test for each, in a module of the given name:
/// `in_cases!(name, |(which, hz)| check(which, hz), { violin = ("violin", 220.0) })`
/// with the doc comment first.
#[macro_export]
macro_rules! in_cases {
    ($(#[$doc:meta])* $name:ident, $check:expr, { $($case:ident = $value:expr),+ $(,)? }) => {
        $(#[$doc])*
        mod $name {
            use super::*;

            $(
                /// This case alone.
                #[::core::prelude::v1::test]
                fn $case() {
                    let check = $check;
                    check($value);
                }
            )+
        }
    };
}
