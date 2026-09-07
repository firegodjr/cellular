pub enum Message {
    Resize(ScreenCoords),
    Pencil(ScreenCoords),
    Quit,
}

pub struct ScreenCoords {
    pub x: u16,
    pub y: u16,
}
