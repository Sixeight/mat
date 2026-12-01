//! Dark and light color palettes plus terminal background auto-detection.

use pulldown_cmark::{BlockQuoteKind, HeadingLevel};
use ratatui::style::{Color, Modifier, Style};

use crate::{
    BLOCKQUOTE_BORDER_FG, BLOCKQUOTE_FG, CODE_BLOCK_BORDER_FG, CODE_BLOCK_FG, CODE_BLOCK_LANG_FG,
    HR_FG, INLINE_CODE_BG, INLINE_CODE_FG, LINK_FG, LIST_MARKER_FG, TABLE_BORDER_FG,
    TASK_CHECKED_FG, TASK_UNCHECKED_FG,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Palette {
    pub base_fg: Color,
    pub heading_h1_fg: Color,
    pub heading_h2_fg: Color,
    pub heading_h3_fg: Color,
    pub heading_h4_fg: Color,
    pub heading_other_fg: Color,
    pub code_block_fg: Color,
    pub code_block_bg: Option<Color>,
    pub code_block_border_fg: Color,
    pub code_block_lang_fg: Color,
    pub inline_code_fg: Color,
    pub inline_code_bg: Option<Color>,
    pub link_fg: Color,
    pub blockquote_fg: Color,
    pub blockquote_border_fg: Color,
    pub list_marker_fg: Color,
    pub task_checked_fg: Color,
    pub task_unchecked_fg: Color,
    pub hr_fg: Color,
    pub table_border_fg: Color,
    pub muted_fg: Color,
    pub alert_note_fg: Color,
    pub alert_tip_fg: Color,
    pub alert_important_fg: Color,
    pub alert_warning_fg: Color,
    pub alert_caution_fg: Color,
    pub suggestion_fg: Color,
}

impl Palette {
    pub const fn dark() -> Self {
        Self {
            base_fg: Color::Rgb(200, 205, 220),
            heading_h1_fg: Color::Rgb(255, 255, 255),
            heading_h2_fg: Color::Rgb(230, 237, 243),
            heading_h3_fg: Color::Rgb(201, 209, 217),
            heading_h4_fg: Color::Rgb(139, 148, 158),
            heading_other_fg: Color::Rgb(110, 118, 129),
            code_block_fg: CODE_BLOCK_FG,
            code_block_bg: None,
            code_block_border_fg: CODE_BLOCK_BORDER_FG,
            code_block_lang_fg: CODE_BLOCK_LANG_FG,
            inline_code_fg: INLINE_CODE_FG,
            inline_code_bg: Some(INLINE_CODE_BG),
            link_fg: LINK_FG,
            blockquote_fg: BLOCKQUOTE_FG,
            blockquote_border_fg: BLOCKQUOTE_BORDER_FG,
            list_marker_fg: LIST_MARKER_FG,
            task_checked_fg: TASK_CHECKED_FG,
            task_unchecked_fg: TASK_UNCHECKED_FG,
            hr_fg: HR_FG,
            table_border_fg: TABLE_BORDER_FG,
            muted_fg: Color::Rgb(114, 113, 105),
            alert_note_fg: Color::Rgb(31, 111, 235),
            alert_tip_fg: Color::Rgb(26, 127, 55),
            alert_important_fg: Color::Rgb(130, 80, 223),
            alert_warning_fg: Color::Rgb(191, 135, 0),
            alert_caution_fg: Color::Rgb(218, 54, 51),
            suggestion_fg: Color::Rgb(63, 185, 80),
        }
    }

    pub const fn light() -> Self {
        Self {
            base_fg: Color::Rgb(36, 41, 47),
            heading_h1_fg: Color::Rgb(31, 35, 40),
            heading_h2_fg: Color::Rgb(36, 41, 47),
            heading_h3_fg: Color::Rgb(56, 62, 70),
            heading_h4_fg: Color::Rgb(87, 96, 106),
            heading_other_fg: Color::Rgb(110, 119, 129),
            code_block_fg: Color::Rgb(36, 41, 47),
            code_block_bg: None,
            code_block_border_fg: Color::Rgb(186, 182, 174),
            code_block_lang_fg: Color::Rgb(110, 119, 129),
            inline_code_fg: Color::Rgb(168, 66, 20),
            inline_code_bg: Some(Color::Rgb(234, 232, 226)),
            link_fg: Color::Rgb(9, 105, 218),
            blockquote_fg: Color::Rgb(87, 96, 106),
            blockquote_border_fg: Color::Rgb(28, 98, 178),
            list_marker_fg: Color::Rgb(110, 119, 129),
            task_checked_fg: Color::Rgb(26, 127, 55),
            task_unchecked_fg: Color::Rgb(110, 119, 129),
            hr_fg: Color::Rgb(186, 182, 174),
            table_border_fg: Color::Rgb(186, 182, 174),
            muted_fg: Color::Rgb(110, 119, 129),
            alert_note_fg: Color::Rgb(9, 105, 218),
            alert_tip_fg: Color::Rgb(26, 127, 55),
            alert_important_fg: Color::Rgb(130, 80, 223),
            alert_warning_fg: Color::Rgb(154, 103, 0),
            alert_caution_fg: Color::Rgb(207, 34, 46),
            suggestion_fg: Color::Rgb(26, 127, 55),
        }
    }

    pub const fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }

    pub fn heading_style(&self, level: HeadingLevel, bg: Option<Color>) -> Style {
        let mut style = match level {
            HeadingLevel::H1 => Style::default()
                .fg(self.heading_h1_fg)
                .add_modifier(Modifier::BOLD | Modifier::UNDERLINED),
            HeadingLevel::H2 => Style::default()
                .fg(self.heading_h2_fg)
                .add_modifier(Modifier::BOLD),
            HeadingLevel::H3 => Style::default()
                .fg(self.heading_h3_fg)
                .add_modifier(Modifier::BOLD),
            HeadingLevel::H4 => Style::default()
                .fg(self.heading_h4_fg)
                .add_modifier(Modifier::BOLD),
            _ => Style::default()
                .fg(self.heading_other_fg)
                .add_modifier(Modifier::BOLD),
        };
        if let Some(b) = bg {
            style = style.bg(b);
        }
        style
    }

    pub const fn alert_color(&self, kind: &BlockQuoteKind) -> Color {
        match kind {
            BlockQuoteKind::Note => self.alert_note_fg,
            BlockQuoteKind::Tip => self.alert_tip_fg,
            BlockQuoteKind::Important => self.alert_important_fg,
            BlockQuoteKind::Warning => self.alert_warning_fg,
            BlockQuoteKind::Caution => self.alert_caution_fg,
        }
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self::dark()
    }
}

#[inline]
pub fn color_is_light(r: u8, g: u8, b: u8) -> bool {
    let luma = (0.2126 * f32::from(r) + 0.7152 * f32::from(g) + 0.0722 * f32::from(b)) / 255.0;
    luma >= 0.5
}

pub fn detect_from_colorfgbg(value: Option<&str>) -> Option<ThemeMode> {
    let bg = value?.rsplit(';').next()?.trim().parse::<u8>().ok()?;
    Some(match bg {
        0..=6 | 8 => ThemeMode::Dark,
        7 | 9..=15 => ThemeMode::Light,
        _ => return None,
    })
}

fn parse_osc_hex_channel_u8(hex: &str) -> Option<u8> {
    let digits = hex.len();
    if !(1..=4).contains(&digits) || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let raw = u32::from_str_radix(hex, 16).ok()?;
    let max = (1u32 << (digits * 4)) - 1;
    Some(
        ((raw as f32 / max as f32) * 255.0)
            .round()
            .clamp(0.0, 255.0) as u8,
    )
}

fn parse_osc_color_spec(spec: &str) -> Option<(u8, u8, u8)> {
    let spec = spec.trim();
    if let Some(rgb) = spec
        .strip_prefix("rgb:")
        .or_else(|| spec.strip_prefix("rgba:"))
    {
        let mut channels = rgb.split('/');
        Some((
            parse_osc_hex_channel_u8(channels.next()?)?,
            parse_osc_hex_channel_u8(channels.next()?)?,
            parse_osc_hex_channel_u8(channels.next()?)?,
        ))
    } else if let Some(hex) = spec.strip_prefix('#')
        && hex.len() == 6
    {
        Some((
            parse_osc_hex_channel_u8(&hex[0..2])?,
            parse_osc_hex_channel_u8(&hex[2..4])?,
            parse_osc_hex_channel_u8(&hex[4..6])?,
        ))
    } else {
        None
    }
}

/// Parse CSI `?997;<1|2>n` (DEC mode 2031 color scheme DSR) or OSC 11
/// (`]11;rgb:RRRR/GGGG/BBBB`, `]11;rgba:...`, or `]11;#RRGGBB`) replies.
pub fn parse_terminal_theme_reply(reply: &[u8]) -> Option<ThemeMode> {
    let text = String::from_utf8_lossy(reply);
    if text.contains("\x1b[?997;2n") {
        return Some(ThemeMode::Light);
    }
    if text.contains("\x1b[?997;1n") {
        return Some(ThemeMode::Dark);
    }

    let mut rest = text.as_ref();
    while let Some(osc_start) = rest.find("\x1b]") {
        let after_osc = &rest[osc_start + 2..];
        let payload_end = after_osc
            .find(['\x07', '\x1b', '\u{9c}'])
            .unwrap_or(after_osc.len());
        let payload = &after_osc[..payload_end];
        rest = &after_osc[payload_end..];

        if let Some(("11", body)) = payload.split_once(';')
            && let Some((r, g, b)) = parse_osc_color_spec(body)
        {
            return Some(if color_is_light(r, g, b) {
                ThemeMode::Light
            } else {
                ThemeMode::Dark
            });
        }
    }

    None
}

/// Probe the controlling terminal's light/dark theme using CSI `?996n` and OSC 11,
/// bounded by a DSR `\x1b[5n` sentinel and a short `poll(2)` deadline.
/// Only probes `/dev/tty` when stdout is the foreground controlling terminal.
#[cfg(unix)]
pub fn detect_terminal_theme() -> Option<ThemeMode> {
    use std::fs::OpenOptions;
    use std::io::{IsTerminal, Write};
    use std::os::fd::AsRawFd;
    use std::time::{Duration, Instant};

    if std::env::var("TERM").ok().as_deref() == Some("dumb") {
        return detect_from_colorfgbg(std::env::var("COLORFGBG").ok().as_deref());
    }

    let stdout = std::io::stdout();
    if !stdout.is_terminal() {
        return detect_from_colorfgbg(std::env::var("COLORFGBG").ok().as_deref());
    }

    // Only probe when stdout is attached to our foreground controlling terminal.
    // This keeps background jobs, pipes, and isolated PTY harnesses untouched.
    let stdout_fd = stdout.as_raw_fd();
    // SAFETY: `tcgetpgrp` and `getpgrp` are standard POSIX syscalls with no pointer arguments.
    let fg_pgrp = unsafe { libc::tcgetpgrp(stdout_fd) };
    let our_pgrp = unsafe { libc::getpgrp() };
    if fg_pgrp <= 0 || fg_pgrp != our_pgrp {
        return detect_from_colorfgbg(std::env::var("COLORFGBG").ok().as_deref());
    }

    let Ok(mut tty) = OpenOptions::new().read(true).write(true).open("/dev/tty") else {
        return detect_from_colorfgbg(std::env::var("COLORFGBG").ok().as_deref());
    };
    let tty_fd = tty.as_raw_fd();

    let mut original = std::mem::MaybeUninit::<libc::termios>::uninit();
    // SAFETY: `tty_fd` is an open tty file descriptor and `original` is writable.
    if unsafe { libc::tcgetattr(tty_fd, original.as_mut_ptr()) } != 0 {
        return detect_from_colorfgbg(std::env::var("COLORFGBG").ok().as_deref());
    }
    // SAFETY: `tcgetattr` succeeded and initialized `original`.
    let original = unsafe { original.assume_init() };

    struct TermiosGuard {
        fd: libc::c_int,
        original: libc::termios,
    }
    impl Drop for TermiosGuard {
        fn drop(&mut self) {
            // SAFETY: restores the saved termios attributes on the open tty fd.
            unsafe {
                libc::tcsetattr(self.fd, libc::TCSANOW, &self.original);
            }
        }
    }

    let mut raw = original;
    raw.c_lflag &= !(libc::ICANON | libc::ECHO);
    raw.c_cc[libc::VMIN] = 0;
    raw.c_cc[libc::VTIME] = 0;
    // SAFETY: applies non-canonical, no-echo mode to the open tty fd.
    if unsafe { libc::tcsetattr(tty_fd, libc::TCSANOW, &raw) } != 0 {
        return detect_from_colorfgbg(std::env::var("COLORFGBG").ok().as_deref());
    }
    let _guard = TermiosGuard {
        fd: tty_fd,
        original,
    };

    const PROBE_QUERY: &[u8] = b"\x1b[?996n\x1b]11;?\x1b\\\x1b[5n";
    if tty.write_all(PROBE_QUERY).is_err() || tty.flush().is_err() {
        return detect_from_colorfgbg(std::env::var("COLORFGBG").ok().as_deref());
    }

    let deadline = Instant::now() + Duration::from_millis(50);
    let mut reply = Vec::with_capacity(128);
    let mut chunk = [0u8; 128];

    while reply.len() < 512 {
        let Some(remaining) = deadline.checked_duration_since(Instant::now()) else {
            break;
        };
        let timeout_ms = remaining.as_millis().min(50) as libc::c_int;
        let mut pfd = libc::pollfd {
            fd: tty_fd,
            events: libc::POLLIN,
            revents: 0,
        };
        // SAFETY: `pfd` points to a valid single `pollfd` struct.
        let ready = unsafe { libc::poll(&mut pfd, 1, timeout_ms) };
        if ready <= 0 || (pfd.revents & libc::POLLIN) == 0 {
            break;
        }
        // SAFETY: `chunk` is a valid writable buffer.
        let read = unsafe {
            libc::read(
                tty_fd,
                chunk.as_mut_ptr().cast::<libc::c_void>(),
                chunk.len(),
            )
        };
        if read <= 0 {
            break;
        }
        reply.extend_from_slice(&chunk[..read as usize]);
        if reply.windows(4).any(|w| w == b"\x1b[0n") {
            break;
        }
    }

    parse_terminal_theme_reply(&reply)
        .or_else(|| detect_from_colorfgbg(std::env::var("COLORFGBG").ok().as_deref()))
}

#[cfg(not(unix))]
pub fn detect_terminal_theme() -> Option<ThemeMode> {
    detect_from_colorfgbg(std::env::var("COLORFGBG").ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_terminal_theme_reply_handles_dec_2031_and_osc_11() {
        assert_eq!(
            parse_terminal_theme_reply(b"\x1b[?997;2n\x1b[0n"),
            Some(ThemeMode::Light)
        );
        assert_eq!(
            parse_terminal_theme_reply(b"\x1b[?997;1n\x1b[0n"),
            Some(ThemeMode::Dark)
        );
        assert_eq!(
            parse_terminal_theme_reply(b"\x1b]11;rgb:ffff/f8f8/f0f0\x1b\\\x1b[0n"),
            Some(ThemeMode::Light)
        );
        assert_eq!(
            parse_terminal_theme_reply(b"\x1b]11;rgb:1616/1b1b/2222\x07\x1b[0n"),
            Some(ThemeMode::Dark)
        );
        assert_eq!(
            parse_terminal_theme_reply(b"\x1b]11;#ffffff\x07"),
            Some(ThemeMode::Light)
        );
        assert_eq!(parse_terminal_theme_reply(b"\x1b[0n"), None);
    }

    #[test]
    fn detect_from_colorfgbg_maps_light_and_dark_ansi_backgrounds() {
        assert_eq!(detect_from_colorfgbg(Some("0;15")), Some(ThemeMode::Light));
        assert_eq!(
            detect_from_colorfgbg(Some("0;default;7")),
            Some(ThemeMode::Light)
        );
        assert_eq!(detect_from_colorfgbg(Some("15;0")), Some(ThemeMode::Dark));
        assert_eq!(detect_from_colorfgbg(Some("15;8")), Some(ThemeMode::Dark));
        assert_eq!(detect_from_colorfgbg(Some("invalid")), None);
        assert_eq!(detect_from_colorfgbg(None), None);
    }

    #[test]
    fn built_in_palettes_leave_code_block_backgrounds_transparent() {
        assert_eq!(Palette::dark().code_block_bg, None);
        assert_eq!(Palette::light().code_block_bg, None);
        assert!(Palette::dark().inline_code_bg.is_some());
        assert!(Palette::light().inline_code_bg.is_some());
    }
}
