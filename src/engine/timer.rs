use crate::engine::scene_general::Scene;


pub struct Timer {
    pub start_time: f32,
    pub end_time: f32,
    pub callback: Box<dyn FnOnce(&mut Scene)>,
}

impl Timer {
    pub fn new_after_seconds(scene: &mut Scene, callback: Box<dyn FnOnce(&mut Scene)>, x: f32) {
        let start_time: f32 = scene.get_run_time();
        let end_time: f32 = start_time + x;
        let t = Timer {
            start_time,
            end_time,
            callback,
        };
        scene.timers.push(t);
    }
}