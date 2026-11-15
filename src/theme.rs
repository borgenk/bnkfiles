//! The viewer's colours and fixed dimensions, in one place rather than scattered
//! through the code that draws with them.
//!
//! Colours are `0x00RRGGBB` (the top byte is unused: the surface is opaque
//! XRGB8888, and a GPU clear takes the RGB channels only). Dimensions are
//! *logical* pixels, scaled to device pixels through `platform::geom::Scale`, so
//! the chrome is the same physical size on a 100% and a 200% display.

/// The window's panels, each with its own colour. The content is the
/// listing, the grid and the viewer's canvas: what surrounds a picture that
/// does not fill it, what a transparent pixel composites over, and the
/// frame's clear, which every other panel paints over. The sidebar and the
/// inspector are a band level with the header across their tops and a body
/// below it; the status bar runs under the content, and its notification
/// line keeps this colour at the info level.
pub const CONTENT_BG: u32 = 0x0018_181B;
pub const SIDEBAR_TOP_BG: u32 = 0x0018_181B;
pub const SIDEBAR_BG: u32 = 0x0018_181B;
pub const HEADER_BG: u32 = 0x0018_181B;
pub const INSPECTOR_TOP_BG: u32 = 0x0018_181B;
pub const INSPECTOR_BG: u32 = 0x0018_181B;
pub const STATUS_BG: u32 = 0x0018_181B;

/// The line between two panels, a logical pixel wide: a step above them, so
/// the columns read apart without a border drawing the eye.
pub const DIVIDER: u32 = 0x001F_1F23;

/// What is drawn over the content rather than beside it: the help, prompt,
/// menu and debug overlays, and the kind badge on the inspector's preview.
pub const OVERLAY_BG: u32 = 0x0014_1417;
/// A surface a step up from the panels: the filter and command fields, the
/// inspector's picture well, a usage track, the rule under the headings, and the
/// horizon cut into a picture's icon.
pub const SURFACE: u32 = 0x0026_262A;
/// The two squares of the checkerboard behind a picture's transparent parts: a
/// few steps above the panels, so it says "transparent" without drawing
/// the eye away from the picture over it.
pub const CHECKER_LIGHT: u32 = 0x002C_2C30;
pub const CHECKER_DARK: u32 = 0x0022_2226;
pub const GRID_SELECT: u32 = 0x004D_80E6;
/// How wide the ring around a selected or cursor cell is, in logical pixels.
/// It lies outside the cell, in the gap between cells.
pub const GRID_RING: i32 = 2;
/// The ring around a selected cell while the keyboard is in another pane.
pub const GRID_SELECT_IDLE: u32 = 0x004A_5266;
/// The ring around the cell the keyboard is on, when that cell is not selected.
pub const GRID_CURSOR: u32 = 0x0058_5860;
/// The selected row in the detail list.
pub const ROW_SELECT: u32 = 0x0038_4C73;
/// A selected row while the keyboard is in another pane.
pub const ROW_SELECT_IDLE: u32 = 0x0032_3644;
/// The row the keyboard is on, when that row is not selected.
pub const ROW_CURSOR: u32 = 0x002A_2B31;
/// The overlay scrollbar's ink, and how much of it is blended over the panel
/// behind (see `platform::pixel::tint`): the resting thumb, the thumb once the
/// pointer has grown it, and the trough under a grown thumb. Its fade is these
/// falling to nothing.
pub const SCROLLBAR: u32 = 0x00CF_D8E3;
pub const SCROLLBAR_COVER: f32 = 0.20;
pub const SCROLLBAR_HOVER_COVER: f32 = 0.36;
pub const SCROLLBAR_TROUGH_COVER: f32 = 0.05;
/// The outline drawn around the filter field while it has the keyboard.
pub const FOCUS_RING: u32 = 0x004D_80E6;

/// How round a picture's corners are in the grid and the inspector, in logical
/// pixels. The viewer shows a picture square, as it is.
pub const PICTURE_RADIUS: i32 = 6;
/// The hairline just inside a picture's edge in the grid and the inspector, so
/// it ends cleanly against the panel whatever its own edge is: an ink, how much
/// of it is blended over the picture (of 255), and its width in logical pixels.
/// The ink is white because the panels are dark, and the blend is in linear
/// light, which lifts a dark edge off the panel and leaves a bright one, which
/// stands off it already, all but untouched.
pub const PICTURE_EDGE: u32 = 0x00FF_FFFF;
pub const PICTURE_EDGE_ALPHA: u8 = 2;
pub const PICTURE_EDGE_WIDTH: i32 = 1;

/// The drawn icons standing in for a file type. No icon theme is loaded, which
/// would mean finding one and rasterizing its SVGs; these are shapes composed
/// from the display list's own primitives, tinted so the three kinds are told
/// apart at a glance.
pub const ICON_DIR: u32 = 0x006E_9BD8;
pub const ICON_IMAGE: u32 = 0x0079_C08A;
pub const ICON_FILE: u32 = 0x0078_7880;

/// A header button under the pointer, behind its glyph.
pub const BUTTON_HOVER: u32 = 0x002A_2B31;
/// A header button that would do nothing now: back with no history, up at the
/// root. Also a place, or a breadcrumb segment, whose folder is gone.
pub const TEXT_DISABLED: u32 = 0x0058_5860;

/// The notification line, by level: the mark at its start, and the band
/// behind it. A confirmation keeps the status bar's own colour and is told
/// apart by its mark; a warning and an error tint the whole band, since
/// those are the ones a person should not miss.
pub const NOTICE_INFO: u32 = 0x004D_80E6;
pub const NOTICE_WARNING: u32 = 0x00E0_A43A;
pub const NOTICE_ERROR: u32 = 0x00E2_5D55;
pub const NOTICE_WARNING_BG: u32 = 0x0033_2A16;
pub const NOTICE_ERROR_BG: u32 = 0x0038_1D1F;

pub const TEXT_FG: u32 = 0x00EA_EAEA;
/// Secondary text: the breadcrumb, a size or date column, a directory row.
pub const TEXT_DIM: u32 = 0x00A0_A0A4;

/// Mask gamma applied to glyph coverage in the fragment shader. Linear-light
/// compositing renders light-on-dark text heavier than the gamma-space stacks
/// beside it; raising coverage to this power thins the anti-aliased edges back to
/// a matching weight. Higher is thinner, 1.0 disables it.
pub const GLYPH_GAMMA: f32 = 1.5;
