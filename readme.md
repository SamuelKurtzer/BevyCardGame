# A basic game of Bolivia

This is intended to be a client server based game of bolivia.

## Resources to pull from

https://herluf-ba.github.io/making-a-turn-based-multiplayer-game-in-rust-01-whats-a-turn-based-game-anyway.html

## Architecture

### Server

Responsible for keeping track of the game state and ensuring fair play

In a game of bolivia this means keeping track of the deck, keeping track of the hands, score boards and discard pile.


### Client

Responsible for displaying game state infomation to the player