//! What the window remembers between runs, and how it becomes the core's `OptimizeConfig`.

use crate::look::{Accent, Mode};
use crate::strings as s;
use cbz_tools_optimizer_core::{
    AnimatedWebpEncoding, AnimatedWebpKeyframePolicy, AnimatedWebpOptions,
    AnimatedWebpOutputPolicy, AnimatedWebpResizeFilter, CompressionMode, LogMode, OptimizeConfig,
    OutputFormat, OverwriteMode, ResizeFilter, SizePreset,
    archive::{ArchiveKind, archive_kind},
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The size presets of the core, plus "Original", which is the core's convert-only mode.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Size {
    Ipad,
    IpadAir,
    IpadPro,
    Kindle,
    Hd,
    FullHd,
    FourK,
    Custom,
    Original,
}

impl Size {
    pub const ALL: [Size; 9] = [
        Size::Ipad,
        Size::IpadAir,
        Size::IpadPro,
        Size::Kindle,
        Size::Hd,
        Size::FullHd,
        Size::FourK,
        Size::Custom,
        Size::Original,
    ];

    fn preset(self) -> SizePreset {
        match self {
            Size::Ipad | Size::Original => SizePreset::Ipad,
            Size::IpadAir => SizePreset::IpadAir,
            Size::IpadPro => SizePreset::IpadPro,
            Size::Kindle => SizePreset::Kindle,
            Size::Hd => SizePreset::Hd,
            Size::FullHd => SizePreset::FullHd,
            Size::FourK => SizePreset::FourK,
            Size::Custom => SizePreset::Custom,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Size::Ipad => "iPad",
            Size::IpadAir => "iPad Air",
            Size::IpadPro => "iPad Pro",
            Size::Kindle => "Kindle",
            Size::Hd => "HD",
            Size::FullHd => "Full HD",
            Size::FourK => "4K",
            Size::Custom => s::CUSTOM,
            Size::Original => s::ORIGINAL_SIZE,
        }
    }

    /// The box the pages must fit in, as "2048 × 1536".
    pub fn detail(self, custom: (u32, u32)) -> String {
        match self {
            Size::Original => s::NO_RESIZE.into(),
            Size::Custom => format!("{} × {}", custom.0, custom.1),
            _ => self
                .preset()
                .dimensions()
                .map(|(w, h)| format!("{w} × {h}"))
                .unwrap_or_default(),
        }
    }
}

/// What the pages are written as: a format of the core together with its compression. The names are those the settings
/// files have always had, so `Webp` is the lossless one.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum Format {
    Jpeg,
    WebpLossy,
    Webp,
    Avif,
    Png,
    Original,
}

impl Format {
    /// The compression is always said, except for Keep: the core's default is the one of the source page, which would
    /// turn a PNG page into a lossless JPEG that most readers can't open.
    fn to_core(self) -> (OutputFormat, CompressionMode) {
        match self {
            Format::Jpeg => (OutputFormat::Jpeg, CompressionMode::Lossy),
            Format::WebpLossy => (OutputFormat::Webp, CompressionMode::Lossy),
            Format::Webp => (OutputFormat::Webp, CompressionMode::Lossless),
            Format::Avif => (OutputFormat::Avif, CompressionMode::Lossy),
            Format::Png => (OutputFormat::Png, CompressionMode::Lossless),
            Format::Original => (OutputFormat::Original, CompressionMode::Default),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub size: Size,
    pub custom_width: u32,
    pub custom_height: u32,
    pub format: Format,
    pub quality: u8,
    pub filter: ResizeFilter,
    pub anim_filter: AnimatedWebpResizeFilter,
    pub anim_keep_smaller: bool,
    pub anim_keyframes: bool,
    /// None: next to each original.
    pub out_dir: Option<PathBuf>,
    pub suffix: String,
    pub on_exists: OverwriteMode,
    /// 0: the core's automatic choice, half of the cores.
    pub threads: usize,
    pub customize_open: bool,
    /// How large the interface is; changed with Ctrl+plus and Ctrl+minus.
    pub zoom: f32,
    /// Light, dark or as the system, and the accent colour.
    pub mode: Mode,
    pub accent: Accent,
}

/// The defaults are the core's own (`OptimizeConfig::default`): iPad, quality 85, "_new", skip existing files. Only the
/// format is Pressa's: JPEG, which every reader opens.
impl Default for Settings {
    fn default() -> Self {
        let c = OptimizeConfig::default();
        let a = AnimatedWebpOptions::default();
        Settings {
            size: Size::Ipad,
            custom_width: c.max_width,
            custom_height: c.max_height,
            format: Format::Jpeg,
            quality: c.jpeg_quality,
            filter: c.resize_filter,
            anim_filter: a.resize_filter,
            anim_keep_smaller: a.output_policy == AnimatedWebpOutputPolicy::KeepOriginalIfLarger,
            anim_keyframes: a.keyframe_policy == AnimatedWebpKeyframePolicy::Bounded,
            out_dir: c.output_dir,
            suffix: c.output_suffix,
            on_exists: c.overwrite_mode,
            threads: c.threads,
            customize_open: false,
            zoom: 1.0,
            mode: Mode::default(),
            accent: Accent::default(),
        }
    }
}

impl Settings {
    pub fn load() -> Settings {
        // Up to version 0.2.1 the program was called Torchio and kept its settings under that name.
        std::fs::read_to_string(file())
            .or_else(|_| std::fs::read_to_string(settings_in("torchio")))
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let path = file();
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(text) = serde_json::to_string_pretty(self) {
            // Written beside and renamed over, so a crash mid-write never leaves half a file.
            let tmp = path.with_extension("json.tmp");
            if std::fs::write(&tmp, text).is_ok() {
                let _ = std::fs::rename(&tmp, &path);
            }
        }
    }

    /// Whether the quality value changes static pages; it always sets the quality of animated ones.
    pub fn quality_applies(&self) -> bool {
        matches!(self.format, Format::Jpeg | Format::WebpLossy | Format::Avif)
            || (self.format == Format::Original && self.size != Size::Original)
    }

    /// What stops a run, said so that it can be fixed. The same checks as the original GUI, plus the one that
    /// keeps the originals safe.
    pub fn problem(&self) -> Option<&'static str> {
        if self
            .suffix
            .contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|'])
        {
            return Some(s::BAD_ENDING);
        }
        if self.size == Size::Custom && (self.custom_width == 0 || self.custom_height == 0) {
            return Some(s::BAD_CUSTOM);
        }
        if self.out_dir.as_deref().is_some_and(|d| !d.is_dir()) {
            return Some(s::NO_OUT_DIR);
        }
        if self.suffix.is_empty()
            && self.on_exists == OverwriteMode::Overwrite
            && self.out_dir.is_none()
        {
            return Some(s::WOULD_REPLACE);
        }
        None
    }

    /// True when the file written for `input` would be `input` itself and the run would overwrite it. Only
    /// possible with no ending, Replace It, and the output folder being the file's own folder.
    pub fn replaces_original(&self, input: &Path) -> bool {
        if !self.suffix.is_empty() || self.on_exists != OverwriteMode::Overwrite {
            return false;
        }
        // RAR, CBR and EPUB always come out as .cbz, so they never land on themselves.
        if matches!(
            archive_kind(input),
            Some(ArchiveKind::Rar | ArchiveKind::Epub)
        ) {
            return false;
        }
        let parent = input.parent().unwrap_or(Path::new("."));
        let out = self.out_dir.as_deref().unwrap_or(parent);
        same_dir(out, parent)
    }

    pub fn to_config(&self) -> OptimizeConfig {
        let (output_format, compression) = self.format.to_core();
        OptimizeConfig {
            preset: self.size.preset(),
            max_width: self.custom_width,
            max_height: self.custom_height,
            jpeg_quality: self.quality.clamp(1, 100),
            output_dir: self.out_dir.clone(),
            output_suffix: self.suffix.clone(),
            threads: self.threads,
            output_format,
            compression,
            convert_only: self.size == Size::Original,
            resize_filter: self.filter,
            animated_webp: AnimatedWebpOptions {
                // As in the original GUI: animated pages follow the common quality, with libwebp's method 4.
                encoding: AnimatedWebpEncoding::Lossy {
                    quality: f32::from(self.quality.clamp(1, 100)),
                    method: 4,
                },
                resize_filter: self.anim_filter,
                keyframe_policy: if self.anim_keyframes {
                    AnimatedWebpKeyframePolicy::Bounded
                } else {
                    AnimatedWebpKeyframePolicy::Disabled
                },
                output_policy: if self.anim_keep_smaller {
                    AnimatedWebpOutputPolicy::KeepOriginalIfLarger
                } else {
                    AnimatedWebpOutputPolicy::AlwaysUseEncoded
                },
                ..Default::default()
            },
            log_mode: LogMode::Silent,
            overwrite_mode: self.on_exists.clone(),
        }
    }
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

fn file() -> PathBuf {
    settings_in("pressa")
}

/// The settings file in the folder `name` of the system's configuration directory.
fn settings_in(name: &str) -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(std::env::temp_dir)
        .join(name)
        .join("settings.json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_match_the_core() {
        let c = Settings::default().to_config();
        let d = OptimizeConfig::default();
        assert!(matches!(c.preset, SizePreset::Ipad));
        assert_eq!(
            (c.jpeg_quality, c.output_suffix.as_str(), c.threads),
            (d.jpeg_quality, d.output_suffix.as_str(), d.threads)
        );
        assert_eq!(
            (c.overwrite_mode, c.convert_only),
            (d.overwrite_mode, false)
        );
    }

    #[test]
    fn starts_with_lossy_jpeg() {
        let c = Settings::default().to_config();
        assert_eq!(
            (c.output_format, c.compression),
            (OutputFormat::Jpeg, CompressionMode::Lossy)
        );
    }

    #[test]
    fn a_png_page_becomes_a_jpeg_every_reader_opens() {
        let page = image::RgbImage::from_fn(64, 96, |x, y| image::Rgb([x as u8, y as u8, 90]));
        let mut png = std::io::Cursor::new(Vec::new());
        page.write_to(&mut png, image::ImageFormat::Png).unwrap();
        let (jpeg, ext) = cbz_tools_optimizer_core::resize::resize_image_bytes(
            png.get_ref(),
            "page.png",
            &Settings::default().to_config(),
        )
        .unwrap();
        assert_eq!(ext, ".jpg");
        // The frame header says how the page is coded: C0 to C2 are lossy, C3 is lossless.
        let mut at = 2;
        while !(0xC0..=0xC3).contains(&jpeg[at + 1]) {
            at += 2 + usize::from(u16::from_be_bytes([jpeg[at + 2], jpeg[at + 3]]));
        }
        assert_ne!(jpeg[at + 1], 0xC3, "lossless JPEG");
    }

    #[test]
    fn quality_sets_lossy_webp_too() {
        let set = Settings {
            format: Format::WebpLossy,
            quality: 70,
            ..Default::default()
        };
        assert!(set.quality_applies());
        let c = set.to_config();
        assert_eq!(
            (c.output_format, c.compression, c.jpeg_quality),
            (OutputFormat::Webp, CompressionMode::Lossy, 70)
        );
        assert!(
            !Settings {
                format: Format::Webp,
                ..Default::default()
            }
            .quality_applies()
        );
    }

    #[test]
    fn original_size_is_convert_only() {
        let set = Settings {
            size: Size::Original,
            ..Default::default()
        };
        assert!(set.to_config().convert_only);
        assert!(!set.quality_applies() || set.format != Format::Original);
    }

    #[test]
    fn the_originals_are_never_overwritten() {
        let dir = std::env::temp_dir().join("pressa-test-replace");
        std::fs::create_dir_all(&dir).unwrap();
        let input = dir.join("Volume 1.cbz");
        let mut set = Settings {
            suffix: String::new(),
            on_exists: OverwriteMode::Overwrite,
            ..Default::default()
        };
        assert_eq!(set.problem(), Some(s::WOULD_REPLACE));
        assert!(set.replaces_original(&input));
        assert!(
            !set.replaces_original(&dir.join("Volume 1.cbr")),
            "a CBR becomes a CBZ"
        );
        set.out_dir = Some(dir.clone());
        assert_eq!(
            set.problem(),
            None,
            "the folder is chosen, so each file is checked on its own"
        );
        assert!(set.replaces_original(&input));
        set.suffix = "_new".into();
        assert!(!set.replaces_original(&input));
        set.suffix = "a/b".into();
        assert_eq!(set.problem(), Some(s::BAD_ENDING));
    }

    #[test]
    fn old_settings_files_still_load() {
        let set: Settings = serde_json::from_str(r#"{"size":"Kindle","quality":70}"#).unwrap();
        assert_eq!(
            (set.size, set.quality, set.suffix.as_str()),
            (Size::Kindle, 70, "_new")
        );
        assert_eq!((set.mode, set.accent), (Mode::System, Accent::Blue));
        // As written up to 0.6.0, when the format was the engine's own type.
        for (name, format) in [("WebpLossy", Format::WebpLossy), ("Webp", Format::Webp)] {
            let text = format!(r#"{{"size":"Kindle","format":"{name}"}}"#);
            let set: Settings = serde_json::from_str(&text).unwrap();
            assert_eq!((set.size, set.format), (Size::Kindle, format));
        }
    }
}
