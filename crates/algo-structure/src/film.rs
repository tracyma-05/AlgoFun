use algo_steps::scene::{Frame, Scene};

/// Later frames replace the last one. Far more than anyone watches; it only guards the memory.
const MAX_FRAMES: usize = 2000;

/// The frames of the command that is running.
#[derive(Default)]
pub struct Film(Vec<Frame>);

impl Film {
    pub fn add(&mut self, scene: Scene, note: impl Into<String>) {
        if self.0.len() >= MAX_FRAMES {
            self.0.pop();
        }
        self.0.push(Frame { scene, note: note.into() });
    }

    /// Ends with the structure at rest, keeping the last note.
    pub fn finish(&mut self, rest: Scene) -> Vec<Frame> {
        let note = self.0.last().map(|f| f.note.clone()).unwrap_or_default();
        if self.0.last().is_none_or(|f| f.scene != rest) {
            self.add(rest, note);
        }
        std::mem::take(&mut self.0)
    }
}

pub fn unknown() -> String {
    "没有这个操作".to_string()
}

pub fn join(values: impl IntoIterator<Item = impl ToString>) -> String {
    values.into_iter().map(|v| v.to_string()).collect::<Vec<_>>().join(" ")
}
