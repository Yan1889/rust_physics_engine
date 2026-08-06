# Rust Physics Engine
Create your own physics simulations easily.

## What is it?
A mini physics engine made with `raylib-rs`: Create your own rigid body simulations.

## Demo

https://github.com/user-attachments/assets/2ed32729-d3ce-4a19-b08d-057f58f02597


## How to get started?
1. `git clone https://github.com/Yan1889/rust-game-engine`
2. `cd rust_physics_engine && cargo run`

## How to use?
Here is how the project structure looks like:
+ `src/`
+ + `engine/` - here are is the source code for the engine
+ + `project/` - this will be the root of you files
+ + + `mod.rs`
+ + + `main_project.rs` - your 'main file'
+ + + + `fn setup()` - will be called once, when the program is started 
+ + + + `fn frame()` - will be called every frame, put your logic there

## What can you do with `&mut Scene`?
+ `fn mouse_pos(&self) -> Vector2` (where is the mouse on the screen?)
+ `fn mouse_clicked(&self) -> bool` (was the mouse clicked?)
+ `fn get_key_direction(&self) -> Vector2` (get arrow keys as Vector2)
+ `pub fn get_frame_time(&self) -> f32` (delta time in seconds)
+ `pub fn get_run_time(&self) -> f32` (time since the program started?)
+ `pub fn get_random_value<T: From<i32>>(&self, num: Range<i32>) -> T` (random i32 in range)


## Example `src/project/main_project.rs`
```rust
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

```
