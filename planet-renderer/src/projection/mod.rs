pub mod catalog;
pub mod transition;

pub use transition::ProjectionManager;

/// Coordinate as [longitude, latitude] in degrees
pub type Coord = [f64; 2];

// Projection trait and implementations removed as they were unused.

/// Available projection types
#[repr(u8)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProjectionType {
    Orthographic = 0,
    Mercator = 1,
    Stereographic = 2,
    EqualEarth = 3,
    WinkelTripel = 4,
    Miller = 5,
    Mollweide = 6,
    Sinusoidal = 7,
    Equirectangular = 8,
    GallPeters = 9,
    EckertIV = 10,
    Robinson = 11,
    Aitoff = 12,
    Hammer = 13,
    KavrayskiyVII = 14,
    WagnerVI = 15,
    Bonne = 16,
}

impl ProjectionType {
    pub fn is_cylindrical(&self) -> bool {
        match self {
            ProjectionType::Mercator
            | ProjectionType::Miller
            | ProjectionType::Equirectangular
            | ProjectionType::GallPeters => true,
            _ => false,
        }
    }
}
