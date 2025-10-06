use std::collections::HashMap;
use crate::game_events::{player_details::{PlayerDetails, PlayerId}, GameEvent};

#[derive(Default, Clone)]
pub struct GameState {
    pub players:  HashMap<PlayerId, PlayerDetails>,
    pub history: Vec<Box<dyn GameEvent>>,
}