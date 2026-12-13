//! The window's look: light or dark, accent, tint, material and the other appearance settings,
//! applied from settings and the system.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use gpui::{App, Context, Window, WindowAppearance};

use super::Workspace;
use crate::explorer::Explorer;
use crate::settings::SettingsStore;
use crate::theme;

/// Actual accent color for the setting; `None` is the default Arke iris.
pub(crate) fn chosen_accent(accent: crate::settings::Accent) -> Option<u32> {
    match accent {
        crate::settings::Accent::Arke => None,
        // Fall back to the default if the system color cannot be read.
        crate::settings::Accent::Windows => crate::platform::sys::system_accent(),
        crate::settings::Accent::Color(color) => Some(color),
    }
}

/// Applies light/dark mode and accent. Mode priority: ARKE_THEME, then settings, then system.
/// With Mica the window frame follows too, so Mica picks up the same color.
pub(crate) fn apply_theme(window: &mut Window, cx: &mut App) {
    let forced = std::env::var("ARKE_THEME")
        .ok()
        .and_then(|v| match v.as_str() {
            "light" => Some(false),
            "dark" => Some(true),
            _ => None,
        });
    let look = SettingsStore::global(cx).read(cx).settings.clone();
    let accent = chosen_accent(look.accent);
    // Before the accent and tint: they are worked out against the dark palette.
    theme::set_dark_gray(look.dark_shade == crate::settings::DarkShade::Gray);
    theme::set_sidebar_collapsed(look.sidebar_collapsed);
    theme::set_accent(accent);
    theme::set_tint(match look.tint {
        // The wallpaper's dominant color; the accent when there is no readable wallpaper.
        crate::settings::Tint::Wallpaper => Some(
            crate::platform::sys::wallpaper_color()
                .or(accent)
                .unwrap_or(theme::ARKE_ACCENT),
        ),
        crate::settings::Tint::None | crate::settings::Tint::Paper => None,
        crate::settings::Tint::Accent => Some(accent.unwrap_or(theme::ARKE_ACCENT)),
        crate::settings::Tint::Color(color) => Some(color),
    });
    // The sidebar and top bar in the file list's color (#576).
    theme::set_frame_paper(look.tint == crate::settings::Tint::Paper);
    crate::prefs::apply(&look, cx);
    theme::set_font(&look.font);
    theme::set_scale(look.ui_scale);
    theme::set_sidebar_base(look.sidebar_width);
    theme::set_density(look.density);
    theme::set_backdrop(look.background_image.clone().map(|path| {
        (
            path,
            f32::from(look.background_opacity.clamp(5, 100)) / 100.,
        )
    }));
    // Material follows the setting; machines without Mica always get solid (Acrylic included).
    theme::set_mica(look.material != crate::settings::Material::Solid);
    theme::set_acrylic(look.material == crate::settings::Material::Acrylic);
    window.set_background_appearance(if theme::mica() {
        match look.material {
            crate::settings::Material::MicaAlt => gpui::WindowBackgroundAppearance::MicaAltBackdrop,
            crate::settings::Material::Acrylic => gpui::WindowBackgroundAppearance::AcrylicBackdrop,
            crate::settings::Material::Mica | crate::settings::Material::Solid => {
                gpui::WindowBackgroundAppearance::MicaBackdrop
            }
        }
    } else {
        gpui::WindowBackgroundAppearance::Opaque
    });
    let chosen = match SettingsStore::global(cx).read(cx).settings.theme {
        crate::settings::ThemeMode::Light => Some(false),
        crate::settings::ThemeMode::Dark => Some(true),
        crate::settings::ThemeMode::System => None,
    };
    // Run as another account than the desktop's, "System" is the desktop's (#1118).
    let dark = forced
        .or(chosen)
        .or_else(|| crate::platform::sys::desktop_user_light_theme().map(|light| !light))
        .unwrap_or_else(|| is_dark(window.appearance()));
    if dark != theme::is_dark() {
        theme::set_dark(dark);
        window.refresh();
    }
    if theme::mica()
        && let Some(hwnd) = Explorer::owner_from(window)
    {
        crate::platform::sys::set_dark_frame(hwnd, dark);
    }
}

const fn is_dark(appearance: WindowAppearance) -> bool {
    matches!(
        appearance,
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

/// Last time a window asked for a wallpaper sample, in milliseconds since [`SAMPLE_CLOCK`].
static LAST_WALLPAPER_CHECK: AtomicU64 = AtomicU64::new(0);
static SAMPLE_CLOCK: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

/// Whether this window may start a wallpaper sample now: one a second at most, however often a
/// window is activated.
fn wallpaper_check_due() -> bool {
    let now = u64::try_from(
        SAMPLE_CLOCK
            .get_or_init(Instant::now)
            .elapsed()
            .as_millis(),
    )
    .unwrap_or(u64::MAX);
    let last = LAST_WALLPAPER_CHECK.load(Ordering::Relaxed);
    if last != 0 && now < last.saturating_add(1000) {
        return false;
    }
    LAST_WALLPAPER_CHECK.store(now.max(1), Ordering::Relaxed);
    true
}

/// Reads the wallpaper tint from the cache at once, so no frame waits for a 4K picture to decode;
/// samples it on a background thread and repaints when the tint changed. Called at startup and
/// whenever Windows reports a new wallpaper (a window activation, or the "ImmersiveColorSet"
/// appearance change), so a new picture shows without restarting Arke.
pub(super) fn refresh_wallpaper_tint(window: &mut Window, cx: &mut Context<Workspace>) {
    // Tests draw no real window, and the machine's wallpaper is none of their business.
    if cfg!(test) || !wallpaper_check_due() {
        return;
    }
    let before = theme::look();
    cx.spawn_in(window, async move |this, cx| {
        cx.background_executor()
            .spawn(async { crate::platform::sys::sample_wallpaper_color() })
            .await;
        let _ = this.update_in(cx, |_this, window, cx| {
            apply_theme(window, cx);
            if theme::look() != before {
                window.refresh();
            }
        });
    })
    .detach();
}

impl Workspace {
    /// Applies the configured mode and accent, and repaints everything if it differs from what this
    /// window last drew. The look is app-wide, so another window may have applied it first.
    pub(super) fn sync_look(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if SettingsStore::global(cx).read(cx).settings.tint == crate::settings::Tint::Wallpaper {
            refresh_wallpaper_tint(window, cx);
        }
        apply_theme(window, cx);
        let look = theme::look();
        if look != self.look_seen {
            self.look_seen = look;
            window.refresh();
        }
    }
}
