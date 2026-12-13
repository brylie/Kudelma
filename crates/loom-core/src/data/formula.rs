//! Formulas: the short text an Expression module works out on its inputs
//! (`docs/design/expression.md`).
//!
//! A formula is data, never code (vision, principle 7). [`compile`] reads and
//! checks it on the control thread and gives a [`Program`]: a fixed array of
//! steps that runs on a fixed stack, with no allocation, no recursion, and no
//! branch that depends on the signal. The audio thread only runs a program.

use crate::signal::GATE_HIGH;

/// The most characters a formula has.
pub const MAX_CHARS: usize = 256;
/// The most steps a compiled formula has.
pub const MAX_STEPS: usize = 64;
/// The most values a formula holds at once while it runs.
pub const MAX_STACK: usize = 16;
/// The most brackets and calls inside one another.
pub const MAX_NESTING: usize = 8;
/// The inputs a formula reads, in order.
pub const INPUTS: [&str; 4] = ["a", "b", "c", "d"];
/// The formula of a new module, and of a slot at its default.
pub const DEFAULT: &str = "a";

/// The largest magnitude a finite step gives (ADR-0037): a module's output
/// is an `f32`, so a step that would overflow it holds here.
const LARGEST: f64 = f32::MAX as f64;
/// A divisor within this of 0 gives 0, as on the Divide module.
const NEAR_ZERO: f64 = 1e-9;
/// Deepest the parser goes through signs and powers before it calls the
/// formula too deep. Brackets and calls have their own, smaller limit.
const MAX_DEPTH: usize = 64;

/// Why a formula does not compile, and where.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormulaError {
    /// The character the problem is at, counted from 1. One past the end
    /// for a formula that stops too soon.
    pub at: usize,
    /// What is wrong, as a sentence.
    pub message: String,
}

impl std::fmt::Display for FormulaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Character {}: {}", self.at, self.message)
    }
}

/// A one-argument function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unary {
    Negate,
    Not,
    Abs,
    Sign,
    Floor,
    Ceil,
    Round,
    Frac,
    Sqrt,
    Exp,
    Log,
    Log2,
    Sin,
    Cos,
    Tan,
    Tanh,
}

/// A two-argument operator or function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Binary {
    Add,
    Subtract,
    Multiply,
    Divide,
    Remainder,
    Power,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Equal,
    NotEqual,
    And,
    Or,
    Min,
    Max,
    Atan2,
    Step,
}

/// A three-argument function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ternary {
    /// `c ? x : y`.
    Choose,
    Clamp,
    Mix,
}

/// One step of a program.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    /// Pushes a number.
    Number(f64),
    /// Pushes an input, by its index in [`INPUTS`].
    Input(u8),
    /// Replaces the top value.
    Unary(Unary),
    /// Replaces the top two values with one.
    Binary(Binary),
    /// Replaces the top three values with one.
    Ternary(Ternary),
}

/// A checked formula, ready for the audio thread: at most [`MAX_STEPS`]
/// steps, which never need more than [`MAX_STACK`] values at once.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    ops: [Op; MAX_STEPS],
    len: usize,
}

impl Program {
    /// The program that always gives 0: what a formula with an error plays.
    pub const ZERO: Self = Self::of(Op::Number(0.0));
    /// The default formula's program, `a`.
    pub const DEFAULT: Self = Self::of(Op::Input(0));

    /// A program of one step.
    const fn of(op: Op) -> Self {
        let mut ops = [Op::Number(0.0); MAX_STEPS];
        ops[0] = op;
        Self { ops, len: 1 }
    }

    /// Works the formula out for the inputs `a`, `b`, `c`, and `d` of one
    /// frame. It never allocates, and takes the same steps for every input.
    pub fn run(&self, inputs: [f32; 4]) -> f32 {
        let mut stack = [0.0_f64; MAX_STACK];
        let mut top = 0;
        for op in &self.ops[..self.len] {
            match *op {
                Op::Number(value) => {
                    stack[top] = value;
                    top += 1;
                }
                Op::Input(index) => {
                    stack[top] = f64::from(inputs[usize::from(index)]);
                    top += 1;
                }
                Op::Unary(f) => stack[top - 1] = unary(f, stack[top - 1]),
                Op::Binary(f) => {
                    top -= 1;
                    stack[top - 1] = binary(f, stack[top - 1], stack[top]);
                }
                Op::Ternary(f) => {
                    top -= 2;
                    stack[top - 1] = ternary(f, stack[top - 1], stack[top], stack[top + 1]);
                }
            }
        }
        stack[0] as f32
    }
}

/// Whether a value counts as true: above the gate threshold.
fn truth(value: f64) -> bool {
    value > f64::from(GATE_HIGH)
}

/// 1 for true and 0 for false.
fn number(value: bool) -> f64 {
    if value { 1.0 } else { 0.0 }
}

/// A step's result, made safe (ADR-0037): where every operand is finite, an
/// infinity holds at the largest finite value of its sign, and NaN gives 0.
/// Where an operand is not finite, the result passes by IEEE rules.
fn safe(result: f64, operands: &[f64]) -> f64 {
    if !operands.iter().all(|value| value.is_finite()) || result.is_finite() && result.abs() <= LARGEST {
        result
    } else if result.is_nan() {
        0.0
    } else {
        result.clamp(-LARGEST, LARGEST)
    }
}

fn unary(f: Unary, x: f64) -> f64 {
    let result = match f {
        Unary::Negate => -x,
        Unary::Not => number(!truth(x)),
        Unary::Abs => x.abs(),
        Unary::Sign => {
            if x > 0.0 {
                1.0
            } else if x < 0.0 {
                -1.0
            } else {
                0.0
            }
        }
        Unary::Floor => x.floor(),
        Unary::Ceil => x.ceil(),
        Unary::Round => x.round(),
        Unary::Frac => x - x.floor(),
        Unary::Sqrt => x.sqrt(),
        Unary::Exp => x.exp(),
        Unary::Log => x.ln(),
        Unary::Log2 => x.log2(),
        Unary::Sin => x.sin(),
        Unary::Cos => x.cos(),
        Unary::Tan => x.tan(),
        Unary::Tanh => x.tanh(),
    };
    safe(result, &[x])
}

fn binary(f: Binary, x: f64, y: f64) -> f64 {
    let result = match f {
        Binary::Add => x + y,
        Binary::Subtract => x - y,
        Binary::Multiply => x * y,
        Binary::Divide if y.abs() < NEAR_ZERO => 0.0,
        Binary::Divide => x / y,
        Binary::Remainder if y.abs() < NEAR_ZERO => 0.0,
        // Floored: the result takes the sign of the divisor, so a phase
        // that goes below 0 wraps up to just under 1.
        Binary::Remainder => x - y * (x / y).floor(),
        Binary::Power => x.powf(y),
        Binary::Less => number(x < y),
        Binary::LessEqual => number(x <= y),
        Binary::Greater => number(x > y),
        Binary::GreaterEqual => number(x >= y),
        Binary::Equal => number(x == y),
        Binary::NotEqual => number(x != y),
        Binary::And => number(truth(x) && truth(y)),
        Binary::Or => number(truth(x) || truth(y)),
        Binary::Min => x.min(y),
        Binary::Max => x.max(y),
        Binary::Atan2 => x.atan2(y),
        // `step(edge, x)`: 1 from the edge up.
        Binary::Step => number(y >= x),
    };
    safe(result, &[x, y])
}

fn ternary(f: Ternary, x: f64, y: f64, z: f64) -> f64 {
    let result = match f {
        Ternary::Choose => {
            if truth(x) {
                y
            } else {
                z
            }
        }
        // Never `f64::clamp`, which panics when the bounds are the wrong way
        // round or NaN. Here the upper bound wins, and a NaN bound is skipped.
        Ternary::Clamp => x.max(y).min(z),
        Ternary::Mix => x + (y - x) * z,
    };
    safe(result, &[x, y, z])
}

/// Reads and checks `text`, and gives its program or the first problem.
///
/// Control thread only: it allocates.
pub fn compile(text: &str) -> Result<Program, FormulaError> {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() > MAX_CHARS {
        return Err(FormulaError {
            at: MAX_CHARS + 1,
            message: format!("The formula is longer than {MAX_CHARS} characters."),
        });
    }
    let tokens = lex(&chars)?;
    let mut parser = Parser {
        tokens: &tokens,
        next: 0,
        end: chars.len() + 1,
        program: Program::ZERO,
        stack: 0,
        nesting: 0,
        depth: 0,
    };
    parser.program.len = 0;
    if tokens.is_empty() {
        return Err(parser.error_at(1, "The formula is empty.".to_string()));
    }
    parser.cond()?;
    if let Some(token) = parser.peek() {
        let at = token.at;
        let message = format!("\"{}\" is not expected here.", token.kind.text());
        return Err(parser.error_at(at, message));
    }
    Ok(parser.program)
}

/// One piece of a formula.
#[derive(Debug, Clone, PartialEq)]
enum Kind {
    Number(f64),
    Name(String),
    /// An operator or a bracket, comma, `?`, or `:`.
    Symbol(&'static str),
}

impl Kind {
    /// The piece as the player wrote it, for a message.
    fn text(&self) -> String {
        match self {
            Self::Number(value) => value.to_string(),
            Self::Name(name) => name.clone(),
            Self::Symbol(symbol) => (*symbol).to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
struct Token {
    kind: Kind,
    /// Its first character, counted from 1.
    at: usize,
}

/// Symbols, longest first, so `<=` is read before `<`.
const SYMBOLS: [&str; 17] = [
    "<=",
    ">=",
    "==",
    "!=",
    "<",
    ">",
    "+",
    "-",
    "*",
    "/",
    "%",
    "^",
    "(",
    ")",
    ",",
    "?",
    ":",
];

/// Splits the formula into pieces.
fn lex(chars: &[char]) -> Result<Vec<Token>, FormulaError> {
    let mut tokens = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let at = i + 1;
        if c == ' ' || c == '\t' {
            i += 1;
        } else if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            if i < chars.len() && chars[i] == '.' {
                i += 1;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
            }
            let digits = &chars[start..i];
            if !digits.iter().any(char::is_ascii_digit) {
                return Err(FormulaError {
                    at,
                    message: "A number needs a digit.".to_string(),
                });
            }
            let mut end = i;
            if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                let mut j = i + 1;
                if j < chars.len() && (chars[j] == '+' || chars[j] == '-') {
                    j += 1;
                }
                if j < chars.len() && chars[j].is_ascii_digit() {
                    while j < chars.len() && chars[j].is_ascii_digit() {
                        j += 1;
                    }
                    end = j;
                }
            }
            i = end;
            let text: String = chars[start..end].iter().collect();
            let value: f64 = text.parse().map_err(|_| FormulaError {
                at,
                message: format!("\"{text}\" is not a number."),
            })?;
            if !value.is_finite() || value > LARGEST {
                return Err(FormulaError {
                    at,
                    message: format!("{text} is too large."),
                });
            }
            tokens.push(Token {
                kind: Kind::Number(value),
                at,
            });
        } else if c.is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            tokens.push(Token {
                kind: Kind::Name(chars[start..i].iter().collect()),
                at,
            });
        } else if let Some(symbol) = SYMBOLS
            .iter()
            .find(|symbol| symbol.chars().zip(&chars[i..]).filter(|(a, b)| a == *b).count() == symbol.len())
        {
            i += symbol.len();
            tokens.push(Token {
                kind: Kind::Symbol(symbol),
                at,
            });
        } else {
            let shown = if c.is_control() || !c.is_ascii() && !c.is_alphanumeric() {
                format!("U+{:04X}", u32::from(c))
            } else {
                format!("\"{c}\"")
            };
            return Err(FormulaError {
                at,
                message: format!("{shown} cannot be used in a formula."),
            });
        }
    }
    Ok(tokens)
}

/// What a name means.
enum Meaning {
    Input(u8),
    Constant(f64),
    Unary(Unary),
    Binary(Binary),
    Ternary(Ternary),
}

/// The meaning of `name`, if it has one.
fn meaning(name: &str) -> Option<Meaning> {
    if let Some(index) = INPUTS.iter().position(|input| *input == name) {
        return Some(Meaning::Input(index as u8));
    }
    Some(match name {
        "pi" => Meaning::Constant(std::f64::consts::PI),
        "abs" => Meaning::Unary(Unary::Abs),
        "sign" => Meaning::Unary(Unary::Sign),
        "floor" => Meaning::Unary(Unary::Floor),
        "ceil" => Meaning::Unary(Unary::Ceil),
        "round" => Meaning::Unary(Unary::Round),
        "frac" => Meaning::Unary(Unary::Frac),
        "sqrt" => Meaning::Unary(Unary::Sqrt),
        "exp" => Meaning::Unary(Unary::Exp),
        "log" => Meaning::Unary(Unary::Log),
        "log2" => Meaning::Unary(Unary::Log2),
        "sin" => Meaning::Unary(Unary::Sin),
        "cos" => Meaning::Unary(Unary::Cos),
        "tan" => Meaning::Unary(Unary::Tan),
        "tanh" => Meaning::Unary(Unary::Tanh),
        "min" => Meaning::Binary(Binary::Min),
        "max" => Meaning::Binary(Binary::Max),
        "pow" => Meaning::Binary(Binary::Power),
        "atan2" => Meaning::Binary(Binary::Atan2),
        "step" => Meaning::Binary(Binary::Step),
        "clamp" => Meaning::Ternary(Ternary::Clamp),
        "mix" => Meaning::Ternary(Ternary::Mix),
        _ => return None,
    })
}

/// A recursive-descent reader that writes the program as it reads. Its
/// recursion is bounded by [`MAX_NESTING`] and [`MAX_DEPTH`], so hostile
/// text cannot overflow the control thread's stack either.
struct Parser<'a> {
    tokens: &'a [Token],
    next: usize,
    /// One past the last character, for a formula that stops too soon.
    end: usize,
    program: Program,
    /// Values the program holds at this step.
    stack: usize,
    /// Brackets and calls open now.
    nesting: usize,
    /// Signs and powers entered now.
    depth: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.next)
    }

    /// Whether the next piece is `symbol`; takes it if so.
    fn take(&mut self, symbol: &str) -> bool {
        let found = matches!(self.peek(), Some(Token { kind: Kind::Symbol(s), .. }) if *s == symbol);
        if found {
            self.next += 1;
        }
        found
    }

    /// Whether the next piece is the word `word`; takes it if so.
    fn take_word(&mut self, word: &str) -> bool {
        let found = matches!(self.peek(), Some(Token { kind: Kind::Name(n), .. }) if n == word);
        if found {
            self.next += 1;
        }
        found
    }

    fn error_at(&self, at: usize, message: String) -> FormulaError {
        FormulaError { at, message }
    }

    /// Where the next piece is, or one past the end.
    fn here(&self) -> usize {
        self.peek().map_or(self.end, |token| token.at)
    }

    /// Takes `symbol`, or says it is missing.
    fn expect(&mut self, symbol: &str) -> Result<(), FormulaError> {
        if self.take(symbol) {
            Ok(())
        } else {
            let found = match self.peek() {
                Some(token) => format!("found \"{}\"", token.kind.text()),
                None => "the formula ends".to_string(),
            };
            Err(self.error_at(self.here(), format!("\"{symbol}\" is missing: {found}.")))
        }
    }

    /// Adds a step, and checks the limits on steps and values held.
    fn emit(&mut self, op: Op, at: usize) -> Result<(), FormulaError> {
        if self.program.len == MAX_STEPS {
            return Err(self.error_at(
                at,
                format!("The formula is too long: it has more than {MAX_STEPS} steps."),
            ));
        }
        self.stack = match op {
            Op::Number(_) | Op::Input(_) => self.stack + 1,
            Op::Unary(_) => self.stack,
            Op::Binary(_) => self.stack - 1,
            Op::Ternary(_) => self.stack - 2,
        };
        if self.stack > MAX_STACK {
            return Err(self.error_at(at, format!("The formula holds more than {MAX_STACK} values at once.")));
        }
        self.program.ops[self.program.len] = op;
        self.program.len += 1;
        Ok(())
    }

    /// Enters a bracket or a call.
    fn open(&mut self, at: usize) -> Result<(), FormulaError> {
        self.nesting += 1;
        if self.nesting > MAX_NESTING {
            return Err(self.error_at(
                at,
                format!("More than {MAX_NESTING} brackets or calls are inside one another."),
            ));
        }
        Ok(())
    }

    /// Enters a sign or a power.
    fn deeper(&mut self, at: usize) -> Result<(), FormulaError> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(self.error_at(at, "The formula goes too deep.".to_string()));
        }
        Ok(())
    }

    /// `cond := or [ "?" cond ":" cond ]`.
    fn cond(&mut self) -> Result<(), FormulaError> {
        self.or()?;
        let at = self.here();
        if self.take("?") {
            self.open(at)?;
            self.cond()?;
            self.expect(":")?;
            self.cond()?;
            self.nesting -= 1;
            self.emit(Op::Ternary(Ternary::Choose), at)?;
        }
        Ok(())
    }

    /// `or := and { "or" and }`.
    fn or(&mut self) -> Result<(), FormulaError> {
        self.and()?;
        loop {
            let at = self.here();
            if !self.take_word("or") {
                return Ok(());
            }
            self.and()?;
            self.emit(Op::Binary(Binary::Or), at)?;
        }
    }

    /// `and := cmp { "and" cmp }`.
    fn and(&mut self) -> Result<(), FormulaError> {
        self.cmp()?;
        loop {
            let at = self.here();
            if !self.take_word("and") {
                return Ok(());
            }
            self.cmp()?;
            self.emit(Op::Binary(Binary::And), at)?;
        }
    }

    /// `cmp := sum [ comparison sum ]`: one comparison at a level.
    fn cmp(&mut self) -> Result<(), FormulaError> {
        self.sum()?;
        let compare = |symbol: &str| match symbol {
            "<" => Some(Binary::Less),
            "<=" => Some(Binary::LessEqual),
            ">" => Some(Binary::Greater),
            ">=" => Some(Binary::GreaterEqual),
            "==" => Some(Binary::Equal),
            "!=" => Some(Binary::NotEqual),
            _ => None,
        };
        let Some(Token {
            kind: Kind::Symbol(symbol),
            at,
        }) = self.peek().cloned()
        else {
            return Ok(());
        };
        let Some(f) = compare(symbol) else {
            return Ok(());
        };
        self.next += 1;
        self.sum()?;
        self.emit(Op::Binary(f), at)?;
        if let Some(Token {
            kind: Kind::Symbol(next),
            at,
        }) = self.peek().cloned()
            && compare(next).is_some()
        {
            return Err(self.error_at(
                at,
                "Only one comparison can stand here. Join two with \"and\", or use brackets.".to_string(),
            ));
        }
        Ok(())
    }

    /// `sum := product { ( "+" | "-" ) product }`.
    fn sum(&mut self) -> Result<(), FormulaError> {
        self.product()?;
        loop {
            let at = self.here();
            let f = if self.take("+") {
                Binary::Add
            } else if self.take("-") {
                Binary::Subtract
            } else {
                return Ok(());
            };
            self.product()?;
            self.emit(Op::Binary(f), at)?;
        }
    }

    /// `product := unary { ( "*" | "/" | "%" ) unary }`.
    fn product(&mut self) -> Result<(), FormulaError> {
        self.unary()?;
        loop {
            let at = self.here();
            let f = if self.take("*") {
                Binary::Multiply
            } else if self.take("/") {
                Binary::Divide
            } else if self.take("%") {
                Binary::Remainder
            } else {
                return Ok(());
            };
            self.unary()?;
            self.emit(Op::Binary(f), at)?;
        }
    }

    /// `unary := ( "-" | "not" ) unary | power`.
    fn unary(&mut self) -> Result<(), FormulaError> {
        let at = self.here();
        let f = if self.take("-") {
            Unary::Negate
        } else if self.take_word("not") {
            Unary::Not
        } else {
            return self.power();
        };
        self.deeper(at)?;
        self.unary()?;
        self.depth -= 1;
        self.emit(Op::Unary(f), at)
    }

    /// `power := atom [ "^" unary ]`, so `2^3^2` is `2^(3^2)` and `-a^2` is
    /// `-(a^2)`.
    fn power(&mut self) -> Result<(), FormulaError> {
        self.atom()?;
        let at = self.here();
        if self.take("^") {
            self.deeper(at)?;
            self.unary()?;
            self.depth -= 1;
            self.emit(Op::Binary(Binary::Power), at)?;
        }
        Ok(())
    }

    /// `atom := number | name | name "(" cond { "," cond } ")" | "(" cond ")"`.
    fn atom(&mut self) -> Result<(), FormulaError> {
        let Some(token) = self.peek().cloned() else {
            return Err(self.error_at(self.end, "The formula ends where a value should be.".to_string()));
        };
        self.next += 1;
        match token.kind {
            Kind::Number(value) => self.emit(Op::Number(value), token.at),
            Kind::Symbol("(") => {
                self.open(token.at)?;
                self.cond()?;
                self.expect(")")?;
                self.nesting -= 1;
                Ok(())
            }
            Kind::Symbol(symbol) => Err(self.error_at(token.at, format!("\"{symbol}\" cannot start a value."))),
            Kind::Name(name) => self.name(&name, token.at),
        }
    }

    /// An input, a constant, or a call.
    fn name(&mut self, name: &str, at: usize) -> Result<(), FormulaError> {
        let (arguments, op) = match meaning(name) {
            Some(Meaning::Input(index)) => return self.emit(Op::Input(index), at),
            Some(Meaning::Constant(value)) => return self.emit(Op::Number(value), at),
            Some(Meaning::Unary(f)) => (1, Op::Unary(f)),
            Some(Meaning::Binary(f)) => (2, Op::Binary(f)),
            Some(Meaning::Ternary(f)) => (3, Op::Ternary(f)),
            None if matches!(name, "and" | "or" | "not") => {
                return Err(self.error_at(at, format!("\"{name}\" needs a value before it.")));
            }
            None => return Err(self.error_at(at, format!("\"{name}\" is not an input or a function."))),
        };
        if !self.take("(") {
            return Err(self.error_at(at, format!("\"{name}\" is a function: write {name}(…).")));
        }
        self.open(at)?;
        let mut given = 0;
        if !matches!(
            self.peek(),
            Some(Token {
                kind: Kind::Symbol(")"),
                ..
            })
        ) {
            loop {
                self.cond()?;
                given += 1;
                if !self.take(",") {
                    break;
                }
            }
        }
        self.expect(")")?;
        self.nesting -= 1;
        if given != arguments {
            let wanted = if arguments == 1 {
                "1 value".to_string()
            } else {
                format!("{arguments} values")
            };
            return Err(self.error_at(at, format!("\"{name}\" takes {wanted}, not {given}.")));
        }
        self.emit(op, at)
    }
}

#[cfg(test)]
mod tests;
