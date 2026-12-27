use std::fmt;

/// The reason why a STEP file could not be used.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum StepError {
    /// The content is not a STEP file, or it is damaged.
    NotAStepFile(String),
    /// The file has no solid. It can have open surfaces or triangles.
    NoSolid,
    /// Some faces are free surfaces, and these are not supported yet.
    FreeSurfaces {
        /// The number of these faces in the solid.
        faces: usize,
    },
    /// A face cannot be used.
    BadFace {
        /// The name of the face in the file.
        face: String,
        reason: &'static str,
    },
    /// A part of the file cannot be read, and a solid can need it.
    BadEntity {
        /// The number of the entity in the file.
        id: u64,
        reason: String,
    },
    /// The place of a part in an assembly cannot be read.
    BadPlacement,
    /// The file has too many parts, or a part contains itself.
    TooManyParts,
    /// The faces of a solid do not close it.
    NotClosed,
    /// A solid is empty, much too thin, or its size is not possible.
    Unusable,
}

impl fmt::Display for StepError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotAStepFile(reason) => write!(f, "this is not a STEP file: {reason}"),
            Self::NoSolid => write!(
                f,
                "the file has no solid, only solids with exact faces are read"
            ),
            Self::FreeSurfaces { faces } => write!(
                f,
                "a solid has {faces} faces that are free surfaces (B-splines or others), \
                 and these are not supported yet"
            ),
            Self::BadFace { face, reason } => {
                write!(f, "the face {face} cannot be used: {reason}")
            }
            Self::BadEntity { id, reason } => {
                write!(f, "the part #{id} of the file cannot be read: {reason}")
            }
            Self::BadPlacement => {
                write!(f, "the place of a part in the assembly cannot be read")
            }
            Self::TooManyParts => {
                write!(f, "the file has too many parts, or a part contains itself")
            }
            Self::NotClosed => write!(f, "the faces of a solid do not close it"),
            Self::Unusable => write!(f, "a solid is empty, too thin, or its size is not possible"),
        }
    }
}

impl std::error::Error for StepError {}
