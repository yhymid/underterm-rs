//! CPU renderer for the platform-independent terminal screen.
//!
//! The renderer owns no window-system resources. It produces an RGBA frame
//! which a Wayland/X11 backend can copy into its native shared-memory buffer.

use std::collections::HashMap;

use fontdue::{Font, FontSettings};
use underterm_core::{Attributes, Color, Screen};

/// Errors returned while loading a font or creating a frame.
#[derive(Debug)]
pub enum RendererError {
    InvalidFont(String),
    InvalidDimensions,
    AllocationFailed,
}

impl std::fmt::Display for RendererError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidFont(error) => write!(formatter, "font error: {error}"),
            Self::InvalidDimensions => write!(formatter, "frame dimensions overflow"),
            Self::AllocationFailed => write!(formatter, "could not allocate frame pixel storage"),
        }
    }
}

impl std::error::Error for RendererError {}

/// CPU image in tightly packed RGBA8 format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    width: usize,
    height: usize,
    pixels: Vec<u8>,
}

impl Frame {
    pub fn new(width: usize, height: usize) -> Result<Self, RendererError> {
        let Some(length) = width.checked_mul(height).and_then(|v| v.checked_mul(4)) else {
            return Err(RendererError::InvalidDimensions);
        };
        let mut pixels = Vec::new();
        pixels
            .try_reserve_exact(length)
            .map_err(|_| RendererError::AllocationFailed)?;
        pixels.resize(length, 0);

        Ok(Self {
            width,
            height,
            pixels,
        })
    }

    #[must_use]
    pub const fn width(&self) -> usize {
        self.width
    }

    #[must_use]
    pub const fn height(&self) -> usize {
        self.height
    }

    #[must_use]
    pub fn pixels(&self) -> &[u8] {
        &self.pixels
    }

    /// Mutable access to the tightly packed RGBA8 pixel storage.
    pub fn pixels_mut(&mut self) -> &mut [u8] {
        &mut self.pixels
    }

    fn fill_rect(&mut self, x: usize, y: usize, width: usize, height: usize, color: [u8; 4]) {
        let x_end = x.saturating_add(width).min(self.width);
        let y_end = y.saturating_add(height).min(self.height);
        for row in y.min(self.height)..y_end {
            for column in x.min(self.width)..x_end {
                let index = (row * self.width + column) * 4;
                self.pixels[index..index + 4].copy_from_slice(&color);
            }
        }
    }

    fn blend_pixel(&mut self, x: i32, y: i32, color: [u8; 3], alpha: u8) {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return;
        }

        let index = (y as usize * self.width + x as usize) * 4;
        let alpha = u32::from(alpha);
        let inverse = 255 - alpha;
        for (offset, source) in color.into_iter().enumerate() {
            let destination = u32::from(self.pixels[index + offset]);
            self.pixels[index + offset] =
                ((u32::from(source) * alpha + destination * inverse) / 255) as u8;
        }
        self.pixels[index + 3] = 255;
    }
}

/// A font-backed CPU renderer. Font shaping/ligatures are a separate layer;
/// this initial renderer rasterizes individual Unicode scalar values.
pub struct Renderer {
    font: Font,
    font_size: f32,
    cell_width: usize,
    cell_height: usize,
    baseline: i32,
    default_foreground: [u8; 3],
    default_background: [u8; 3],
    glyph_cache: HashMap<char, (fontdue::Metrics, Vec<u8>)>,
}

impl Renderer {
    pub fn from_font_bytes(bytes: &[u8], font_size: f32) -> Result<Self, RendererError> {
        Self::from_font_bytes_with_index(bytes, font_size, 0)
    }

    fn from_font_bytes_with_index(
        bytes: &[u8],
        font_size: f32,
        collection_index: u32,
    ) -> Result<Self, RendererError> {
        if !font_size.is_finite() || font_size <= 0.0 {
            return Err(RendererError::InvalidDimensions);
        }

        let font = Font::from_bytes(
            bytes,
            FontSettings {
                collection_index,
                ..FontSettings::default()
            },
        )
        .map_err(|error| RendererError::InvalidFont(format!("{error:?}")))?;
        let metrics = font.metrics('M', font_size);
        let line = font.horizontal_line_metrics(font_size);
        let cell_width = metrics.advance_width.ceil().max(1.0) as usize;
        let (cell_height, baseline) = if let Some(line) = line {
            (
                (line.ascent - line.descent + line.line_gap).ceil().max(1.0) as usize,
                line.ascent.ceil() as i32,
            )
        } else {
            (font_size.ceil().max(1.0) as usize, font_size.ceil() as i32)
        };

        Ok(Self {
            font,
            font_size,
            cell_width,
            cell_height,
            baseline,
            default_foreground: [230, 230, 230],
            default_background: [16, 16, 16],
            glyph_cache: HashMap::new(),
        })
    }

    #[must_use]
    pub const fn cell_size(&self) -> (usize, usize) {
        (self.cell_width, self.cell_height)
    }

    pub fn set_default_colors(&mut self, foreground: [u8; 3], background: [u8; 3]) {
        self.default_foreground = foreground;
        self.default_background = background;
    }

    /// Render the visible screen into a newly allocated RGBA frame.
    pub fn render(&mut self, screen: &Screen) -> Result<Frame, RendererError> {
        let mut frame = Frame::new(0, 0)?;
        self.render_into(screen, &mut frame)?;
        Ok(frame)
    }

    /// Render into a caller-owned frame, reusing its allocation when dimensions
    /// are unchanged. This is the preferred path for a continuous event loop.
    pub fn render_into(&mut self, screen: &Screen, frame: &mut Frame) -> Result<(), RendererError> {
        let Some(width) = screen.columns().checked_mul(self.cell_width) else {
            return Err(RendererError::InvalidDimensions);
        };
        let Some(height) = screen.rows().checked_mul(self.cell_height) else {
            return Err(RendererError::InvalidDimensions);
        };
        if frame.width != width || frame.height != height {
            *frame = Frame::new(width, height)?;
        }

        frame.fill_rect(
            0,
            0,
            width,
            height,
            [
                self.default_background[0],
                self.default_background[1],
                self.default_background[2],
                255,
            ],
        );

        for row in 0..screen.rows() {
            for column in 0..screen.columns() {
                let Some(cell) = screen.cell(column, row) else {
                    continue;
                };
                if cell.continuation {
                    continue;
                }

                let x = column * self.cell_width;
                let y = row * self.cell_height;
                let mut background = self.resolve_color(cell.background, false);
                let mut foreground = self.resolve_color(cell.foreground, true);
                if cell.attributes.contains(Attributes::INVERSE) {
                    std::mem::swap(&mut foreground, &mut background);
                }
                if cell.attributes.contains(Attributes::FAINT) {
                    foreground = foreground.map(|channel| ((u16::from(channel) * 2) / 3) as u8);
                }
                let hidden = cell.attributes.contains(Attributes::HIDDEN);
                if hidden {
                    foreground = background;
                }

                let cell_pixel_width = self.cell_width * usize::from(cell.width.max(1));
                frame.fill_rect(
                    x,
                    y,
                    cell_pixel_width,
                    self.cell_height,
                    [background[0], background[1], background[2], 255],
                );

                if !hidden && cell.character != ' ' && !cell.character.is_control() {
                    if !self.glyph_cache.contains_key(&cell.character) {
                        if self.glyph_cache.len() >= 4096 {
                            self.glyph_cache.clear();
                        }
                        let glyph = self.font.rasterize(cell.character, self.font_size);
                        self.glyph_cache.insert(cell.character, glyph);
                    }
                    let (metrics, bitmap) = self
                        .glyph_cache
                        .get(&cell.character)
                        .expect("glyph inserted into cache");
                    let glyph_x = x as i32 + metrics.xmin;
                    let glyph_y = y as i32 + self.baseline - (metrics.height as i32 + metrics.ymin);
                    let bold = cell.attributes.contains(Attributes::BOLD);
                    let italic = cell.attributes.contains(Attributes::ITALIC);
                    for glyph_row in 0..metrics.height {
                        let skew = if italic {
                            ((metrics.height - glyph_row) / 4) as i32
                        } else {
                            0
                        };
                        for glyph_column in 0..metrics.width {
                            let alpha = bitmap[glyph_row * metrics.width + glyph_column];
                            if alpha != 0 {
                                let px = glyph_x + glyph_column as i32 + skew;
                                let py = glyph_y + glyph_row as i32;
                                frame.blend_pixel(px, py, foreground, alpha);
                                if bold {
                                    frame.blend_pixel(px + 1, py, foreground, alpha);
                                }
                            }
                        }
                    }
                }

                if !hidden {
                    let decoration_y = y + self.cell_height.saturating_sub(2);
                    if cell.attributes.contains(Attributes::UNDERLINE) {
                        for offset in 0..cell_pixel_width {
                            frame.blend_pixel(
                                (x + offset) as i32,
                                decoration_y as i32,
                                foreground,
                                255,
                            );
                        }
                    }
                    if cell.attributes.contains(Attributes::STRIKETHROUGH) {
                        for offset in 0..cell_pixel_width {
                            frame.blend_pixel(
                                (x + offset) as i32,
                                (y + self.cell_height / 2) as i32,
                                foreground,
                                255,
                            );
                        }
                    }
                }
            }
        }

        Ok(())
    }

    fn resolve_color(&self, color: Color, foreground: bool) -> [u8; 3] {
        match color {
            Color::Default => {
                if foreground {
                    self.default_foreground
                } else {
                    self.default_background
                }
            }
            Color::Rgb { r, g, b } => [r, g, b],
            Color::Indexed(index) => indexed_color(index),
        }
    }
}

fn indexed_color(index: u8) -> [u8; 3] {
    const ANSI: [[u8; 3]; 16] = [
        [0, 0, 0],
        [205, 0, 0],
        [0, 205, 0],
        [205, 205, 0],
        [0, 0, 238],
        [205, 0, 205],
        [0, 205, 205],
        [229, 229, 229],
        [127, 127, 127],
        [255, 0, 0],
        [0, 255, 0],
        [255, 255, 0],
        [92, 92, 255],
        [255, 0, 255],
        [0, 255, 255],
        [255, 255, 255],
    ];

    if index < 16 {
        return ANSI[index as usize];
    }
    if index >= 232 {
        let level = 8 + (index - 232) * 10;
        return [level, level, level];
    }

    let index = index - 16;
    let component = |value: u8| if value == 0 { 0 } else { 55 + value * 40 };
    [
        component(index / 36),
        component((index / 6) % 6),
        component(index % 6),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocates_rgba_frame_with_checked_dimensions() {
        let frame = Frame::new(3, 2).unwrap();
        assert_eq!(frame.width(), 3);
        assert_eq!(frame.height(), 2);
        assert_eq!(frame.pixels().len(), 24);
    }

    #[test]
    fn rejects_frame_dimensions_that_cannot_be_allocated() {
        assert!(matches!(
            Frame::new(usize::MAX, 2),
            Err(RendererError::InvalidDimensions)
        ));
        assert!(matches!(
            Frame::new(usize::MAX / 4, 1),
            Err(RendererError::AllocationFailed)
        ));
    }

    #[test]
    fn indexed_palette_matches_xterm_cube_and_grayscale() {
        assert_eq!(indexed_color(16), [0, 0, 0]);
        assert_eq!(indexed_color(21), [0, 0, 255]);
        assert_eq!(indexed_color(231), [255, 255, 255]);
        assert_eq!(indexed_color(232), [8, 8, 8]);
        assert_eq!(indexed_color(255), [238, 238, 238]);
    }

    #[test]
    fn alpha_blending_keeps_opaque_output() {
        let mut frame = Frame::new(1, 1).unwrap();
        frame.blend_pixel(0, 0, [255, 0, 0], 128);
        assert_eq!(frame.pixels()[3], 255);
        assert!(frame.pixels()[0] > 120);
    }
}
