// Archetype classification and pattern reuse engine

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppArchetype {
    Electron,
    QtPlatform,
    GtkDesktop,
    StandardCli,
}

impl AppArchetype {
    #[allow(dead_code)]
    pub fn name(&self) -> &'static str {
        match self {
            Self::Electron => "Electron / Chromium Suite",
            Self::QtPlatform => "Qt Platform Application",
            Self::GtkDesktop => "GTK Graphical Application",
            Self::StandardCli => "Standard CLI / System Binary",
        }
    }

    /// Fast-path standard dependencies for known recurring archetypes
    pub fn archetypal_dependencies(&self) -> &'static [&'static str] {
        match self {
            Self::Electron => &[
                "alsa-lib",
                "gcc-libs",
                "glibc",
                "gtk3",
                "libx11",
                "libxcomposite",
                "libxdamage",
                "libxrandr",
                "nss",
            ],
            Self::QtPlatform => &[
                "fontconfig",
                "gcc-libs",
                "glibc",
                "libglvnd",
                "libx11",
                "libxcb",
                "libxkbcommon",
            ],
            Self::GtkDesktop => &[
                "cairo",
                "gcc-libs",
                "glib2",
                "glibc",
                "gtk3",
                "pango",
            ],
            Self::StandardCli => &[
                "gcc-libs",
                "glibc",
            ],
        }
    }
}
