use std::fmt;

/// The reason why a [`Formula`](crate::Formula) could not be created.
///
/// A position counts the characters of the text, and the first one is 1.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum FormulaError {
    /// The text is too long.
    TooLong,
    /// The formula has too many operations.
    TooManySteps,
    /// Too many parentheses, signs or powers are inside each other.
    TooDeep { position: usize },
    /// The text ends too early.
    UnexpectedEnd,
    /// This character cannot be at this place.
    UnexpectedCharacter { position: usize, character: char },
    /// This name is not a function, a coordinate or a constant.
    UnknownName { position: usize, name: String },
    /// A 2D formula uses `z`.
    NoThirdAxis { position: usize },
    /// This number cannot be read, or it is too large.
    BadNumber { position: usize },
    /// The power is not a whole number, or it is too large.
    BadPower { position: usize },
    /// A function has the wrong number of values.
    WrongCount { position: usize, name: &'static str },
    /// A coordinate of the box is not finite, or `low` is not below `high`.
    InvalidBox,
    /// The box is much too large, much too small, or too far from 0 for its
    /// size.
    BoxOutOfRange,
    /// This square root can get a negative number in the box.
    NegativeRoot { position: usize },
    /// This division can divide by 0 in the box.
    DivisionByZero { position: usize },
    /// This sine or cosine can get a number above 100 million in the box.
    AngleTooLarge { position: usize },
    /// The result of this operation can be too large for an `f64`.
    ResultTooLarge { position: usize },
    /// It is proven that the formula is not negative anywhere in the box.
    NothingInside,
    /// The formula is negative almost nowhere in the box.
    TooThin,
    /// The surface was not found in some cells of the box, and they are too
    /// many or too large to ignore.
    UnclearSurface {
        /// The number of cells.
        cells: usize,
        /// The longest side of the largest one.
        size: f64,
    },
}

impl fmt::Display for FormulaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooLong => write!(
                f,
                "the formula is too long: it can have at most {} characters",
                super::parse::MOST_CHARACTERS
            ),
            Self::TooManySteps => write!(
                f,
                "the formula has too many operations: the most is {}",
                super::parse::MOST_STEPS
            ),
            Self::TooDeep { position } => write!(
                f,
                "too many parentheses, signs or powers are inside each other at character \
                 {position} of the formula"
            ),
            Self::UnexpectedEnd => f.write_str("the formula ends too early"),
            Self::UnexpectedCharacter {
                position,
                character,
            } => {
                write!(
                    f,
                    "unexpected {character:?} at character {position} of the formula"
                )?;
                match character {
                    '*' => f.write_str(": write a power as x^2"),
                    'a'..='z' | '(' | '0'..='9' => {
                        f.write_str(": write a * between two things to multiply them")
                    }
                    _ => Ok(()),
                }
            }
            Self::UnknownName { position, name } => write!(
                f,
                "unknown name {name:?} at character {position} of the formula: use x, y, z, pi, \
                 sqrt, abs, min, max, sin or cos"
            ),
            Self::NoThirdAxis { position } => write!(
                f,
                "z at character {position} of the formula needs a box in 3D"
            ),
            Self::BadNumber { position } => write!(
                f,
                "the number at character {position} of the formula is wrong or too large"
            ),
            Self::BadPower { position } => write!(
                f,
                "the power at character {position} of the formula must be a whole number from \
                 -{most} to {most}: for a square root, use sqrt",
                most = super::parse::LARGEST_POWER
            ),
            Self::WrongCount { position, name } => {
                let count = match *name {
                    "min" | "max" => "2 values or more",
                    _ => "1 value",
                };
                write!(
                    f,
                    "{name} at character {position} of the formula needs {count}"
                )
            }
            Self::InvalidBox => f.write_str(
                "low and high must contain only finite numbers, and each low must be below its \
                 high",
            ),
            Self::BoxOutOfRange => f.write_str(
                "the box is too large, too small, or too far from 0 for its size: use another \
                 unit, or move the shape closer to 0",
            ),
            Self::NegativeRoot { position } => write!(
                f,
                "the square root at character {position} of the formula can get a negative number \
                 in the box: use a smaller box, or write sqrt(max(0, ...))"
            ),
            Self::DivisionByZero { position } => write!(
                f,
                "the division at character {position} of the formula can divide by 0 in the box"
            ),
            Self::AngleTooLarge { position } => write!(
                f,
                "the sine or cosine at character {position} of the formula can get a number above \
                 100 million in the box"
            ),
            Self::ResultTooLarge { position } => write!(
                f,
                "the operation at character {position} of the formula can give a number that is \
                 too large in the box"
            ),
            Self::NothingInside => {
                f.write_str("the shape is empty: the formula is not negative anywhere in the box")
            }
            Self::TooThin => f.write_str(
                "the shape is too thin or too small for the box: the formula is negative almost \
                 nowhere",
            ),
            Self::UnclearSurface { cells, size } => write!(
                f,
                "the surface of the formula is not clear in {cells} cells of the box, with a size \
                 up to {size:.1e}: there it can cross or touch itself, have sheets that are too \
                 close, or be 0 without a change of sign"
            ),
        }
    }
}

impl std::error::Error for FormulaError {}
