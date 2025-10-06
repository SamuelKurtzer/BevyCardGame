use std::collections::HashMap;

use crate::game_state::GameState;

fn main() {
    let game_state = GameState::default();
    let event = PlayerDetails { id: 1, name: "samuel kurtzer".to_string() };
    let game_state = event.verify(&game_state).unwrap().apply(game_state);
}