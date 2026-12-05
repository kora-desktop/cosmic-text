use cosmic_text::{
    fontdb, Attrs, Buffer, Ellipsize, EllipsizeHeightLimit, Family, FontSystem, LayoutLine,
    Metrics, Shaping, Wrap,
};

const TEXT: &str = "The quick brown fox jumps over the lazy dog, then naps in the warm sun \
                    beside the old barn until the evening comes.\nA second line, short.";

fn font_system() -> FontSystem {
    let mut font_system =
        FontSystem::new_with_locale_and_db("en-US".into(), fontdb::Database::new());
    let font = std::fs::read("fonts/Inter-Regular.ttf").unwrap();
    font_system.db_mut().load_font_data(font);
    font_system
}

fn buffer(font_system: &mut FontSystem, width: f32) -> Buffer {
    let mut buffer = Buffer::new(font_system, Metrics::new(16.0, 20.0));
    buffer.set_size(font_system, Some(width), None);
    buffer.set_text(
        font_system,
        TEXT,
        &Attrs::new().family(Family::Name("Inter")),
        Shaping::Advanced,
        None,
    );
    buffer
}

fn layouts(buffer: &Buffer) -> Vec<Vec<LayoutLine>> {
    buffer
        .lines
        .iter()
        .map(|line| line.layout_opt().unwrap().clone())
        .collect()
}

fn same(a: &[Vec<LayoutLine>], b: &[Vec<LayoutLine>]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            a.len() == b.len()
                && a.iter().zip(b).all(|(a, b)| {
                    a.w == b.w
                        && a.glyphs.len() == b.glyphs.len()
                        && a.glyphs.iter().zip(&b.glyphs).all(|(a, b)| {
                            (a.start, a.end, a.x, a.y, a.w) == (b.start, b.end, b.x, b.y, b.w)
                        })
                })
        })
}

#[test]
fn a_new_height_keeps_every_line_laid_out() {
    let mut font_system = font_system();
    let mut buffer = buffer(&mut font_system, 200.0);
    let before: Vec<_> = buffer
        .lines
        .iter()
        .map(|line| line.layout_opt().unwrap().as_ptr())
        .collect();

    buffer.set_size(&mut font_system, Some(200.0), Some(37.0));
    buffer.set_size(&mut font_system, Some(200.0), Some(400.0));

    let after: Vec<_> = buffer
        .lines
        .iter()
        .map(|line| line.layout_opt().unwrap().as_ptr())
        .collect();
    assert_eq!(before, after);
}

#[test]
fn a_width_laid_out_again_matches_a_fresh_layout() {
    let mut font_system = font_system();
    let fresh_wide = layouts(&buffer(&mut font_system, 200.0));
    let fresh_narrow = layouts(&buffer(&mut font_system, 120.0));
    assert!(!same(&fresh_wide, &fresh_narrow));

    let mut buffer = buffer(&mut font_system, 200.0);
    for _ in 0..3 {
        buffer.set_size(&mut font_system, Some(120.0), None);
        assert!(same(&layouts(&buffer), &fresh_narrow));

        buffer.set_size(&mut font_system, Some(200.0), None);
        assert!(same(&layouts(&buffer), &fresh_wide));
    }
}

#[test]
fn an_ellipsis_set_and_cleared_matches_a_fresh_layout() {
    let mut font_system = font_system();
    let ellipsis = Ellipsize::End(EllipsizeHeightLimit::Lines(1));
    let fresh = layouts(&buffer(&mut font_system, 200.0));
    let mut fresh_clamped = buffer(&mut font_system, 200.0);
    fresh_clamped.set_ellipsize(&mut font_system, ellipsis);
    let fresh_clamped = layouts(&fresh_clamped);
    assert!(!same(&fresh, &fresh_clamped));

    let mut buffer = buffer(&mut font_system, 200.0);
    for wrap in [Wrap::Word, Wrap::Glyph, Wrap::Word] {
        buffer.set_wrap(&mut font_system, wrap);
        buffer.set_ellipsize(&mut font_system, ellipsis);
        buffer.set_ellipsize(&mut font_system, Ellipsize::None);
    }
    assert!(same(&layouts(&buffer), &fresh));

    buffer.set_ellipsize(&mut font_system, ellipsis);
    assert!(same(&layouts(&buffer), &fresh_clamped));
}
