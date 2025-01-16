use std::collections::HashMap;

type PlayerId = u64;

#[derive(Clone)]
pub struct PlayerDetails {
    pub name: String
}

#[derive(Default)]
pub struct GameState {
    pub players:  HashMap<PlayerId, PlayerDetails>,
    pub history: Vec<GameEvent>,
}

impl GameState {
    pub fn reduce(&mut self, event: &GameEvent) {
        use GameEvent::*;
        match event {
            PlayerJoined { player_id, details } => {
                self.players.insert(*player_id, details.clone());
            }
        }
        self.history.push(event.clone());
    }
}

#[derive(Clone)]
pub enum GameEvent {
    PlayerJoined { player_id: PlayerId, details: PlayerDetails },
}

fn main() {
    let mut game_state = GameState::default();
    let event = GameEvent::PlayerJoined { player_id: 1, details: PlayerDetails { name: "Samuel Kurtzer".to_string() } };
    game_state.reduce(&event);
}