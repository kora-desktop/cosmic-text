use cosmic_text::{
    fontdb, Action, Attrs, Buffer, Cursor, Edit, Editor, FontSystem, Metrics, Selection, Shaping,
};

fn font_system() -> FontSystem {
    let mut db = fontdb::Database::new();
    db.load_font_data(std::fs::read("fonts/Inter-Regular.ttf").unwrap());
    FontSystem::new_with_locale_and_db("en-US".into(), db)
}

#[test]
fn unindenting_from_inside_the_indent_keeps_the_cursor_in_the_line() {
    let mut font_system = font_system();
    for index in 0..=7 {
        let mut buffer = Buffer::new(&mut font_system, Metrics::new(14.0, 20.0));
        buffer.set_text(
            &mut font_system,
            "   word",
            &Attrs::new(),
            Shaping::Advanced,
            None,
        );
        let mut editor = Editor::new(buffer);
        editor.set_cursor(Cursor::new(0, index));
        editor.action(&mut font_system, Action::Unindent);
        assert_eq!(editor.cursor().index, index.saturating_sub(3));
    }
}

fn unindented(text: &str, cursor: usize, selection: usize) -> (String, usize, Selection) {
    let mut font_system = font_system();
    let mut buffer = Buffer::new(&mut font_system, Metrics::new(14.0, 20.0));
    buffer.set_text(
        &mut font_system,
        text,
        &Attrs::new(),
        Shaping::Advanced,
        None,
    );
    let mut editor = Editor::new(buffer);
    editor.set_tab_width(&mut font_system, 4);
    editor.set_cursor(Cursor::new(0, cursor));
    editor.set_selection(Selection::Normal(Cursor::new(0, selection)));
    editor.action(&mut font_system, Action::Unindent);
    editor.copy_selection();
    let text = editor.with_buffer(|buffer| buffer.lines[0].text().to_owned());
    (text, editor.cursor().index, editor.selection())
}

#[test]
fn unindenting_keeps_a_selection_that_starts_inside_the_indent() {
    for start in 0..=7_usize {
        let expected = Cursor::new(0, start.saturating_sub(3));
        // The end dragged to and the end dragged from move alike.
        assert_eq!(
            unindented("   word", 7, start),
            ("word".into(), 4, Selection::Normal(expected))
        );
        assert_eq!(
            unindented("   word", start, 7),
            (
                "word".into(),
                expected.index,
                Selection::Normal(Cursor::new(0, 4))
            )
        );
    }
}

#[test]
fn unindenting_a_deep_indent_stops_at_the_tab_stop_it_removes() {
    // Ten spaces at a tab width of four lose the last two.
    for (index, expected) in [(4, 4), (8, 8), (9, 8), (10, 8), (11, 9)] {
        assert_eq!(
            unindented("          word", index, index),
            (
                "        word".into(),
                expected,
                Selection::Normal(Cursor::new(0, expected))
            )
        );
    }
}
