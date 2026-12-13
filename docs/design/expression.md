# Expression Specification

A module that works out a short formula the player types, on up to four inputs.

- **Kind:** living specification.
- **Status:** Agreed, M3 (navigator, 2026-12-13).
- **Decision behind it:** [ADR-0032](../adr/0032-module-data-in-typed-slots.md) (data slots), with the Text kind in [module data](module-data.md#text). It follows vision principle 7 (data, never code), [ADR-0037](../adr/0037-finite-inputs-hold-at-the-largest-finite-value.md) (overflow), and [ADR-0018](../adr/0018-clean-room-module-development.md) (clean room).
- **Use case and requirements:** Catalogue: MT-MATH-04.
- **Background:** [Triggers and gates](../learn/triggers-and-gates.md) for the threshold a value counts as true above.
- **Prior art:** none named. The grammar is the usual one of arithmetic, from first principles.
- **Issues:** [#1009](https://github.com/brylie/LoomDSP/issues/1009).
- **Code:** `crates/loom-core/src/data/formula.rs` (the language: reading, checking, and running a formula), `crates/loom-modules/src/math/expression.rs` (the module).

## Goal

> A wavefolder wants `sin(a * pi * (1 + b * 4))`, and a gate logic wants `a > 0.5 and not b`. Rather than six modules and their cables, I type the formula once, see it on the tile, and change it while it plays.

## The module

`loom.math.expression`, "Expression".

| | |
|---|---|
| Inputs | `a`, `b`, `c`, `d` (modulation, default 0, each side of a stereo cable on its own), as the arithmetic modules |
| Output | `out` (modulation) |
| Data | `formula`: a Text slot of at most 256 characters that holds a formula. Its descriptor declares the default, `a` (`DataDefault::Text`), so a new Expression shows `a` in its field. No default is made in code (ADR-0043's rule for inputs, applied to data) |
| Display | `out`: the output's value, for the readout |
| Panel | A readout of the formula and the output, "a * b + 0.1 = 0.30", or of the formula's error. The inspector edits the formula in a text field |

## The language

The formula is data, never code (vision, principle 7). It is read and checked on the control thread, and the audio thread only runs the checked result.

```
formula := cond
cond    := or [ "?" cond ":" cond ]                  right to left
or      := and { "or" and }
and     := cmp { "and" cmp }
cmp     := sum [ ( "<" | "<=" | ">" | ">=" | "==" | "!=" ) sum ]
sum     := product { ( "+" | "-" ) product }
product := unary { ( "*" | "/" | "%" ) unary }
unary   := ( "-" | "not" ) unary | power
power   := atom [ "^" unary ]                        right to left
atom    := number | name | name "(" cond { "," cond } ")" | "(" cond ")"
number  := digits [ "." digits ] [ exponent ] | "." digits [ exponent ]
name    := a letter, then letters, digits, or "_"
```

1. **Names** are the inputs `a`, `b`, `c`, `d`, and the constant `pi`. Nothing else: no time, no sample rate, no state. So the formula is a pure function of its inputs on that frame, and block-size invariant.
2. **Functions,** each with a fixed number of values: `abs sign floor ceil round frac sqrt exp log log2 sin cos tan tanh` (one), `min max pow atan2 step` (two), and `clamp mix` (three). `step(edge, x)` is 1 where `x` is at least `edge`. `clamp(x, low, high)` keeps `x` between the two; if `low` is above `high`, `high` wins. `mix(x, y, t)` is `x + (y − x) × t`. `sign(0)` is 0. `round` takes a half away from 0. `frac(x)` is `x − floor(x)`. An unknown name or a wrong count is an error.
3. **`%` is floored:** its result takes the sign of the divisor, so `a % 1` wraps a phase below 0 up to just under 1.
4. **True and false.** A comparison, `and`, `or`, and `not` give 1 or 0. A value counts as true above 0.2, the threshold of a gate input, with no hysteresis. `c ? x : y` gives `x` where `c` is true. *Why 0.2:* a gate from any module reads the same in a formula as on a gate input.
5. **Precedence** is the usual one: `-a^2` is `−(a²)`, `2^3^2` is `2⁹`, and `a < b < c` is an error. *Why the error:* one comparison per level never means something the player did not expect.
6. **Safe arithmetic** (ADR-0037, and as on Divide). Each step works in double precision and the output is rounded to single precision. A division or `%` by a number within 1e-9 of 0 gives 0. A step whose operands are finite and whose result is not holds an infinity at the largest finite single-precision value of its sign, and gives 0 for NaN (such as `sqrt(-1)`). A non-finite input passes by IEEE rules, as on the arithmetic modules. The functions that are not plain arithmetic (`sin`, `exp`, `log`, `pow`, and the rest) come from Rust's standard maths, as on the Function module, so they follow its rule for determinism: on one machine the output is the same bit for bit at every block size, and between platforms the last bits may differ, which the reference render allows ([module test harness](module-test-harness.md), rule 6).
7. **Spaces and tabs** between pieces are ignored. Any other character outside the grammar is an error, and an invisible or control character is named by its code, such as U+202E, never shown.

## Checking and limits

8. **When:** each time the formula changes, on the control thread: when a patch opens, when the player commits an edit, and on paste, undo, and a library item. Never on the audio thread.
9. **Limits:** at most 256 characters, 64 steps once compiled, 16 values held at once, and 8 brackets, calls, or choices inside one another. A chain of signs and powers is limited to 64. *Why:* the audio thread runs a fixed-size program with a fixed-size stack, so the cost of the worst formula is known in advance, and the reader on the control thread never goes deeper than these limits, whatever the text.
10. **What the audio thread gets:** a program of at most 64 steps in a fixed array, sent and swapped like any data ([module data](module-data.md#reaching-the-audio-thread)). The control thread compiles it when it gives the slot to the engine (`SlotData::for_engine`, through `SlotData::formula_program`). *A departure:* every other kind of data reaches the engine as the graph holds it, or as a table built from it. A formula is the first that is translated on the way. Running it uses a stack of 16 values: no allocation, no recursion, no lock. Both sides of `? :` are worked out and one is picked, so the time a frame takes never depends on the signal.
11. **A slot at its default plays its declared default, `a`. A formula with an error plays 0.** These are different programs. As for every slot, the graph holds a slot at its default as empty, and no patch writes it ([module data](module-data.md#rules)), so a file that leaves the formula out opens with `a`. A module that reads a formula slot that holds no program plays 0, so no default is made in the engine either.

## How an error shows

12. **Its place** is the character it is at, counted from 1 in characters, not bytes. A formula that stops too soon names the place one past its end.
13. **In the text field:** the error shows under the field with its place: `Character 7: "q" is not an input or a function.` Enter and Apply do not commit a formula with an error: the field stays open and the module keeps the last formula that worked. Escape leaves and keeps the old one. A screen reader hears the error as the field's description.
14. **From a file, a paste, or a library item:** the patch still opens ([module data](module-data.md#rules), rule 2). The text is kept as written and saved back unchanged, the module outputs 0, and the open message names it: `Expression "Formula": character 7: "q" is not an input or a function. It outputs 0 until the formula is fixed` The tile's readout shows the error.
15. *Why refuse in the field but keep from a file:* a player who types is told at once and loses nothing; a file must always open, and its text is the player's work.

## Face

16. **None yet.** The readout says the formula and the output. The number-line face waits for [#951](https://github.com/brylie/LoomDSP/issues/951). Its spoken line is "Expression: a * b + 0.1. Out 0.30".

## Acceptance criteria

- [x] Every grammar rule, the precedence, each function's count of values, `%`, `round`, `sign(0)`, and the truth threshold. Tests: `data::formula::tests` (`precedence`, `functions`, `remainder_takes_the_sign_of_the_divisor`, `truth_is_above_the_gate_threshold`, `mistakes_are_refused`).
- [x] Safe arithmetic: division near 0, overflow from finite numbers, NaN from finite numbers, and a non-finite input. Tests: `arithmetic_is_safe`, `a_non_finite_input_passes`.
- [x] The limits hold, and hostile text (256 brackets, 256 signs, `1e999`, a bidi character) is refused with its place and no deep recursion. Tests: `limits_hold`, `the_stack_limit_is_checked_when_compiling`, `invisible_characters_are_named_by_code`, `errors_name_their_place`.
- [x] A slot at its default plays `a`, and a formula with an error plays 0 and opens with a message. Tests: `math::expression::tests` (`the_default_passes_a`, `a_broken_formula_plays_zero`), `data::tests::a_formula_reaches_the_engine_compiled`, and loom-patch `a_broken_formula_opens_with_a_message`.
- [x] Text is written as `Text("…")` and cut to its slot as it is read. Tests: loom-patch `text_survives_its_written_form`, `long_text_is_cut_while_it_is_read`, and `data::tests::text_is_cut_to_its_slot`.
- [x] The module's output is the same at every block size. Reference `expression`, and `the_same_at_every_block_size`.
- [x] The text field refuses a formula with an error and names its place; the tile reads the formula and the output. Tests: `inspector::formula_tests`, and `math::expression::tests::the_readout_says_the_formula_and_the_output`.

## Out of scope

- Names other than the four inputs and `pi`, state, time, and loops. A formula is a pure function of one frame.
- More than four inputs. Two Expressions, one into the other, give more.
- Text colouring in the field.
