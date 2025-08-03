use crate::engine::constants::*;
use crate::engine::physics::game_object::PhysicsObject;
use crate::engine::physics::physics_addition::PhysicsAddition;
use crate::engine::scene_general::*;
use crate::engine::timer::Timer;
use rand::Rng;
use raylib::prelude::Vector2;

/// This function is called once when the scene is constructed
pub fn setup(default_scene: &mut Scene) {
    println!("Hello world! from setup");

    // this is how to add an object
    default_scene
        .game_objects
        .push(PhysicsObject::new(Vector2::new(100., 100.), 2000.));

    // add the 4 walls
    default_scene
        .game_objects
        .extend(PhysicsObject::generate_walls());

    // add some default static test objects
    default_scene
        .game_objects
        .extend(PhysicsObject::generate_ground_objects());
}

/// This function is called every frame
/// What you get: the scene object as well as the time passed since the last frame in seconds
pub fn frame(scene: &mut Scene, delta_time: f32) {
    let mut rng = rand::rng();

    // create a new object with the position of the mouse if the mouse is clicked
    if scene.mouse_clicked() {
        let mut obj: PhysicsObject =
            PhysicsObject::new(scene.mouse_pos(), rng.random::<f32>() * 3000.);

        if let PhysicsAddition::Dynamic { ref mut vel, .. } = obj.physics {
            *vel = Vector2::new(0., 0.);
        }
        scene.add_game_object(obj);
    }

    // if no timer is running, create one
    if scene.timers.is_empty() {
        spawn_one_timer(scene);
    }
}

/// This is a functions provided as a demonstration how to use this engine.
/// If called, it creates and adds a new physics object to the scene with a random shape, mass and position
fn spawn_random(scene: &mut Scene) {
    let mut rng = rand::rng();
    let (pos_x, pos_y) = rng.random::<(f32, f32)>();
    let mass: f32 = rng.random_range(1000. ..2000.);
    let vel: Vector2 = Vector2::new(0., 0.);

    let mut obj: PhysicsObject =
        PhysicsObject::new(Vector2::new(pos_x * WIDTH_F, pos_y * HEIGHT_F), mass);
    if let PhysicsAddition::Dynamic {
        vel: ref mut vel_r, ..
    } = obj.physics
    {
        *vel_r = vel;
    }

    scene.add_game_object(obj);
}

/// This is a functions provided as a demonstration how to use this engine.
/// If spawns a timer that causes the "spawn_random" function to be called after 1 second
fn spawn_one_timer(scene: &mut Scene) {
    Timer::new_after_seconds(
        scene,
        Box::new(|scene: &mut Scene| {
            spawn_random(scene);
        }),
        1.,
    );
    println!("successfully added timer!");
}
