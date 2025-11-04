#[derive(Debug, Clone)]
pub struct Properties {
    pub image_size: f32,
}

impl Default for Properties {
    fn default() -> Self {
        Self { image_size: 75.0 }
    }
}
