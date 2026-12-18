use ratatui::style::Color;

/// Shorthand for a truecolor value written as `0xRRGGBB`.
const fn h(hex: u32) -> Color {
    Color::Rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

#[derive(Clone)]
pub struct Theme {
    pub name: String,
    // Background color (None means transparent/terminal default)
    pub background: Option<Color>,
    // Title colors
    pub title_try: Color,
    pub title_rs: Color,
    // Search box
    pub search_title: Color,
    pub search_border: Color,
    // Folder box
    pub folder_title: Color,
    pub folder_border: Color,
    // Disk box
    pub disk_title: Color,
    pub disk_border: Color,
    // Preview box
    pub preview_title: Color,
    pub preview_border: Color,
    // Legends box
    pub legends_title: Color,
    pub legends_border: Color,
    // List colors
    pub list_date: Color,
    pub list_highlight_bg: Color,
    pub list_highlight_fg: Color,
    pub list_match_fg: Color,
    pub list_selected_fg: Color,
    // Helpers/status bar
    pub helpers_colors: Color,
    pub status_message: Color,
    // Popup colors
    pub popup_bg: Color,
    pub popup_text: Color,
    // Icon colors
    pub icon_rust: Color,
    pub icon_maven: Color,
    pub icon_flutter: Color,
    pub icon_go: Color,
    pub icon_python: Color,
    pub icon_mise: Color,
    pub icon_worktree: Color,
    pub icon_worktree_lock: Color,
    pub icon_gitmodules: Color,
    pub icon_git: Color,
    pub icon_folder: Color,
    pub icon_file: Color,
}

impl Default for Theme {
    fn default() -> Self {
        Self::default_theme()
    }
}

/// Declare a theme constructor from its 12-color palette plus optional
/// per-field overrides. Positional arguments are listed in the doc comment
/// on `from_palette`; overrides use `field: value`.
macro_rules! theme {
    ($fn_name:ident, $name:literal, $bg:expr,
     [$($p:expr),* $(,)?],
     [$($field:ident: $value:expr),* $(,)?]) => {
        pub fn $fn_name() -> Self {
            Self {
                $($field: $value,)*
                ..Self::from_palette($name, $bg, [$($p),*])
            }
        }
    };
}

impl Theme {
    /// Build a theme from a palette using the standard role mapping.
    ///
    /// Palette order: accent1 (title_try, preview_title, icon_flutter),
    /// accent2 (title_rs, popup_text, icon_maven, icon_git), warm (search_title,
    /// list_match_fg, icon_rust, icon_mise), cool (icon_go), green
    /// (folder_title, icon_worktree), yellow (disk_title, status_message,
    /// icon_python, icon_folder), purple (legends_title, icon_gitmodules),
    /// overlay (all borders, helpers_colors), subtext (list_date,
    /// icon_worktree_lock, icon_file), surface (list_highlight_bg), text
    /// (list_highlight_fg), base (popup_bg).
    fn from_palette(name: &str, background: Option<Color>, p: [Color; 12]) -> Self {
        let [
            accent1,
            accent2,
            warm,
            cool,
            green,
            yellow,
            purple,
            overlay,
            subtext,
            surface,
            text,
            base,
        ] = p;
        Self {
            name: name.to_string(),
            background,
            title_try: accent1,
            title_rs: accent2,
            search_title: warm,
            search_border: overlay,
            folder_title: green,
            folder_border: overlay,
            disk_title: yellow,
            disk_border: overlay,
            preview_title: accent1,
            preview_border: overlay,
            legends_title: purple,
            legends_border: overlay,
            list_date: subtext,
            list_highlight_bg: surface,
            list_highlight_fg: text,
            list_match_fg: warm,
            list_selected_fg: text,
            helpers_colors: overlay,
            status_message: yellow,
            popup_bg: base,
            popup_text: accent2,
            icon_rust: warm,
            icon_maven: accent2,
            icon_flutter: accent1,
            icon_go: cool,
            icon_python: yellow,
            icon_mise: warm,
            icon_worktree: green,
            icon_worktree_lock: subtext,
            icon_gitmodules: purple,
            icon_git: accent2,
            icon_folder: yellow,
            icon_file: subtext,
        }
    }

    theme![default_theme, "Default", None,
        [h(0x89b4fa), h(0xf38ba8), h(0xfab387), h(0x00add8), h(0xa6e3a1), h(0xf9e2af),
         h(0xcba6f7), h(0x9399b2), h(0xa6adc8), h(0x585b70), h(0xcdd6f4), h(0x1e1e2e)],
        [icon_rust: h(0xe66432), icon_maven: h(0xff9632), icon_flutter: h(0x027bde),
         icon_go: h(0x00add8), icon_python: Color::Yellow, icon_mise: h(0xfab387),
         icon_worktree: h(0x64b464), icon_worktree_lock: Color::White,
         icon_gitmodules: h(0xb482c8), icon_git: h(0xf05032), icon_folder: h(0xf9e2af),
         icon_file: h(0xa6adc8)]
    ];

    theme![
        catppuccin_mocha,
        "Catppuccin Mocha",
        Some(h(0x1e1e2e)),
        [
            h(0x89b4fa),
            h(0xf38ba8),
            h(0xfab387),
            h(0x94e2d5),
            h(0xa6e3a1),
            h(0xf9e2af),
            h(0xcba6f7),
            h(0x9399b2),
            h(0xa6adc8),
            h(0x585b70),
            h(0xcdd6f4),
            h(0x1e1e2e)
        ],
        []
    ];

    theme![catppuccin_macchiato, "Catppuccin Macchiato", Some(h(0x24273a)),
        [h(0x8aadf4), h(0xed8796), h(0xf5a97f), h(0x8bd5ca), h(0xa6da95), h(0xeed49f),
         h(0xc6a0f6), h(0x939ab7), h(0xa5adcb), h(0x5b6078), h(0xcad3f5), h(0x24273a)],
        [title_rs: h(0xee99a0)]
    ];

    theme![dracula, "Dracula", Some(h(0x282a36)),
        [h(0xbd93f9), h(0xff79c6), h(0xffb86c), h(0x8be9fd), h(0x50fa7b), h(0xf1fa8c),
         h(0xbd93f9), h(0x6272a4), h(0x8be9fd), h(0x44475a), h(0xf8f8f2), h(0x282a36)],
        [preview_title: h(0x8be9fd), list_date: h(0x8be9fd), popup_text: h(0xff5555),
         icon_flutter: h(0x8be9fd), icon_go: h(0x8be9fd), icon_file: h(0x8be9fd),
         icon_maven: h(0xff5555), icon_worktree_lock: h(0xf8f8f2)]
    ];

    theme![jetbrains_darcula, "JetBrains Darcula", Some(h(0x2b2b2b)),
        [h(0x4e7cee), h(0xcc7832), h(0xcc7832), h(0x00add8), h(0xffc66d), h(0xffc66d),
         h(0x9876aa), h(0x808080), h(0x808080), h(0x214283), h(0xbbbbbb), h(0x3c3f41)],
        [search_title: h(0x6a8759), list_match_fg: h(0x6a8759), disk_title: h(0xcc7832),
         icon_maven: h(0xffc66d), icon_worktree: h(0x6a8759), icon_worktree_lock: h(0xbbbbbb)]
    ];

    theme![gruvbox_dark, "Gruvbox Dark", Some(h(0x282828)),
        [h(0xfb4934), h(0xfb4934), h(0xfe8019), h(0x83a598), h(0xb8bb26), h(0xfabd2f),
         h(0xd3869b), h(0xa89984), h(0x928374), h(0x504945), h(0xebdbb2), h(0x282828)],
        [title_rs: h(0xfabd2f), search_title: h(0xb8bb26), list_match_fg: h(0xb8bb26),
         folder_title: h(0xfabd2f), disk_title: h(0xfe8019), preview_title: h(0x83a598),
         status_message: h(0xd79921), icon_flutter: h(0x83a598), icon_worktree_lock: h(0xa89984)]
    ];

    theme![nord, "Nord", Some(h(0x2e3440)),
        [h(0x88c0d0), h(0xbf616a), h(0xd08770), h(0x88c0d0), h(0xa3be8c), h(0xebcb8b),
         h(0xb48ead), h(0x4c566a), h(0xd8dee9), h(0x434c5e), h(0xeceff4), h(0x2e3440)],
        [search_title: h(0xa3be8c), list_match_fg: h(0xa3be8c), folder_title: h(0xebcb8b),
         disk_title: h(0xd08770), icon_worktree: h(0xa3be8c)]
    ];

    theme![tokyo_night, "Tokyo Night", Some(h(0x1a1b26)),
        [h(0x7aa2f7), h(0xf7768e), h(0xff9e64), h(0x7dcfff), h(0xe0af68), h(0xe0af68),
         h(0xbb9af7), h(0x565f89), h(0xa9b1d6), h(0x414868), h(0xc0caf5), h(0x1a1b26)],
        [search_title: h(0x9ece6a), list_match_fg: h(0x9ece6a), disk_title: h(0xff9e64),
         preview_title: h(0x7dcfff), icon_flutter: h(0x7dcfff), icon_go: h(0x7dcfff),
         icon_worktree: h(0x9ece6a)]
    ];

    theme![one_dark_pro, "One Dark Pro", Some(h(0x282c34)),
        [h(0x61afef), h(0xe06c75), h(0xd19a66), h(0x56b6c2), h(0x98c379), h(0xe5c07b),
         h(0xc678dd), h(0x5c6370), h(0xabb2bf), h(0x3e4451), h(0xdcdfe4), h(0x282c34)],
        [preview_title: h(0x56b6c2), icon_flutter: h(0x56b6c2), icon_go: h(0x56b6c2)]
    ];

    theme![
        everforest,
        "Everforest",
        Some(h(0x2d3330)),
        [
            h(0x7fbbb3),
            h(0xe67e80),
            h(0xe69875),
            h(0x7fbbb3),
            h(0xa7c080),
            h(0xdbbc7f),
            h(0xd699b6),
            h(0x7f8478),
            h(0xd3c6aa),
            h(0x50584d),
            h(0xd3c6aa),
            h(0x2d3330)
        ],
        []
    ];

    theme![synthwave_84, "SynthWave '84", Some(h(0x261d35)),
        [h(0x36f4f4), h(0xff7eb9), h(0xff8c42), h(0x36f4f4), h(0x72f1b1), h(0xffcb6b),
         h(0xfe4eae), h(0x815ba4), h(0xbbbac9), h(0x392b4b), h(0xffffff), h(0x261d35)],
        [search_title: h(0xffcb6b), list_match_fg: h(0xffcb6b), legends_title: h(0xfe4eae),
         popup_text: h(0xfe4eae), icon_rust: h(0xff8c42), icon_gitmodules: h(0xfe4eae)]
    ];

    theme![oled_true_black, "OLED True Black", Some(h(0x000000)),
        [h(0x00c8ff), h(0xff5064), h(0xffb400), h(0x00c8ff), h(0x00e682), h(0xffdc00),
         h(0xc864ff), h(0x3c3c3c), h(0xb4b4b4), h(0x1e1e1e), h(0xffffff), h(0x000000)],
        [helpers_colors: h(0x646464), icon_rust: h(0xff7832), icon_mise: h(0xffb400)]
    ];

    theme![silver_gray, "Silver Gray", Some(h(0x2f2f2f)),
        [h(0x6495ed), h(0xcd5c5c), h(0xdaa520), h(0xb0c4de), h(0x90ee90), h(0xf0e68c),
         h(0xba55d3), h(0x808080), h(0xc0c0c0), h(0x464646), h(0xf5f5f5), h(0x2f2f2f)],
        [preview_title: h(0xb0c4de), icon_rust: h(0xd2691e), icon_go: h(0xb0c4de)]
    ];

    theme![black_and_white, "Black & White", Some(Color::Black),
        [Color::White, Color::White, Color::White, Color::White, Color::White, Color::White,
         Color::White, Color::Gray, Color::Gray, Color::White, Color::White, Color::Black],
        [icon_mise: Color::Gray, icon_gitmodules: Color::Gray, popup_text: Color::White,
         list_highlight_bg: Color::White, list_highlight_fg: Color::Gray,
         list_selected_fg: Color::Black]
    ];

    theme![matrix, "Matrix", Some(h(0x000a00)),
        [h(0x00ff41), h(0x00c832), h(0x00ff41), h(0x00b42d), h(0x00ff41), h(0x00ff41),
         h(0x00c832), h(0x00641e), h(0x009628), h(0x005019), h(0x00ff41), h(0x000a00)],
        [helpers_colors: h(0x009628), popup_text: h(0x00ff41), icon_maven: h(0x00dc37),
         icon_flutter: h(0x00c832), icon_go: h(0x00b42d), icon_mise: h(0x009628),
         icon_worktree: h(0x00c832), icon_worktree_lock: h(0x007823),
         icon_gitmodules: h(0x00b42d), icon_folder: h(0x00dc37)]
    ];

    theme![tron, "Tron", Some(h(0x000a0f)),
        [h(0x00ffff), h(0xff9600), h(0xff9600), h(0x00dce6), h(0x00ffff), h(0xff9600),
         h(0x00c8dc), h(0x0096b4), h(0x00b4c8), h(0x005064), h(0x00ffff), h(0x000a0f)],
        [search_title: h(0x00ffff), list_match_fg: h(0x00ffff), folder_title: h(0x00ffff),
         legends_title: h(0x00c8dc), popup_text: h(0x00ffff), icon_maven: h(0xff6400),
         icon_go: h(0x00dce6), icon_python: h(0xffc800), icon_worktree: h(0x00ffff),
         icon_worktree_lock: h(0x0096b4), icon_gitmodules: h(0x00c8dc), icon_folder: h(0x00ffff)]
    ];

    theme![monokai_pro, "Monokai Pro", Some(h(0x272822)),
        [h(0xfafafa), h(0xfafafa), h(0xe66432), h(0x00add8), h(0xa6e22d), h(0xfd9727),
         h(0xbd93fa), h(0x4a4944), h(0xa6adc8), h(0x3c3a32), h(0xfafafa), h(0x32322a)],
        [search_title: h(0xfcc407), list_match_fg: h(0xfcc407), preview_title: h(0x66d9f0),
         popup_text: h(0xf92672), icon_maven: h(0xff9632), icon_flutter: h(0x027bde),
         icon_python: h(0xffdc50), icon_mise: h(0xfcc407), icon_git: h(0xf92672),
         icon_folder: h(0xa6e22d), helpers_colors: h(0x75716a)]
    ];

    theme![solarized_dark, "Solarized Dark", Some(h(0x002b36)),
        [h(0x268bd2), h(0xd33682), h(0xcb4b16), h(0x2ca0a0), h(0x859900), h(0xb58900),
         h(0x6c71c4), h(0x586e75), h(0x657b83), h(0x073642), h(0xeee8d5), h(0x002b36)],
        [search_title: h(0x859900), list_match_fg: h(0x859900), folder_title: h(0xb58900),
         disk_title: h(0xcb4b16), preview_title: h(0x268bd2), legends_title: h(0x6c71c4),
         status_message: h(0xcb4b16), icon_rust: h(0xcb4b16), icon_maven: h(0xd33682),
         icon_flutter: h(0x268bd2), icon_go: h(0x2ca0a0), icon_python: h(0xb58900),
         icon_mise: h(0x859900), icon_worktree: h(0x859900), icon_worktree_lock: h(0x657b83),
         icon_gitmodules: h(0x6c71c4), icon_git: h(0xd33682), icon_folder: h(0xb58900),
         icon_file: h(0x657b83)]
    ];

    theme![night_owl, "Night Owl", Some(h(0x0a0e1e)),
        [h(0x61afef), h(0xff756b), h(0xd19a66), h(0x88c0d0), h(0xbbcd88), h(0xe5c07b),
         h(0xc678dd), h(0x556882), h(0x8291a2), h(0x283250), h(0xc5d6e0), h(0x0a0e1e)],
        [search_title: h(0xbbcd88), list_match_fg: h(0xbbcd88), folder_title: h(0xe5c07b),
         disk_title: h(0xd19a66), preview_title: h(0x88c0d0), legends_title: h(0xc678dd),
         popup_text: h(0xff756b), icon_rust: h(0xff756b), icon_maven: h(0xff756b),
         icon_flutter: h(0x88c0d0), icon_go: h(0x88c0d0), icon_python: h(0xe5c07b),
         icon_mise: h(0xbbcd88), icon_worktree: h(0xbbcd88), icon_worktree_lock: h(0x8291a2),
         icon_gitmodules: h(0xc678dd), icon_git: h(0xff756b), icon_folder: h(0xe5c07b),
         icon_file: h(0x8291a2)]
    ];

    theme![gruvbox_material, "Gruvbox Material", Some(h(0x2d2824)),
        [h(0xfb4934), h(0xfbbf24), h(0xfe8019), h(0x83a598), h(0xa6e3a1), h(0xfbbf24),
         h(0xd3869b), h(0xa89984), h(0x928374), h(0x3c3630), h(0xebdbb2), h(0x2d2824)],
        [title_rs: h(0xfbbf24), search_title: h(0xa6e3a1), list_match_fg: h(0xa6e3a1),
         folder_title: h(0xfbbf24), disk_title: h(0xfe8019), preview_title: h(0x83a598),
         legends_title: h(0xd3869b), status_message: h(0xfe8019), popup_text: h(0xd3869b),
         icon_rust: h(0xfb4934), icon_flutter: h(0x83a598), icon_go: h(0x83a598),
         icon_worktree: h(0xa6e3a1), icon_worktree_lock: h(0xa89984),
         icon_gitmodules: h(0xd3869b), icon_folder: h(0xfbbf24)]
    ];

    theme![zenburn, "Zenburn", Some(h(0x303030)),
        [h(0x4682b4), h(0xd6725b), h(0xcc915b), h(0x4682b4), h(0x689747), h(0xcc915b),
         h(0x897b98), h(0x646464), h(0x888888), h(0x3c3c3c), h(0xc0c0c0), h(0x303030)],
        [search_title: h(0x689747), list_match_fg: h(0x689747), folder_title: h(0xcc915b),
         disk_title: h(0xd6725b), preview_title: h(0x4682b4), legends_title: h(0x897b98),
         status_message: h(0xd6725b), popup_text: h(0xd6725b), icon_rust: h(0xd6725b),
         icon_maven: h(0xd6725b), icon_flutter: h(0x4682b4), icon_go: h(0x4682b4),
         icon_python: h(0xcc915b), icon_mise: h(0x689747), icon_worktree: h(0x689747),
         icon_worktree_lock: h(0x888888), icon_gitmodules: h(0x897b98), icon_git: h(0xd6725b),
         icon_folder: h(0xcc915b), icon_file: h(0x888888)]
    ];

    theme![solarized_light, "Solarized Light", Some(h(0xfdf6e3)),
        [h(0x268bd2), h(0xd33682), h(0xcb4b16), h(0x2ca0a0), h(0x859900), h(0xb58900),
         h(0x6c71c4), h(0x939393), h(0x657b83), h(0xeee8d5), h(0x073642), h(0xfdf6e3)],
        [search_title: h(0x859900), list_match_fg: h(0x859900), folder_title: h(0xb58900),
         disk_title: h(0xcb4b16), preview_title: h(0x268bd2), legends_title: h(0x6c71c4),
         status_message: h(0xcb4b16), icon_rust: h(0xcb4b16), icon_maven: h(0xd33682),
         icon_flutter: h(0x268bd2), icon_go: h(0x2ca0a0), icon_python: h(0xb58900),
         icon_mise: h(0x859900), icon_worktree: h(0x859900), icon_worktree_lock: h(0x657b83),
         icon_gitmodules: h(0x6c71c4), icon_git: h(0xd33682), icon_folder: h(0xb58900),
         icon_file: h(0x657b83)]
    ];

    theme![monokai_pro_light, "Monokai Pro Light", Some(h(0xfafaf0)),
        [h(0x323228), h(0x323228), h(0xc85028), h(0x008cb4), h(0x64961e), h(0xc86414),
         h(0x825ab4), h(0xb4afa5), h(0x64645a), h(0xe6e1d2), h(0x323228), h(0xf5f5eb)],
        [search_title: h(0xb4780a), list_match_fg: h(0xb4780a), preview_title: h(0x1478b4),
         popup_text: h(0xb41450), icon_maven: h(0xc87828), icon_flutter: h(0x0264b4),
         icon_python: h(0xb4a03c), icon_mise: h(0xb4780a), icon_git: h(0xb41450),
         icon_folder: h(0x64961e), helpers_colors: h(0x8c8c82)]
    ];

    theme![light_owl, "Light Owl", Some(h(0xfafaf5)),
        [h(0x3c82c8), h(0xc83c32), h(0xb46e46), h(0x4696b4), h(0x788c3c), h(0xaa9650),
         h(0x8c50aa), h(0xa0aab4), h(0x646e78), h(0xdce1eb), h(0x28323c), h(0xfafaf5)],
        [search_title: h(0x788c3c), list_match_fg: h(0x788c3c), folder_title: h(0xaa9650),
         disk_title: h(0xb46e46), preview_title: h(0x4696b4), legends_title: h(0x8c50aa),
         popup_text: h(0xc83c32), icon_rust: h(0xc83c32), icon_maven: h(0xc83c32),
         icon_flutter: h(0x4696b4), icon_go: h(0x4696b4), icon_python: h(0xaa9650),
         icon_mise: h(0x788c3c), icon_worktree: h(0x788c3c), icon_worktree_lock: h(0x646e78),
         icon_gitmodules: h(0x8c50aa), icon_git: h(0xc83c32), icon_folder: h(0xaa9650),
         icon_file: h(0x646e78)]
    ];

    theme![cyberpunk, "Cyberpunk", Some(h(0x0f0f19)),
        [h(0x00ffff), h(0xff0080), h(0xffff00), h(0x00ffff), h(0x00ff80), h(0xffff00),
         h(0xbf00ff), h(0x46465a), h(0x9696aa), h(0x28283c), h(0xf0f0f5), h(0x0f0f19)],
        [title_try: h(0x00ffff), title_rs: h(0xff0080), search_title: h(0xffff00),
         list_match_fg: h(0xffff00), folder_title: h(0xbf00ff), disk_title: h(0xff0080),
         preview_title: h(0x00ffff), legends_title: h(0xbf00ff), status_message: h(0xff0080),
         popup_text: h(0xff0080), icon_rust: h(0xff0080), icon_maven: h(0x00ffff),
         icon_flutter: h(0x00ffff), icon_go: h(0x00ffff), icon_python: h(0xffff00),
         icon_mise: h(0xffff00), icon_worktree: h(0xbf00ff), icon_worktree_lock: h(0x808080),
         icon_gitmodules: h(0xbf00ff), icon_git: h(0xff0080), icon_folder: h(0xbf00ff),
         icon_file: h(0xb4b4b4)]
    ];

    theme![paper, "Paper", Some(h(0xfaf8f5)),
        [h(0x325096), h(0x000000), h(0x966432), h(0x326478), h(0x326432), h(0x966432),
         h(0x643264), h(0xb4b4b4), h(0x505050), h(0xebe6dc), h(0x1e1e1e), h(0xfaf8f5)],
        [title_try: h(0x000000), title_rs: h(0x000000), search_title: h(0x4664a0),
         list_match_fg: h(0x4664a0), folder_title: h(0x326432), disk_title: h(0x966432),
         preview_title: h(0x505050), legends_title: h(0x643264), popup_text: h(0x000000),
         icon_rust: h(0x963232), icon_maven: h(0x643232), icon_flutter: h(0x325096),
         icon_go: h(0x326478), icon_python: h(0x325078), icon_mise: h(0x4664a0),
         icon_worktree: h(0x326432), icon_worktree_lock: h(0x787878),
         icon_gitmodules: h(0x643264), icon_git: h(0x000000), icon_folder: h(0x326432),
         icon_file: h(0x505050)]
    ];

    theme![hacker, "Hacker", Some(h(0x000a00)),
        [h(0x00ff41), h(0x00ff41), h(0x00ff41), h(0x00ff41), h(0x00ff41), h(0x00ff41),
         h(0x00ff41), h(0x005014), h(0x009628), h(0x00280a), h(0x00ff41), h(0x000a00)],
        [title_try: h(0x00ff41), title_rs: h(0x00ff41), search_title: h(0x00ff41),
         list_match_fg: h(0x00ff41), folder_title: h(0x00ff41), disk_title: h(0x00ff41),
         preview_title: h(0x00ff41), legends_title: h(0x00ff41), status_message: h(0x00ff41),
         popup_text: h(0x00ff41), icon_rust: h(0x00ff41), icon_maven: h(0x00ff41),
         icon_flutter: h(0x00ff41), icon_go: h(0x00ff41), icon_python: h(0x00ff41),
         icon_mise: h(0x00ff41), icon_worktree: h(0x00ff41), icon_worktree_lock: h(0x009628),
         icon_gitmodules: h(0x00ff41), icon_git: h(0x00ff41), icon_folder: h(0x00ff41),
         icon_file: h(0x00ff41)]
    ];

    theme![ubuntu, "Ubuntu", Some(h(0x302a2a)),
        [h(0x545454), h(0x882423), h(0xa65221), h(0x545454), h(0xa65221), h(0xa54f1e),
         h(0x882423), h(0x757575), h(0x757575), h(0x443737), h(0xfafafa), h(0x302a2a)],
        [search_title: h(0xa65221), list_match_fg: h(0xa65221), folder_title: h(0xa54f1e),
         disk_title: h(0xce5c1e), preview_title: h(0x545454), legends_title: h(0x882423),
         status_message: h(0xce5c1e), popup_text: h(0x882423), icon_rust: h(0xce5c1e),
         icon_maven: h(0xa54f1e), icon_flutter: h(0x545454), icon_go: h(0x545454),
         icon_python: h(0xa54f1e), icon_mise: h(0xa65221), icon_worktree: h(0xa65221),
         icon_worktree_lock: h(0x757575), icon_gitmodules: h(0x882423), icon_git: h(0x882423),
         icon_folder: h(0xa54f1e), icon_file: h(0x757575)]
    ];

    theme![man_page, "Man Page", Some(h(0xfafafa)),
        [h(0x00008b), h(0x000000), h(0xb22222), h(0x008b8b), h(0x228b22), h(0x000000),
         h(0x800080), h(0x969696), h(0x646464), h(0xe6e6e6), h(0x000000), h(0xfafafa)],
        [title_try: h(0x000000), title_rs: h(0x000000), search_title: h(0x228b22),
         list_match_fg: h(0x228b22), folder_title: h(0x000000), disk_title: h(0xb22222),
         preview_title: h(0x00008b), legends_title: h(0x800080), status_message: h(0xb22222),
         popup_text: h(0x000000), icon_rust: h(0xb22222), icon_maven: h(0x000000),
         icon_flutter: h(0x00008b), icon_go: h(0x008b8b), icon_python: h(0x000000),
         icon_mise: h(0x228b22), icon_worktree: h(0x228b22), icon_worktree_lock: h(0x646464),
         icon_gitmodules: h(0x800080), icon_git: h(0x000000), icon_folder: h(0x000000),
         icon_file: h(0x646464)]
    ];

    /// Build a list of all available themes.
    pub fn all() -> Vec<Theme> {
        vec![
            Theme::default_theme(),
            Theme::catppuccin_mocha(),
            Theme::catppuccin_macchiato(),
            Theme::dracula(),
            Theme::jetbrains_darcula(),
            Theme::gruvbox_dark(),
            Theme::nord(),
            Theme::tokyo_night(),
            Theme::one_dark_pro(),
            Theme::everforest(),
            Theme::synthwave_84(),
            Theme::oled_true_black(),
            Theme::silver_gray(),
            Theme::black_and_white(),
            Theme::matrix(),
            Theme::tron(),
            Theme::monokai_pro(),
            Theme::solarized_dark(),
            Theme::night_owl(),
            Theme::gruvbox_material(),
            Theme::zenburn(),
            Theme::solarized_light(),
            Theme::monokai_pro_light(),
            Theme::light_owl(),
            Theme::cyberpunk(),
            Theme::paper(),
            Theme::hacker(),
            Theme::ubuntu(),
            Theme::man_page(),
        ]
    }
}
