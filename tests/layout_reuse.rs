use cosmic_text::{
    fontdb, Align, Attrs, AttrsList, Buffer, Color, Ellipsize, EllipsizeHeightLimit, Family,
    FontSystem, LayoutLine, Metrics, Shaping, Wrap,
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

/// Where each line's layout is held, which tells whether it was made again.
fn places(buffer: &Buffer) -> Vec<*const LayoutLine> {
    buffer
        .lines
        .iter()
        .map(|line| line.layout_opt().unwrap().as_ptr())
        .collect()
}

#[test]
fn a_new_height_or_the_last_width_keeps_every_line_laid_out() {
    let mut font_system = font_system();
    let mut buffer = buffer(&mut font_system, 200.0);
    let wide = places(&buffer);

    buffer.set_size(&mut font_system, Some(120.0), None);
    let narrow = places(&buffer);
    for (wide, narrow) in wide.iter().zip(&narrow) {
        assert_ne!(wide, narrow);
    }

    for height in [Some(37.0), Some(400.0), None] {
        buffer.set_size(&mut font_system, Some(120.0), height);
        assert_eq!(places(&buffer), narrow);
    }

    buffer.set_size(&mut font_system, Some(200.0), None);
    assert_eq!(places(&buffer), wide);
}

#[test]
fn an_edited_line_drops_the_layout_it_kept() {
    let attrs = Attrs::new().family(Family::Name("Inter"));
    let red = attrs.clone().color(Color::rgb(0xff, 0, 0));
    let spaced = attrs.clone().letter_spacing(0.2);
    type Edit<'a> = &'a dyn Fn(&mut Buffer, &mut FontSystem);
    let edits: [(&str, Edit); 6] = [
        ("wrap breaks", &|buffer, _| {
            assert!(buffer.lines[0].set_wrap_breaks(vec![10]));
        }),
        ("text", &|buffer, font_system| {
            buffer.set_text(
                font_system,
                "Other words, as long as the line they take the place of.",
                &attrs,
                Shaping::Advanced,
                None,
            );
        }),
        ("color", &|buffer, _| {
            assert!(buffer.lines[0].set_attrs_list(AttrsList::new(&red)));
        }),
        ("letter spacing", &|buffer, _| {
            assert!(buffer.lines[0].set_attrs_list(AttrsList::new(&spaced)));
        }),
        ("alignment", &|buffer, _| {
            assert!(buffer.lines[0].set_align(Some(Align::Right)));
        }),
        ("font size", &|buffer, font_system| {
            buffer.set_metrics(font_system, Metrics::new(20.0, 20.0));
        }),
    ];

    for (name, edit) in edits {
        let mut font_system = font_system();
        let mut fresh = buffer(&mut font_system, 200.0);
        edit(&mut fresh, &mut font_system);
        fresh.shape_until_scroll(&mut font_system, false);

        let mut edited = buffer(&mut font_system, 200.0);
        let unedited = format!("{:?}", layouts(&edited));
        edited.set_size(&mut font_system, Some(120.0), None);
        edit(&mut edited, &mut font_system);
        edited.shape_until_scroll(&mut font_system, false);
        edited.set_size(&mut font_system, Some(200.0), None);

        let edited = format!("{:?}", layouts(&edited));
        assert_ne!(edited, unedited, "{name}");
        assert_eq!(edited, format!("{:?}", layouts(&fresh)), "{name}");
    }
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
