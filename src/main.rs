use std::time::Duration;

mod cards;
use cards::{CardValue, Cards};

mod game_state;
mod game_events;


use bevy::{
    color::palettes::css::WHITE, prelude::*, time::common_conditions::on_timer,
    window::WindowResolution,
};
use itertools::Itertools;
use rand::{prelude::random, seq::SliceRandom, thread_rng};


#[derive(Component)]
struct Deck;

#[derive(Component)]
struct Hand;

#[derive(Component)]
struct Discard;


fn spawn_hand(mut commands: Commands) {
    commands.spawn((Deck, Cards::standard_deck()));
    commands.spawn((Hand, Cards::new()));
    commands.spawn((Discard, Cards::new()));
}

fn shuffle_and_deal(
    mut decks_query: Query<&mut Cards, (With<Deck>, Without<Hand>)>,
    mut hands_query: Query<&mut Cards, (With<Hand>, Without<Deck>)>) {
    if let Some(mut deck) = decks_query.iter_mut().next() {
        // Shuffle cards
        *deck = deck.clone().shuffle();
        for mut hand in hands_query.iter_mut() {
            (*hand, *deck) = deck.clone().deal(5);
        }
    }
}

fn print_hand(cards_query: Query<(&Cards)>)
{
    for cards in cards_query.iter() {
        println!("{}", cards);
    }
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2dBundle::default());
}

fn main() {
    App::new()
        .add_systems(Startup, (setup_camera, (spawn_hand, shuffle_and_deal).chain()))
        .add_systems(Update, (print_hand))
        // .add_plugins(DefaultPlugins.set(WindowPlugin {
        //     primary_window: Some(Window {
        //         resolution: WindowResolution::new(1920.0, 1080.0)
        //             .with_scale_factor_override(1.0),
        //         title: "Cards!".to_string(),
        //         ..default()
        //     }),
        //     ..default()
        // }))
        .run();
}
