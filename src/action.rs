#[derive(Debug, Clone)]
pub enum Action {
    Tick,
    Render,
    Quit,
    Refresh,
    FocusPanel(Panel),
    Help,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    Map,
    Events,
    Tabs,
}
