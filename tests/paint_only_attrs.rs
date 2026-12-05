// Changing only paint attributes (color, decorations, background) must not reshape a
// line, and must lay it out exactly as shaping it afresh with those attributes would.
use cosmic_text::{
    fontdb::Database, Attrs, AttrsList, Buffer, BufferLine, Color, Decoration, Family, FontSystem,
    LineEnding, Metrics, Shaping, Weight,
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
    let mut buffer = buffer(&mut font_system, &painted());
    let mut bold = painted();
    bold.add_span(0..5, &base().weight(Weight::BOLD));
    assert!(buffer.lines[0].set_attrs_list(bold));
    assert!(buffer.lines[0].shape_opt().is_none());

    let mut spaced = painted();
    spaced.add_span(0..5, &base().letter_spacing(0.1));
    buffer.shape_until_scroll(&mut font_system, false);
    assert!(buffer.lines[0].set_attrs_list(spaced));
    assert!(buffer.lines[0].shape_opt().is_none());
}
