// Changing only paint attributes (color, decorations, background) must not reshape a
// line, and must lay it out exactly as shaping it afresh with those attributes would.
use cosmic_text::{
    fontdb::Database, Attrs, AttrsList, Buffer, BufferLine, CacheKeyFlags, Color, Decoration,
    Family, FeatureTag, FontFeatures, FontSystem, LineEnding, Metrics, Shaping, Stretch, Style,
    Weight,
};
use std::path::PathBuf;

const TEXT: &str =
    "Plain, red and underlined words with a highlighted tail \u{5e9}\u{5dc}\u{5d5}\u{5dd}";

fn font_system() -> FontSystem {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("fonts");
    let mut db = Database::new();
    db.load_fonts_dir(dir);
    FontSystem::new_with_locale_and_db("en-US".into(), db)
}

fn base() -> Attrs<'static> {
    Attrs::new().family(Family::Name("Inter"))
}

fn painted() -> AttrsList {
    let mut list = AttrsList::new(&base());
    list.add_span(7..10, &base().color(Color::rgb(0xff, 0, 0)));
    let mut underlined = base();
    underlined.underline_opt = Some(Decoration::new());
    list.add_span(15..25, &underlined);
    let mut highlighted = base().metadata(7);
    highlighted.background_opt = Some(Color::rgb(0xff, 0xd6, 0x33));
    list.add_span(40..TEXT.len(), &highlighted);
    list
}

fn buffer(font_system: &mut FontSystem, attrs: &AttrsList) -> Buffer {
    let mut buffer = Buffer::new(font_system, Metrics::new(16.0, 20.0));
    buffer.set_size(font_system, Some(180.0), None);
    // Built shaped with `attrs` from the start, never through `set_attrs_list`.
    buffer.lines = vec![BufferLine::new(
        TEXT,
        LineEnding::None,
        attrs.clone(),
        Shaping::Advanced,
    )];
    buffer.shape_until_scroll(font_system, false);
    buffer
}

fn glyphs(buffer: &Buffer) -> String {
    format!("{:?}", buffer.lines[0].layout_opt().expect("laid out"))
}

#[test]
fn paint_change_repaints_without_reshaping() {
    let mut font_system = font_system();
    let fresh = buffer(&mut font_system, &painted());

    let mut repainted = buffer(&mut font_system, &AttrsList::new(&base()));
    assert!(repainted.lines[0].set_attrs_list(painted()));
    assert!(
        repainted.lines[0].shape_opt().is_some(),
        "a paint-only change kept the shape"
    );
    assert!(repainted.lines[0].layout_opt().is_none());
    repainted.shape_until_scroll(&mut font_system, false);

    assert_eq!(glyphs(&repainted), glyphs(&fresh));
}

#[test]
fn shaping_change_reshapes() {
    let mut font_system = font_system();
    let mut features = FontFeatures::new();
    features.enable(FeatureTag::SMALL_CAPS);
    for (name, attrs) in [
        ("family", base().family(Family::Name("Fira Mono"))),
        ("stretch", base().stretch(Stretch::Condensed)),
        ("style", base().style(Style::Italic)),
        ("weight", base().weight(Weight::BOLD)),
        ("flags", base().cache_key_flags(CacheKeyFlags::FAKE_ITALIC)),
        ("metrics", base().metrics(Metrics::new(20.0, 24.0))),
        ("letter spacing", base().letter_spacing(0.1)),
        ("features", base().font_features(features)),
    ] {
        let mut in_span = painted();
        in_span.add_span(0..5, &attrs);
        let mut in_defaults = AttrsList::new(&attrs);
        for (range, span) in painted().spans_iter() {
            in_defaults.add_span(range.clone(), &span.as_attrs());
        }
        for changed in [in_span, in_defaults] {
            let mut buffer = buffer(&mut font_system, &painted());
            assert!(buffer.lines[0].shape_opt().is_some());
            assert!(buffer.lines[0].set_attrs_list(changed.clone()), "{name}");
            assert!(buffer.lines[0].shape_opt().is_none(), "{name}");

            // And back again.
            buffer.shape_until_scroll(&mut font_system, false);
            assert!(buffer.lines[0].set_attrs_list(painted()), "{name}");
            assert!(buffer.lines[0].shape_opt().is_none(), "{name}");
        }
    }
}
