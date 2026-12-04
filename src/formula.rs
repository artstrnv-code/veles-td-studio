//! Pure-Rust, dependency-free expression compiler for data-driven content.
//!
//! Formulas are parsed once. The compiled expression tree can be evaluated
//! with different variable values without reparsing the source string.
//! Randomness is supplied by the caller, making tests reproducible and avoiding
//! a hidden global RNG (important for parallel Lua/ECS execution).
use std::{collections::BTreeSet, fmt};

#[derive(Clone, Debug, PartialEq)]
pub struct FormulaError {
    pub offset: usize,
    pub message: String,
}
impl fmt::Display for FormulaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "at byte {}: {}", self.offset, self.message)
    }
}
impl std::error::Error for FormulaError {}
fn err(pos: usize, message: impl Into<String>) -> FormulaError {
    FormulaError {
        offset: pos,
        message: message.into(),
    }
}

#[derive(Clone, Debug)]
enum Expr {
    Number(f64),
    Variable(String),
    UnaryMinus(Box<Expr>),
    Binary(Op, Box<Expr>, Box<Expr>),
    Call(Func, Vec<Expr>),
}
#[derive(Clone, Copy, Debug)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}
#[derive(Clone, Copy, Debug)]
enum Func {
    Sqrt,
    Cbrt,
    Log,
    Sin,
    Cos,
    Abs,
    Min,
    Max,
    Floor,
    Ceil,
    RandInt,
    RandFloat,
}

#[derive(Clone, Debug)]
pub struct Formula {
    root: Expr,
    dependencies: BTreeSet<String>,
    uses_random: bool,
}
impl Formula {
    pub fn compile(source: &str) -> Result<Self, FormulaError> {
        let mut parser = Parser { source, offset: 0 };
        let root = parser.expr(0)?;
        parser.ws();
        if parser.offset != source.len() {
            return Err(err(parser.offset, "unexpected token"));
        }
        let mut dependencies = BTreeSet::new();
        let mut uses_random = false;
        gather(&root, &mut dependencies, &mut uses_random);
        Ok(Self {
            root,
            dependencies,
            uses_random,
        })
    }
    pub fn dependencies(&self) -> &BTreeSet<String> {
        &self.dependencies
    }
    pub fn uses_random(&self) -> bool {
        self.uses_random
    }
    pub fn evaluate(
        &self,
        vars: &impl VariableProvider,
        rng: &mut Random,
    ) -> Result<f64, FormulaError> {
        let value = evaluate(&self.root, vars, rng)?;
        finite(value)
    }
}
fn gather(e: &Expr, deps: &mut BTreeSet<String>, random: &mut bool) {
    match e {
        Expr::Variable(n) => {
            deps.insert(n.clone());
        }
        Expr::UnaryMinus(x) => gather(x, deps, random),
        Expr::Binary(_, a, b) => {
            gather(a, deps, random);
            gather(b, deps, random);
        }
        Expr::Call(f, args) => {
            if matches!(f, Func::RandInt | Func::RandFloat) {
                *random = true;
            }
            for a in args {
                gather(a, deps, random);
            }
        }
        Expr::Number(_) => {}
    }
}

pub trait VariableProvider {
    fn get_variable(&self, name: &str) -> Option<f64>;
}
impl VariableProvider for std::collections::HashMap<String, f64> {
    fn get_variable(&self, name: &str) -> Option<f64> {
        self.get(name).copied()
    }
}
impl VariableProvider for std::collections::BTreeMap<String, f64> {
    fn get_variable(&self, name: &str) -> Option<f64> {
        self.get(name).copied()
    }
}

/// Deterministic SplitMix64 generator; never shared implicitly between entities.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Random {
    state: u64,
}
impl Random {
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
    fn inclusive_int(&mut self, lo: i64, hi: i64) -> i64 {
        // Rejection sampling avoids modulo bias even for an interval spanning i64.
        let span = (hi as i128 - lo as i128 + 1) as u128;
        if span == (1u128 << 64) {
            return self.next_u64() as i64;
        }
        let span = span as u64;
        let limit = u64::MAX - (u64::MAX % span);
        loop {
            let x = self.next_u64();
            if x < limit {
                return (lo as i128 + (x % span) as i128) as i64;
            }
        }
    }
}
fn finite(x: f64) -> Result<f64, FormulaError> {
    if x.is_finite() {
        Ok(x)
    } else {
        Err(err(0, "non-finite result or invalid mathematical domain"))
    }
}
fn evaluate(e: &Expr, vars: &impl VariableProvider, rng: &mut Random) -> Result<f64, FormulaError> {
    let v = match e {
        Expr::Number(v) => *v,
        Expr::Variable(name) => vars
            .get_variable(name)
            .ok_or_else(|| err(0, format!("unknown variable '{name}'")))?,
        Expr::UnaryMinus(x) => -evaluate(x, vars, rng)?,
        Expr::Binary(op, a, b) => {
            let a = evaluate(a, vars, rng)?;
            let b = evaluate(b, vars, rng)?;
            match op {
                Op::Add => a + b,
                Op::Sub => a - b,
                Op::Mul => a * b,
                Op::Div => {
                    if b == 0.0 {
                        return Err(err(0, "division by zero"));
                    }
                    a / b
                }
                Op::Pow => a.powf(b),
            }
        }
        Expr::Call(f, args) => {
            // Arguments are evaluated once and left-to-right (including rand calls).
            let values: Vec<f64> = args
                .iter()
                .map(|a| evaluate(a, vars, rng))
                .collect::<Result<_, _>>()?;
            match f {
                Func::Sqrt => values[0].sqrt(),
                Func::Cbrt => values[0].cbrt(),
                Func::Log => {
                    if values.len() == 1 {
                        values[0].ln()
                    } else {
                        if values[1] <= 0.0 || values[1] == 1.0 {
                            return Err(err(0, "invalid logarithm base"));
                        }
                        values[0].log(values[1])
                    }
                }
                Func::Sin => values[0].sin(),
                Func::Cos => values[0].cos(),
                Func::Abs => values[0].abs(),
                Func::Floor => values[0].floor(),
                Func::Ceil => values[0].ceil(),
                Func::Min => values[0].min(values[1]),
                Func::Max => values[0].max(values[1]),
                Func::RandInt => {
                    let (a, b) = (values[0], values[1]);
                    if a.fract() != 0.0
                        || b.fract() != 0.0
                        || a < i64::MIN as f64
                        || b >= 9223372036854775808.0
                        || a > b
                    {
                        return Err(err(
                            0,
                            "rand(int) requires ordered integer bounds representable as i64",
                        ));
                    }
                    rng.inclusive_int(a as i64, b as i64) as f64
                }
                Func::RandFloat => {
                    let (a, b) = (values[0], values[1]);
                    if a > b {
                        return Err(err(0, "rand(float) lower bound exceeds upper bound"));
                    }
                    a + (b - a) * rng.unit()
                }
            }
        }
    };
    finite(v)
}

struct Parser<'a> {
    source: &'a str,
    offset: usize,
}
impl<'a> Parser<'a> {
    fn ws(&mut self) {
        while self
            .source
            .as_bytes()
            .get(self.offset)
            .is_some_and(|b| b.is_ascii_whitespace())
        {
            self.offset += 1;
        }
    }
    fn peek(&mut self) -> Option<u8> {
        self.ws();
        self.source.as_bytes().get(self.offset).copied()
    }
    fn eat(&mut self, b: u8) -> bool {
        if self.peek() == Some(b) {
            self.offset += 1;
            true
        } else {
            false
        }
    }
    fn expr(&mut self, min_bp: u8) -> Result<Expr, FormulaError> {
        let mut lhs = match self.peek() {
            Some(b'-') => {
                self.offset += 1;
                Expr::UnaryMinus(Box::new(self.expr(7)?))
            }
            Some(b'+') => {
                self.offset += 1;
                self.expr(7)?
            }
            Some(b'(') => {
                self.offset += 1;
                let e = self.expr(0)?;
                if !self.eat(b')') {
                    return Err(err(self.offset, "expected ')'"));
                }
                e
            }
            Some(b'0'..=b'9') | Some(b'.') => self.number()?,
            Some(b'a'..=b'z') | Some(b'A'..=b'Z') | Some(b'_') => self.name_or_call()?,
            _ => return Err(err(self.offset, "expected number, variable, or '('")),
        };
        loop {
            let op = match self.peek() {
                Some(b'+') => (Op::Add, 1, 2, 1),
                Some(b'-') => (Op::Sub, 1, 2, 1),
                Some(b'*') if self.source.as_bytes().get(self.offset + 1) == Some(&b'*') => {
                    (Op::Pow, 9, 9, 2)
                }
                Some(b'*') => (Op::Mul, 3, 4, 1),
                Some(b'/') => (Op::Div, 3, 4, 1),
                _ => break,
            };
            if op.1 < min_bp {
                break;
            }
            self.offset += op.3;
            let rhs = self.expr(op.2)?;
            lhs = Expr::Binary(op.0, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }
    fn number(&mut self) -> Result<Expr, FormulaError> {
        let start = self.offset;
        let bytes = self.source.as_bytes();
        while bytes.get(self.offset).is_some_and(|b| b.is_ascii_digit()) {
            self.offset += 1;
        }
        if bytes.get(self.offset) == Some(&b'.') {
            self.offset += 1;
            while bytes.get(self.offset).is_some_and(|b| b.is_ascii_digit()) {
                self.offset += 1;
            }
        }
        if self.offset == start || &self.source[start..self.offset] == "." {
            return Err(err(start, "invalid number"));
        }
        if matches!(bytes.get(self.offset), Some(b'e' | b'E')) {
            self.offset += 1;
            if matches!(bytes.get(self.offset), Some(b'+' | b'-')) {
                self.offset += 1;
            }
            let digits = self.offset;
            while bytes.get(self.offset).is_some_and(|b| b.is_ascii_digit()) {
                self.offset += 1;
            }
            if self.offset == digits {
                return Err(err(digits, "invalid exponent"));
            }
        }
        let value = self.source[start..self.offset]
            .parse::<f64>()
            .map_err(|_| err(start, "invalid number"))?;
        Ok(Expr::Number(finite(value)?))
    }
    fn name_or_call(&mut self) -> Result<Expr, FormulaError> {
        let start = self.offset;
        while self
            .source
            .as_bytes()
            .get(self.offset)
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
        {
            self.offset += 1;
        }
        let name = &self.source[start..self.offset];
        if !self.eat(b'(') {
            return Ok(Expr::Variable(name.to_owned()));
        }
        let mut args = Vec::new();
        if !self.eat(b')') {
            loop {
                args.push(self.expr(0)?);
                if self.eat(b')') {
                    break;
                }
                if !self.eat(b',') {
                    return Err(err(self.offset, "expected ',' or ')'"));
                }
            }
        }
        let func = match name {
            "sqrt" => Func::Sqrt,
            "cbrt" => Func::Cbrt,
            "log" => Func::Log,
            "sin" => Func::Sin,
            "cos" => Func::Cos,
            "abs" => Func::Abs,
            "floor" => Func::Floor,
            "ceil" => Func::Ceil,
            "min" => Func::Min,
            "max" => Func::Max,
            "rand" => {
                // 'int' and 'float' are mode tokens rather than variables.
                if args.len() != 3 {
                    return Err(err(start, "rand(mode, low, high) expects 3 arguments"));
                }
                let mode = match &args[0] {
                    Expr::Variable(name) => name.as_str(),
                    _ => "",
                };
                let func = match mode {
                    "int" => Func::RandInt,
                    "float" => Func::RandFloat,
                    _ => return Err(err(start, "rand mode must be 'int' or 'float'")),
                };
                args.remove(0);
                func
            }
            _ => return Err(err(start, format!("unknown function '{name}'"))),
        };
        let expected = match func {
            Func::Log => (1, 2),
            Func::Min | Func::Max | Func::RandInt | Func::RandFloat => (2, 2),
            _ => (1, 1),
        };
        if !(expected.0..=expected.1).contains(&args.len()) {
            return Err(err(
                start,
                format!(
                    "function '{name}' expects {}..={} argument(s)",
                    expected.0, expected.1
                ),
            ));
        }
        Ok(Expr::Call(func, args))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn eval(s: &str, vars: &[(&str, f64)]) -> f64 {
        let vars: std::collections::BTreeMap<String, f64> =
            vars.iter().map(|(a, b)| (a.to_string(), *b)).collect();
        Formula::compile(s)
            .unwrap()
            .evaluate(&vars, &mut Random::new(123))
            .unwrap()
    }
    #[test]
    fn peashooter_expression() {
        assert_eq!(
            eval(
                "20 + level * 0.8 + (40 + level) * mint",
                &[("level", 5.), ("mint", 1.)]
            ),
            69.
        );
    }
    #[test]
    fn operator_precedence_and_power() {
        assert_eq!(eval("2 + 3 * 4 ** 2", &[]), 50.);
        assert_eq!(eval("2 ** 3 ** 2", &[]), 512.);
        assert_eq!(eval("-2 ** 2", &[]), -4.);
    }
    #[test]
    fn math_functions() {
        assert_eq!(eval("sqrt(81) + cbrt(27) + log(100,10)", &[]), 14.);
        assert!(eval("sin(0) + cos(0)", &[]) == 1.);
    }
    #[test]
    fn dependency_tracking() {
        let f = Formula::compile("level * 2 + rand(int, 1, 4)").unwrap();
        assert_eq!(
            f.dependencies()
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["level"]
        );
        assert!(f.uses_random());
    }
    #[test]
    fn seeded_random_repeatable_and_bounded() {
        let f = Formula::compile("rand(int, 1, 4)").unwrap();
        let vars = std::collections::BTreeMap::<String, f64>::new();
        let mut a = Random::new(97);
        let mut b = Random::new(97);
        for _ in 0..2000 {
            let x = f.evaluate(&vars, &mut a).unwrap();
            assert!((1.0..=4.0).contains(&x));
            assert_eq!(x, f.evaluate(&vars, &mut b).unwrap());
        }
    }
    #[test]
    fn formula_errors_are_controlled() {
        for s in ["", "2 +", "sqrt(", "nope(2)", "rand(int, 2)", "2 ** ** 3"] {
            assert!(Formula::compile(s).is_err(), "{s}");
        }
        let vars = std::collections::BTreeMap::<String, f64>::new();
        for s in ["sqrt(-1)", "log(0)", "3 / 0", "rand(int, 4, 2)", "missing"] {
            assert!(
                Formula::compile(s)
                    .unwrap()
                    .evaluate(&vars, &mut Random::new(3))
                    .is_err(),
                "{s}"
            );
        }
    }
}
