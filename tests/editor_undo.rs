use cosmic_text::{
    fontdb, Action, Attrs, Buffer, Cursor, Edit, Editor, FontSystem, Metrics, Selection, Shaping,
};

fn font_system() -> FontSystem {
    let mut db = fontdb::Database::new();
    for font in ["Inter-Regular", "NotoSansHebrew"] {
        db.load_font_data(std::fs::read(format!("fonts/{font}.ttf")).unwrap());
    }
    FontSystem::new_with_locale_and_db("en-US".into(), db)
}

fn editor(font_system: &mut FontSystem, text: &str) -> Editor<'static> {
    let mut buffer = Buffer::new(font_system, Metrics::new(14.0, 20.0));
    buffer.set_size(font_system, Some(400.0), Some(400.0));
    buffer.set_text(font_system, text, &Attrs::new(), Shaping::Advanced, None);
    buffer.shape_until_scroll(font_system, false);
    Editor::new(buffer)
}

fn lines(editor: &Editor) -> Vec<String> {
    editor.with_buffer(|buffer| {
        buffer
            .lines
            .iter()
            .map(|line| line.text().to_owned())
            .collect()
    })
}

/// Reads everything an app reads after an edit.
fn check(editor: &mut Editor, font_system: &mut FontSystem) {
    let cursor = editor.cursor();
    editor.with_buffer(|buffer| {
        let text = buffer.lines[cursor.line].text();
        assert!(text.is_char_boundary(cursor.index));
    });
    editor.selection_bounds();
    editor.copy_selection();
    editor.shape_as_needed(font_system, false);
}

#[test]
fn undoing_a_paste_drops_the_selection_made_in_it() {
    let mut font_system = font_system();
    let mut editor = editor(&mut font_system, "");
    let font_system = &mut font_system;

    editor.action(font_system, Action::Paste("one\ntwo\nthree".into()));
    editor.shape_as_needed(font_system, false);
    editor.action(font_system, Action::TripleClick { x: 5, y: 50 });
    assert_eq!(editor.copy_selection().as_deref(), Some("three"));

    editor.action(font_system, Action::Undo);
    check(&mut editor, font_system);
    assert_eq!(editor.selection(), Selection::None);
    assert_eq!(lines(&editor), [""]);

    // Anything selected before a redo is just as stale.
    editor.set_selection(Selection::Normal(editor.cursor()));
    editor.action(font_system, Action::Redo);
    check(&mut editor, font_system);
    assert_eq!(editor.selection(), Selection::None);
    assert_eq!(editor.cursor(), Cursor::new(2, 5));
}

#[test]
fn undoing_an_unindent_never_leaves_the_selection_inside_a_letter() {
    let mut font_system = font_system();
    let text = "   \u{5e9}\u{5dc}\u{5d5}\u{5dd}";
    let mut editor = editor(&mut font_system, text);
    let font_system = &mut font_system;

    editor.set_cursor(Cursor::new(0, 3));
    editor.set_selection(Selection::Normal(Cursor::new(0, text.len())));
    editor.action(font_system, Action::Unindent);
    check(&mut editor, font_system);
    editor.action(font_system, Action::Undo);
    check(&mut editor, font_system);
    assert_eq!(editor.selection(), Selection::None);
    assert_eq!(lines(&editor), [text]);
    editor.action(font_system, Action::Redo);
    check(&mut editor, font_system);
    assert_eq!(lines(&editor), [text.trim()]);
}

#[test]
fn undo_puts_back_every_line_of_mixed_line_endings() {
    let mut font_system = font_system();
    let font_system = &mut font_system;
    let mut editor = editor(font_system, "one\r\rtwo");
    let all = |editor: &mut Editor| {
        editor.set_selection(Selection::Normal(Cursor::new(0, 0)));
        let (line, index) =
            editor.with_buffer(|b| (b.lines.len() - 1, b.lines.last().unwrap().text().len()));
        editor.set_cursor(Cursor::new(line, index));
    };

    // Leaves "\n" and "\r" endings side by side.
    editor.set_cursor(Cursor::new(1, 0));
    editor.action(font_system, Action::Enter);
    editor.set_cursor(Cursor::new(3, 3));
    editor.action(font_system, Action::Insert('!'));
    assert_eq!(lines(&editor), ["one", "", "", "two!"]);

    all(&mut editor);
    editor.action(font_system, Action::Delete);
    editor.action(font_system, Action::Undo);
    assert_eq!(lines(&editor), ["one", "", "", "two!"]);
    editor.action(font_system, Action::Undo);
    editor.action(font_system, Action::Undo);
    check(&mut editor, font_system);
    assert_eq!(lines(&editor), ["one", "", "two"]);
}

#[test]
fn tells_what_undo_and_redo_have_left() {
    let mut font_system = font_system();
    let mut editor = editor(&mut font_system, "one");
    let font_system = &mut font_system;
    let left = |editor: &Editor| (editor.can_undo(), editor.can_redo());
    assert_eq!(left(&editor), (false, false));

    // Nothing to delete before the first letter.
    editor.action(font_system, Action::Backspace);
    assert_eq!(left(&editor), (false, false));

    editor.action(font_system, Action::Insert('a'));
    editor.action(font_system, Action::Paste("bc".into()));
    assert_eq!(left(&editor), (true, false));
    editor.action(font_system, Action::Undo);
    assert_eq!(left(&editor), (true, true));
    editor.action(font_system, Action::Undo);
    assert_eq!(left(&editor), (false, true));
    assert_eq!(lines(&editor), ["one"]);

    editor.action(font_system, Action::Redo);
    assert_eq!(left(&editor), (true, true));
    editor.action(font_system, Action::Insert('d'));
    assert_eq!(left(&editor), (true, false));
}
