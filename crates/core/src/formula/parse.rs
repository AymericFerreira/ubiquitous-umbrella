//! Reads the text of a formula.

use std::collections::HashMap;

use super::{
    bounds::Pass,
    error::FormulaError,
    interval::Interval,
    steps::{Constant, Op, Steps, MOST_PLACES},
};

pub(super) const MOST_CHARACTERS: usize = 10_000;
pub(super) const MOST_STEPS: usize = 1000;
/// The most parentheses, signs and powers inside each other. Each level uses
/// some memory of the thread.
const MOST_LEVELS: usize = 100;
pub(super) const LARGEST_POWER: u32 = 100;

/// The constants get this many places until the end. Then the places that
/// nobody uses go away.
const ROOM: usize = 1000;
const _: () = assert!(3 + ROOM + MOST_STEPS + 2 <= MOST_PLACES);

const NAMES: [&str; 3] = ["x", "y", "z"];

/// Reads a formula with 2 or 3 coordinates.
pub(super) fn parse(text: &str, axes: usize) -> Result<Steps, FormulaError> {
    let characters: Vec<char> = text.chars().take(MOST_CHARACTERS + 1).collect();
    if characters.len() > MOST_CHARACTERS {
        return Err(FormulaError::TooLong);
    }
    let mut parser = Parser {
        characters,
        next: 0,
        levels: 0,
        axes,
        constants: Vec::new(),
        ops: Vec::new(),
        positions: Vec::new(),
        places: HashMap::new(),
    };
    let result = parser.sum()?;
    if parser.peek().is_some() {
        return Err(parser.unexpected());
    }
    parser.constants.resize(
        ROOM,
        Constant {
            value: 0.0,
            bounds: Interval::ZERO,
        },
    );
    let Parser {
        constants,
        ops,
        positions,
        ..
    } = parser;
    Ok(Steps::new(axes, constants, ops, positions, result).choose(|_| None))
}

struct Parser {
    characters: Vec<char>,
    /// The next character to read.
    next: usize,
    levels: usize,
    axes: usize,
    constants: Vec<Constant>,
    ops: Vec<Op>,
    positions: Vec<u32>,
    /// The place of each operation. The same operation is done only once.
    places: HashMap<Op, u16>,
}

impl Parser {
    /// Returns the next character that is not a space.
    fn peek(&mut self) -> Option<char> {
        while self.characters.get(self.next)?.is_whitespace() {
            self.next += 1;
        }
        self.characters.get(self.next).copied()
    }

    fn take(&mut self, wanted: char) -> bool {
        let is_there = self.peek() == Some(wanted);
        self.next += usize::from(is_there);
        is_there
    }

    fn expect(&mut self, wanted: char) -> Result<(), FormulaError> {
        if self.take(wanted) {
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    /// The position of the next character, counted from 1.
    fn position(&mut self) -> usize {
        self.peek();
        self.next + 1
    }

    fn unexpected(&mut self) -> FormulaError {
        match self.peek() {
            Some(character) => FormulaError::UnexpectedCharacter {
                position: self.next + 1,
                character,
            },
            None => FormulaError::UnexpectedEnd,
        }
    }

    fn sum(&mut self) -> Result<u16, FormulaError> {
        let mut sum = self.product()?;
        loop {
            let position = self.position();
            sum = if self.take('+') {
                let other = self.product()?;
                // The same sum in another order is the same step.
                self.add(Op::Add(sum.min(other), sum.max(other)), position)?
            } else if self.take('-') {
                let other = self.product()?;
                self.add(Op::Sub(sum, other), position)?
            } else {
                return Ok(sum);
            };
        }
    }

    fn product(&mut self) -> Result<u16, FormulaError> {
        let mut product = self.signed()?;
        loop {
            let position = self.position();
            product = if self.take('*') {
                let other = self.signed()?;
                self.multiply(product, other, position)?
            } else if self.take('/') {
                let other = self.signed()?;
                self.add(Op::Div(product, other), position)?
            } else {
                return Ok(product);
            };
        }
    }

    /// Reads something that can start with a sign. A power is stronger than a
    /// sign: `-x^2` is `-(x^2)`.
    fn signed(&mut self) -> Result<u16, FormulaError> {
        let position = self.position();
        self.levels += 1;
        if self.levels > MOST_LEVELS {
            return Err(FormulaError::TooDeep { position });
        }
        let result = if self.take('-') {
            let value = self.signed()?;
            self.add(Op::Neg(value), position)?
        } else if self.take('+') {
            self.signed()?
        } else {
            self.power()?
        };
        self.levels -= 1;
        Ok(result)
    }

    fn power(&mut self) -> Result<u16, FormulaError> {
        let base = self.atom()?;
        let position = self.position();
        if !self.take('^') {
            return Ok(base);
        }
        let place_of_power = self.position();
        let power = self.signed()?;
        let wrong = FormulaError::BadPower {
            position: place_of_power,
        };
        let power = self.constant(power).ok_or(wrong.clone())?.value;
        let size = power.abs();
        if !(size <= f64::from(LARGEST_POWER) && size.floor() == size) {
            return Err(wrong);
        }
        let result = self.whole_power(base, size as u32, position)?;
        if power < 0.0 {
            let one = self.number(1.0, Interval::point(1.0))?;
            return self.add(Op::Div(one, result), position);
        }
        Ok(result)
    }

    fn whole_power(&mut self, base: u16, power: u32, position: usize) -> Result<u16, FormulaError> {
        match power {
            0 => self.number(1.0, Interval::point(1.0)),
            1 => Ok(base),
            _ => {
                let half = self.whole_power(base, power / 2, position)?;
                let square = self.add(Op::Square(half), position)?;
                if power.is_multiple_of(2) {
                    Ok(square)
                } else {
                    self.multiply(square, base, position)
                }
            }
        }
    }

    fn multiply(&mut self, a: u16, b: u16, position: usize) -> Result<u16, FormulaError> {
        // The bounds of a square are better than those of a product.
        if a == b {
            self.add(Op::Square(a), position)
        } else {
            self.add(Op::Mul(a.min(b), a.max(b)), position)
        }
    }

    fn atom(&mut self) -> Result<u16, FormulaError> {
        match self.peek() {
            Some('(') => {
                self.next += 1;
                let value = self.sum()?;
                self.expect(')')?;
                Ok(value)
            }
            Some('0'..='9' | '.') => self.literal(),
            Some('a'..='z' | 'A'..='Z' | '_') => self.name(),
            _ => Err(self.unexpected()),
        }
    }

    fn literal(&mut self) -> Result<u16, FormulaError> {
        let start = self.next;
        let digits = |parser: &mut Self| {
            while parser.at(0).is_some_and(|c| c.is_ascii_digit()) {
                parser.next += 1;
            }
        };
        digits(self);
        if self.at(0) == Some('.') {
            self.next += 1;
            digits(self);
        }
        if matches!(self.at(0), Some('e' | 'E')) {
            let has_sign = matches!(self.at(1), Some('+' | '-'));
            if self
                .at(1 + usize::from(has_sign))
                .is_some_and(|c| c.is_ascii_digit())
            {
                self.next += 1 + usize::from(has_sign);
                digits(self);
            }
        }
        let text: String = self.characters[start..self.next].iter().collect();
        match text.parse::<f64>() {
            Ok(value) if value.is_finite() => self.number(value, Interval::point(value)),
            _ => Err(FormulaError::BadNumber {
                position: start + 1,
            }),
        }
    }

    fn at(&self, distance: usize) -> Option<char> {
        self.characters.get(self.next + distance).copied()
    }

    fn name(&mut self) -> Result<u16, FormulaError> {
        let position = self.next + 1;
        let is_part = |c: &char| c.is_ascii_alphanumeric() || *c == '_';
        let name: String = self.characters[self.next..]
            .iter()
            .take_while(|c| is_part(c))
            .collect();
        self.next += name.len();
        if let Some(axis) = NAMES.iter().position(|axis| *axis == name) {
            return if axis < self.axes {
                Ok(axis as u16)
            } else {
                Err(FormulaError::NoThirdAxis { position })
            };
        }
        if name == "pi" {
            let pi = std::f64::consts::PI;
            return self.number(pi, Interval::new(pi.next_down(), pi.next_up()));
        }
        let functions = ["sqrt", "abs", "min", "max", "sin", "cos"];
        let Some(name) = functions.into_iter().find(|function| *function == name) else {
            return Err(FormulaError::UnknownName { position, name });
        };
        self.expect('(')?;
        let mut values = vec![self.sum()?];
        while self.take(',') {
            values.push(self.sum()?);
        }
        self.expect(')')?;
        let has_many = matches!(name, "min" | "max");
        if has_many != (values.len() > 1) {
            return Err(FormulaError::WrongCount { position, name });
        }
        let a = values[0];
        match name {
            "sqrt" => self.add(Op::Sqrt(a), position),
            "abs" => self.add(Op::Abs(a), position),
            "sin" => self.add(Op::Sin(a), position),
            "cos" => {
                // The cosine is just after the sine. For a constant, it is
                // another constant.
                let sin = self.add(Op::Sin(a), position)?;
                if self.constant(a).is_some() && self.constant(sin).is_some() {
                    self.add(Op::Cos(a), position)
                } else {
                    Ok(sin + 1)
                }
            }
            _ => values[1..].iter().try_fold(a, |a, &b| {
                if a == b {
                    return Ok(a);
                }
                let op = if name == "min" {
                    Op::Min(a, b)
                } else {
                    Op::Max(a, b)
                };
                self.add(op, position)
            }),
        }
    }

    fn constant(&self, place: u16) -> Option<Constant> {
        let index = (place as usize).checked_sub(self.axes)?;
        self.constants.get(index).copied()
    }

    fn number(&mut self, value: f64, bounds: Interval) -> Result<u16, FormulaError> {
        let constants = &mut self.constants;
        let is_same = |c: &Constant| c.value.to_bits() == value.to_bits() && c.bounds == bounds;
        let index = constants.iter().position(is_same).unwrap_or_else(|| {
            constants.push(Constant { value, bounds });
            constants.len() - 1
        });
        if index >= ROOM {
            return Err(FormulaError::TooManySteps);
        }
        Ok((self.axes + index) as u16)
    }

    fn add(&mut self, op: Op, position: usize) -> Result<u16, FormulaError> {
        let (a, b) = op.inputs();
        if let (Some(a), Some(b)) = (self.constant(a), self.constant(b.unwrap_or(a))) {
            if let Some(result) = fold(op, a, b) {
                return self.number(result.value, result.bounds);
            }
        }
        if let Some(place) = self.places.get(&op) {
            return Ok(*place);
        }
        let ops = &mut self.ops;
        let place = (self.axes + ROOM + ops.len()) as u16;
        ops.push(op);
        self.positions.push(position as u32);
        if let Op::Sin(a) = op {
            ops.push(Op::Cos(a));
            self.positions.push(position as u32);
        }
        if ops.len() > MOST_STEPS {
            return Err(FormulaError::TooManySteps);
        }
        self.places.insert(op, place);
        Ok(place)
    }
}

/// Does an operation on two constants. Returns nothing when it has no result.
/// Then the step stays in the list, and gives an error later.
fn fold(op: Op, a: Constant, b: Constant) -> Option<Constant> {
    let is_cos = matches!(op, Op::Cos(_));
    let op = match op {
        Op::Add(..) => Op::Add(0, 1),
        Op::Sub(..) => Op::Sub(0, 1),
        Op::Mul(..) => Op::Mul(0, 1),
        Op::Div(..) => Op::Div(0, 1),
        Op::Min(..) => Op::Min(0, 1),
        Op::Max(..) => Op::Max(0, 1),
        Op::Neg(_) => Op::Neg(0),
        Op::Square(_) => Op::Square(0),
        Op::Sqrt(_) => Op::Sqrt(0),
        Op::Abs(_) => Op::Abs(0),
        Op::Sin(_) | Op::Cos(_) => Op::Sin(0),
    };
    let mut ops = vec![op];
    if op == Op::Sin(0) {
        ops.push(Op::Cos(0));
    }
    let positions = vec![0; ops.len()];
    let steps = Steps::new(0, vec![a, b], ops, positions, 2 + u16::from(is_cos));
    let mut pass = Pass::<0>::default();
    let bounds = pass.run(&steps, &[[]; 2]).ok()?.value;
    let value = steps.value::<0>([]);
    (value.is_finite() && bounds.is_finite()).then_some(Constant { value, bounds })
}
