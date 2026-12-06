pub const OPEN_IMAGE: &str = "open-image";
pub const NEW_DOCUMENT: &str = "new-document";
pub const EXPORT_PNG: &str = "export-png";
pub const UNDO: &str = "undo";
pub const REDO: &str = "redo";
pub const TOGGLE_UI: &str = "toggle-ui";
pub const ZOOM_IN: &str = "zoom-in";
pub const ZOOM_OUT: &str = "zoom-out";
pub const ZOOM_ACTUAL: &str = "zoom-actual";
pub const ZOOM_FIT: &str = "zoom-fit";
pub const ROTATE_RESET: &str = "rotate-reset";
pub const EXIT: &str = "exit";
pub const ROTATE_LEFT: &str = "rotate-left";
pub const ROTATE_RIGHT: &str = "rotate-right";
pub const TOOL_PAN: &str = "tool-pan";
pub const TOOL_BRUSH: &str = "tool-brush";
pub const TOGGLE_ACTION: &str = "toggle-action";

pub mod app {
    use const_format::concatcp;

    const APP_PREFIX: &str = "app.";
    pub const EXIT: &str = concatcp!(APP_PREFIX, super::EXIT);
    pub const OPEN_IMAGE: &str = concatcp!(APP_PREFIX, super::OPEN_IMAGE);
    pub const NEW_DOCUMENT: &str = concatcp!(APP_PREFIX, super::NEW_DOCUMENT);
    pub const EXPORT_PNG: &str = concatcp!(APP_PREFIX, super::EXPORT_PNG);
    pub const UNDO: &str = concatcp!(APP_PREFIX, super::UNDO);
    pub const REDO: &str = concatcp!(APP_PREFIX, super::REDO);
    pub const TOGGLE_UI: &str = concatcp!(APP_PREFIX, super::TOGGLE_UI);
    pub const ZOOM_IN: &str = concatcp!(APP_PREFIX, super::ZOOM_IN);
    pub const ZOOM_OUT: &str = concatcp!(APP_PREFIX, super::ZOOM_OUT);
    pub const ZOOM_ACTUAL: &str = concatcp!(APP_PREFIX, super::ZOOM_ACTUAL);
    pub const ZOOM_FIT: &str = concatcp!(APP_PREFIX, super::ZOOM_FIT);
    pub const ROTATE_RESET: &str = concatcp!(APP_PREFIX, super::ROTATE_RESET);
    pub const ROTATE_LEFT: &str = concatcp!(APP_PREFIX, super::ROTATE_LEFT);
    pub const ROTATE_RIGHT: &str = concatcp!(APP_PREFIX, super::ROTATE_RIGHT);

    pub const TOGGLE_ACTION: &str = concatcp!(APP_PREFIX, super::TOGGLE_ACTION);
}
