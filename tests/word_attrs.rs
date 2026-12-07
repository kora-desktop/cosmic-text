use cosmic_text::{fontdb, Attrs, AttrsList, Family, FontSystem, ShapeLine, Shaping};

/// The font family each byte of `text` is shaped in, when `span` is set in Fira Mono
/// and the rest in Inter.
fn families(text: &str, span: core::ops::Range<usize>) -> Vec<String> {
    let mut db = fontdb::Database::new();
    for font in ["Inter-Regular", "FiraMono-Medium"] {
        db.load_font_data(std::fs::read(format!("fonts/{font}.ttf")).unwrap());
    }
    let mut font_system = FontSystem::new_with_locale_and_db("en-US".into(), db);
    let mut attrs = AttrsList::new(&Attrs::new().family(Family::Name("Inter")));
    attrs.add_span(
        span,
        &Attrs::new()
            .family(Family::Name("Fira Mono"))
            .weight(fontdb::Weight::MEDIUM),
    );
    let line = ShapeLine::new(&mut font_system, text, &attrs, Shaping::Advanced, 8);
    line.spans
        .iter()
        .flat_map(|span| &span.words)
        .flat_map(|word| &word.glyphs)
        .flat_map(|glyph| {
            let face = font_system.db().face(glyph.font_id).unwrap();
            vec![face.families[0].0.clone(); glyph.end - glyph.start]
        })
        .collect()
}

#[test]
fn a_word_partly_in_a_span_keeps_its_own_fonts() {
    for (text, span) in [
        ("bold", 0..2),
        ("bold", 2..4),
        ("bold", 1..3),
        ("a bold b", 2..4),
        ("a bold b", 0..8),
    ] {
        let families = families(text, span.clone());
        assert_eq!(families.len(), text.len());
        for (i, family) in families.iter().enumerate() {
            let expected = if span.contains(&i) {
                "Fira Mono"
            } else {
                "Inter"
            };
            assert_eq!(family, expected, "{text:?} {span:?} byte {i}");
        }
    }
}
