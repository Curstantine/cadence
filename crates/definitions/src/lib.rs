#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[cfg(feature = "player")]
mod player;

#[cfg(feature = "player")]
pub use player::RepeatMode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum ViewMode {
    #[default]
    List,
    Tile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum SortDirection {
    #[default]
    Ascending,
    Descending,
}
