use std::fmt;

/// Why a profile cannot be made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// There are fewer than two points.
    Points,
    /// The rate of this point is negative, infinite or not a number. The first point is 0.
    Rate(usize),
    /// This point is before the previous one.
    Order(usize),
    /// The rates are so high that the number of arrivals is not finite.
    TooMany,
    /// The factor is negative, infinite or not a number.
    Factor,
    /// This arrival of a log is not before its end. The first one is 0.
    Outside(usize),
    /// A log cannot be divided into 0 parts.
    Parts,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Points => write!(f, "a profile needs at least two points"),
            Self::Rate(point) => {
                write!(f, "the rate of point {point} is negative or not finite")
            }
            Self::Order(point) => write!(f, "point {point} is before the previous one"),
            Self::TooMany => write!(f, "the number of arrivals is not finite"),
            Self::Factor => write!(f, "the factor is negative or not finite"),
            Self::Outside(arrival) => {
                write!(f, "arrival {arrival} is not before the end of the log")
            }
            Self::Parts => write!(f, "a log cannot be divided into 0 parts"),
        }
    }
}

impl std::error::Error for Error {}
