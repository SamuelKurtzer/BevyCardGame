
use serde::{Deserialize, Serialize};

use crate::game_events::GameEvent;
use crate::game_state::GameState;


#[derive(Clone, Serialize, Deserialize)]
pub struct PlayerDetails {
    pub id: PlayerId,
    pub name: String
}

impl GameEvent for PlayerDetails {
    fn verify(self, state: &GameState) -> Result<PlayerDetails, ()> {
        if state.players.contains_key(&self.id) {
            return Err(())
        }
        Ok(self)
    }

    fn apply(self, state: GameState) -> GameState {
        let mut new_state = state.clone();
        let _ = new_state.players.insert(self.id, PlayerDetails {id: self.id, name: self.name.to_string() });
        new_state.history.push(self.clone_dyn());
        new_state
    }
}