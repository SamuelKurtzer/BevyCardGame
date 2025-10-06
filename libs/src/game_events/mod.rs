use player_details::PlayerDetails;
use serde::Serializer;

use crate::game_state::GameState;

pub mod player_details;
pub type PlayerId = u64;

pub trait GameEvent {
    fn verify(self, state: &GameState) -> Result<Self, ()> where Self: Sized;
    fn apply(self, state: GameState) -> GameState;
}

pub enum GameEvents {
    PlayerJoinded(PlayerDetails)
}