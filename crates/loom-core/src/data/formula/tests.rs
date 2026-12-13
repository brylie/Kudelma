use super::*;

/// The formula's value for these inputs.
fn value(text: &str, inputs: [f32; 4]) -> f32 {
    compile(text).unwrap_or_else(|e| panic!("{text}: {e}")).run(inputs)
}

/// The formula's value with no inputs.
fn of(text: &str) -> f32 {
    value(text, [0.0; 4])
}

/// The problem with a formula that must not compile.
fn error(text: &str) -> FormulaError {
    compile(text).expect_err(text)
}

/// The inputs read in order, and `pi` is the constant.
#[test]
fn names_are_the_inputs_and_pi() {
    assert_eq!(value("a", [1.0, 2.0, 3.0, 4.0]), 1.0);
    assert_eq!(value("b + c * d", [1.0, 2.0, 3.0, 4.0]), 14.0);
    assert_eq!(of("pi"), std::f32::consts::PI);
}

/// The default formula plays the first input, and so do its program and
/// the default program.
#[test]
fn the_default_is_a() {
    assert_eq!(compile(DEFAULT).unwrap(), Program::DEFAULT);
    assert_eq!(Program::DEFAULT.run([0.5, 1.0, 1.0, 1.0]), 0.5);
    assert_eq!(Program::ZERO.run([0.5, 1.0, 1.0, 1.0]), 0.0);
}

/// Numbers in every form the grammar allows.
#[test]
fn numbers() {
    assert_eq!(of("2"), 2.0);
    assert_eq!(of("2.5"), 2.5);
    assert_eq!(of(".5"), 0.5);
    assert_eq!(of("1e3"), 1000.0);
    assert_eq!(of("2.5E-1"), 0.25);
    assert_eq!(of("1e+2"), 100.0);
}

/// The usual precedence: powers before signs, products before sums, and
/// powers group from the right (spec).
#[test]
fn precedence() {
    assert_eq!(of("1 + 2 * 3"), 7.0);
    assert_eq!(of("(1 + 2) * 3"), 9.0);
    assert_eq!(value("-a^2", [3.0, 0.0, 0.0, 0.0]), -9.0);
    assert_eq!(of("2^3^2"), 512.0);
    assert_eq!(of("2^-1"), 0.5);
    assert_eq!(of("10 - 4 - 3"), 3.0);
    assert_eq!(of("12 / 3 / 2"), 2.0);
    assert_eq!(of("1 < 2 and 3 < 4 or 0"), 1.0);
    assert_eq!(of("1 > 2 ? 5 : 6"), 6.0);
    assert_eq!(of("1 ? 2 ? 3 : 4 : 5"), 3.0);
    assert_eq!(of("0 ? 1 : 0 ? 2 : 3"), 3.0, "right to left");
}

/// Comparisons, `and`, `or`, and `not` give 1 or 0, and a value is true
/// above the gate threshold, 0.2 (spec).
#[test]
fn truth_is_above_the_gate_threshold() {
    assert_eq!(of("0.2 ? 1 : 0"), 0.0);
    assert_eq!(of("0.21 ? 1 : 0"), 1.0);
    assert_eq!(of("not 0.1"), 1.0);
    assert_eq!(of("not 0.5"), 0.0);
    assert_eq!(of("0.5 and 0.1"), 0.0);
    assert_eq!(of("0.5 or 0.1"), 1.0);
    for (text, want) in [
        ("1 < 2", 1.0),
        ("2 <= 2", 1.0),
        ("1 > 2", 0.0),
        ("2 >= 3", 0.0),
        ("2 == 2", 1.0),
        ("2 != 2", 0.0),
    ] {
        assert_eq!(of(text), want, "{text}");
    }
}

/// Every function, with its count of arguments.
#[test]
fn functions() {
    for (text, want) in [
        ("abs(-2)", 2.0),
        ("sign(-3)", -1.0),
        ("sign(0)", 0.0),
        ("sign(4)", 1.0),
        ("floor(1.5)", 1.0),
        ("ceil(1.5)", 2.0),
        ("round(2.5)", 3.0),
        ("round(-2.5)", -3.0),
        ("frac(1.25)", 0.25),
        ("frac(-0.25)", 0.75),
        ("sqrt(9)", 3.0),
        ("exp(0)", 1.0),
        ("log(1)", 0.0),
        ("log2(8)", 3.0),
        ("sin(0)", 0.0),
        ("cos(0)", 1.0),
        ("tan(0)", 0.0),
        ("tanh(0)", 0.0),
        ("min(2, 3)", 2.0),
        ("max(2, 3)", 3.0),
        ("pow(2, 10)", 1024.0),
        ("atan2(0, 1)", 0.0),
        ("step(0.5, 0.4)", 0.0),
        ("step(0.5, 0.5)", 1.0),
        ("clamp(5, 0, 1)", 1.0),
        ("clamp(-5, 0, 1)", 0.0),
        ("clamp(0.5, 1, 0)", 0.0),
        ("mix(2, 4, 0.25)", 2.5),
    ] {
        assert_eq!(of(text), want, "{text}");
    }
}

/// `%` is floored, so it takes the sign of the divisor and a phase below 0
/// wraps up.
#[test]
fn remainder_takes_the_sign_of_the_divisor() {
    assert_eq!(of("5 % 3"), 2.0);
    assert_eq!(of("-1 % 3"), 2.0);
    assert_eq!(of("1 % -3"), -2.0);
    assert!((value("a % 1", [-0.25, 0.0, 0.0, 0.0]) - 0.75).abs() < 1e-7);
}

/// A division or remainder by a number near 0 gives 0, an overflow from
/// finite numbers holds at the largest finite value, and NaN from finite
/// numbers gives 0 (spec, ADR-0037).
#[test]
fn arithmetic_is_safe() {
    assert_eq!(of("1 / 0"), 0.0);
    assert_eq!(of("1 / 1e-10"), 0.0);
    assert_eq!(of("1 % 0"), 0.0);
    assert_eq!(of("1e38 * 1e38"), f32::MAX);
    assert_eq!(of("-1e38 * 1e38"), -f32::MAX);
    assert_eq!(of("exp(1000)"), f32::MAX);
    assert_eq!(of("sqrt(-1)"), 0.0);
    assert_eq!(of("log(0)"), -f32::MAX);
    assert_eq!(of("log(-1)"), 0.0);
}

/// A non-finite input passes by IEEE rules, as on the arithmetic modules.
#[test]
fn a_non_finite_input_passes() {
    assert_eq!(value("a + 1", [f32::INFINITY, 0.0, 0.0, 0.0]), f32::INFINITY);
    assert!(value("a * 0", [f32::INFINITY, 0.0, 0.0, 0.0]).is_nan());
    assert!(value("a", [f32::NAN, 0.0, 0.0, 0.0]).is_nan());
}

/// Each mistake names its place, counted in characters from 1.
#[test]
fn errors_name_their_place() {
    let e = error("a * b + q");
    assert_eq!(e.at, 9);
    assert_eq!(e.message, "\"q\" is not an input or a function.");
    assert_eq!(e.to_string(), "Character 9: \"q\" is not an input or a function.");
    assert_eq!(
        error("é + q").at,
        1,
        "a letter that is not ASCII is refused where it is"
    );
    assert_eq!(error("a + é").at, 5, "places count characters, not bytes");
    assert_eq!(error("a +").at, 4, "one past the end");
    assert_eq!(error("").message, "The formula is empty.");
    assert_eq!(error("   ").message, "The formula is empty.");
}

/// The mistakes the grammar refuses, each with a message a player can act on.
#[test]
fn mistakes_are_refused() {
    for (text, message) in [
        (
            "a < b < c",
            "Only one comparison can stand here. Join two with \"and\", or use brackets.",
        ),
        ("sin(a, b)", "\"sin\" takes 1 value, not 2."),
        ("clamp(a)", "\"clamp\" takes 3 values, not 1."),
        ("min()", "\"min\" takes 2 values, not 0."),
        ("sin", "\"sin\" is a function: write sin(…)."),
        ("(a", "\")\" is missing: the formula ends."),
        ("a ? b", "\":\" is missing: the formula ends."),
        ("a b", "\"b\" is not expected here."),
        ("* a", "\"*\" cannot start a value."),
        ("and a", "\"and\" needs a value before it."),
        ("a $ b", "\"$\" cannot be used in a formula."),
        ("1e39", "1e39 is too large."),
        ("1e999", "1e999 is too large."),
        (".", "A number needs a digit."),
    ] {
        assert_eq!(error(text).message, message, "{text}");
    }
}

/// An invisible or control character is named by its code, not shown.
#[test]
fn invisible_characters_are_named_by_code() {
    assert_eq!(error("a\u{202e}b").message, "U+202E cannot be used in a formula.");
    assert_eq!(error("a\nb").message, "U+000A cannot be used in a formula.");
}

/// The limits on length, steps, values held, and nesting hold, and hostile
/// text is refused without deep recursion (spec, Checking and limits).
#[test]
fn limits_hold() {
    let long = "a".repeat(MAX_CHARS + 1);
    assert_eq!(error(&long).message, "The formula is longer than 256 characters.");
    let steps = vec!["1"; 40].join("+");
    assert!(error(&steps).message.contains("more than 64 steps"));
    let ok = vec!["1"; 32].join("+");
    assert_eq!(of(&ok), 32.0);
    // 1+(1+(1+... holds one more value at each level.
    let deep = format!("{}1{}", "1+(".repeat(8), ")".repeat(8));
    assert!(compile(&deep).is_ok(), "eight brackets in one another");
    let deeper = format!("{}1{}", "(".repeat(9), ")".repeat(9));
    assert!(error(&deeper).message.contains("More than 8 brackets"));
    assert!(error(&"(".repeat(256)).message.contains("More than 8 brackets"));
    assert!(error(&"-".repeat(256)).message.contains("too deep"));
    assert!(error(&format!("{}1", "-".repeat(65))).message.contains("too deep"));
    assert_eq!(
        of(&format!("{}1", "-".repeat(63))),
        -1.0,
        "63 signs and a number are 64 steps"
    );
}

/// A program holds at most 16 values: a formula that would need more is
/// refused when it compiles, never when it runs. Eight calls of `clamp` in
/// one another keep two values waiting at each level, then need a 17th.
#[test]
fn the_stack_limit_is_checked_when_compiling() {
    let nested = |levels: usize| format!("{}1{}", "clamp(1, 1, ".repeat(levels), ")".repeat(levels));
    assert_eq!(of(&nested(7)), 1.0, "15 values at most");
    assert_eq!(
        error(&nested(8)).message,
        "The formula holds more than 16 values at once."
    );
}

/// Spaces and tabs are ignored.
#[test]
fn spaces_are_ignored() {
    assert_eq!(of(" 1 +\t2 "), 3.0);
}
