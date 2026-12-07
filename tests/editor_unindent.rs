use cosmic_text::{
    fontdb, Action, Attrs, Buffer, Cursor, Edit, Editor, FontSystem, Metrics, Shaping,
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
