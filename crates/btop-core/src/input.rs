#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    // Navigation
    Up,
    Down,
    Left,
    Right,
    PageUp,
    PageDown,
    Home,
    End,

    // General controls
    Enter,
    Escape,
    Space,
    Tab,
    Backspace,
    Delete,

    // Number keys for box selection
    Number1,
    Number2,
    Number3,
    Number4,
    Number5,
    Number6,
    Number7,
    Number8,
    Number9,
    Number0,

    // Function keys
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,

    // Application actions
    Help,
    Options,
    Quit,
    Pause,
    Reverse,
    MainMenu,
    OptionsMenu,
    SignalMenu,
    Refresh,

    // Process actions
    Expand,
    Collapse,
    Kill,
    Terminate,
    Interrupt,
    Filter,
    FilterProcesses,
    Search,
    TreeView,
    ToggleTree,
    DetailView,
    TogglePerCore,
    PauseProcessList,

    // Sorting
    SortByName,
    SortByPid,
    SortByCpu,
    SortByMem,
    SortByUser,
    SortByState,
    SortByTime,
    SortByThreads,
    SortByDisk,
    SortByNetwork,
    ToggleSortReverse,

    // View toggles
    ToggleBoxCpu,
    ToggleBoxMem,
    ToggleBoxNet,
    ToggleBoxProc,
    ToggleBoxDisk,
    ToggleBoxBattery,
    ToggleBoxGpu,
    ToggleCpu(usize),
    ToggleMemory(usize),
    ToggleNetwork(usize),
    ToggleProcess(usize),
    ToggleGpu(usize),
    ToggleBattery,

    // Mouse (synthetic actions)
    MouseScrollUp,
    MouseScrollDown,
    MouseClick,

    // No-op / unbound
    None,
}
