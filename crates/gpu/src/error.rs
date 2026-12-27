use std::fmt;

/// The reason why the GPU could not make points.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// This computer has no GPU that can be used. The text is the reason.
    NoGpu(String),
    /// One buffer of this GPU cannot hold so many points.
    TooManyPoints { asked: usize, max: usize },
    /// The GPU has not enough free memory.
    OutOfMemory,
    /// The shape is too large, or too far from 0, for 32-bit numbers.
    ShapeTooLarge,
    /// The polygon has too many vertices for the GPU.
    TooManyVertices { asked: usize, max: usize },
    /// The first block is so high that a seed has no more points.
    EndOfStream,
    /// The output has another length than the points.
    WrongLength { points: usize, output: usize },
    /// The GPU or its driver refused the work, or stopped. The text is the
    /// reason.
    Gpu(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoGpu(why) => write!(f, "no usable GPU: {why}"),
            Self::TooManyPoints { asked, max } => {
                write!(f, "{asked} points asked, but this GPU can hold {max}")
            }
            Self::OutOfMemory => f.write_str("not enough GPU memory"),
            Self::ShapeTooLarge => f.write_str("the shape does not fit in 32-bit numbers"),
            Self::TooManyVertices { asked, max } => {
                write!(
                    f,
                    "the polygon has {asked} vertices, and the GPU takes at most {max}"
                )
            }
            Self::EndOfStream => f.write_str("a seed has no points so far"),
            Self::WrongLength { points, output } => {
                write!(f, "the output holds {output} points, not {points}")
            }
            Self::Gpu(why) => write!(f, "GPU error: {why}"),
        }
    }
}

impl std::error::Error for Error {}
