use winit::event_loop::ActiveEventLoop;
pub(crate) struct Clipboard;
impl Clipboard {
    pub fn new(_: &ActiveEventLoop) -> Option<Self> { None }
    pub fn set_text(&mut self, _: String) {}
    pub fn text(&mut self) -> Option<String> { None }
}
