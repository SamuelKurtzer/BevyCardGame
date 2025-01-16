use bevy::app::{App, Startup, Update};



fn main() {
    println!("Hello world");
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