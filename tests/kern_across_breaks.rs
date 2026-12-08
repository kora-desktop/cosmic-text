//! Text that asks for kerning outright kerns across the places a line may break between
//! words, as a browser does, and still breaks there.

use cosmic_text::{
    fontdb, Attrs, Buffer, Family, FeatureTag, FontFeatures, FontSystem, Metrics, Shaping, Wrap,
};

const URL: &str = "https://example.com/a/";

fn font_system() -> FontSystem {
    let mut db = fontdb::Database::new();
    db.load_font_data(include_bytes!("fonts/Geist-Regular.ttf").to_vec());
    FontSystem::new_with_locale_and_db("en-US".into(), db)
}

/// The glyphs of each line: their byte ranges and where each starts.
fn lay(font_system: &mut FontSystem, kern: bool, width: f32) -> Vec<Vec<(usize, usize, f32)>> {
    let mut features = FontFeatures::new();
    if kern {
        features.enable(FeatureTag::KERNING);
    }
    let attrs = Attrs::new()
        .family(Family::Name("Geist"))
        .font_features(features);
    let mut buffer = Buffer::new(font_system, Metrics::new(16.0, 20.0));
    buffer.set_wrap(font_system, Wrap::Word);
    buffer.set_size(font_system, Some(width), None);
    buffer.set_text(font_system, URL, &attrs, Shaping::Advanced, None);
    buffer.shape_until_scroll(font_system, false);
    buffer
        .layout_runs()
        .map(|run| {
            run.glyphs
                .iter()
                .map(|glyph| (glyph.start, glyph.end, glyph.x + glyph.w))
                .collect()
        })
        .collect()
}

fn width(lines: &[Vec<(usize, usize, f32)>]) -> f32 {
    lines[0].last().map_or(0.0, |glyph| glyph.2)
}

#[test]
fn kerning_reaches_across_breaks() {
    let mut font_system = font_system();
    let plain = lay(&mut font_system, false, 1000.0);
    let kerned = lay(&mut font_system, true, 1000.0);
    assert_eq!(plain.len(), 1);
    assert_eq!(kerned.len(), 1);
    // Geist kerns the slashes with the letters after them.
    assert!(
        width(&kerned) < width(&plain) - 0.1,
        "{} is not narrower than {}",
        width(&kerned),
        width(&plain)
    );
    let ranges = |lines: &[Vec<(usize, usize, f32)>]| -> Vec<(usize, usize)> {
        lines[0].iter().map(|glyph| (glyph.0, glyph.1)).collect()
    };
    assert_eq!(ranges(&kerned), ranges(&plain));
}

#[test]
fn kerned_words_still_break() {
    let mut font_system = font_system();
    let plain = lay(&mut font_system, false, 90.0);
    let kerned = lay(&mut font_system, true, 90.0);
    assert!(kerned.len() > 1);
    let starts = |lines: &[Vec<(usize, usize, f32)>]| -> Vec<usize> {
        lines.iter().map(|line| line[0].0).collect()
    };
    assert_eq!(starts(&kerned), starts(&plain));
}
