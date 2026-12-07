//! A line of plain text can hold paragraph separators other than `\n` and `\r`: U+2029,
//! U+0085 and U+001C to U+001E. Text on both sides of one is shaped as a single line, and
//! its glyphs, wrapping, hit testing and cursor must agree with the text's byte offsets.

use cosmic_text::{
    fontdb, Action, Align, Attrs, Buffer, Cursor, Edit, Editor, Family, FontSystem, LayoutGlyph,
    Metrics, Motion, Selection, Shaping, Wrap,
};
use unicode_segmentation::UnicodeSegmentation;

const LINE_HEIGHT: f32 = 20.0;
const SEPARATORS: [char; 5] = ['\u{2029}', '\u{85}', '\u{1c}', '\u{1d}', '\u{1e}'];
const PARAGRAPHS: [&str; 6] = [
    "",
    "abc de",
    "שלום עולם",
    "مرحبا بك",
    "12 (3)",
    "abc שלום 12",
];

fn font_system() -> FontSystem {
    let mut db = fontdb::Database::new();
    for font in ["NotoSans-Regular", "NotoSansHebrew", "NotoSansArabic"] {
        db.load_font_data(std::fs::read(format!("fonts/{font}.ttf")).unwrap());
    }
    FontSystem::new_with_locale_and_db("en-US".into(), db)
}

fn buffer(
    font_system: &mut FontSystem,
    text: &str,
    width: Option<f32>,
    wrap: Wrap,
    align: Option<Align>,
) -> Buffer {
    let mut buffer = Buffer::new(font_system, Metrics::new(14.0, LINE_HEIGHT));
    buffer.set_size(font_system, width, None);
    buffer.set_wrap(font_system, wrap);
    let attrs = Attrs::new().family(Family::Name("Noto Sans"));
    buffer.set_text(font_system, text, &attrs, Shaping::Advanced, align);
    buffer.shape_until_scroll(font_system, false);
    buffer
}

/// Every pair of paragraphs around every separator, and lines of several separators.
fn lines() -> Vec<String> {
    let mut lines = Vec::new();
    for separator in SEPARATORS {
        for before in PARAGRAPHS {
            for after in PARAGRAPHS {
                lines.push(format!("{before}{separator}{after}"));
            }
        }
        lines.push(format!("{separator}{separator}ש{separator}a{separator}"));
        lines.push(PARAGRAPHS.join(&separator.to_string()));
    }
    lines.push("abc\u{2029}שלום\u{85}abc\u{1c}\u{1d}مرحبا\u{1e}12".into());
    lines.push("\u{202e}abc\u{2029}\u{2067}שלום\u{85}abc".into());
    lines
}

/// Whether the glyph's cluster reads left to right on screen.
fn ltr(glyph: &LayoutGlyph) -> bool {
    glyph.level.is_ltr()
}

#[test]
fn a_line_takes_the_direction_of_its_first_paragraph() {
    let mut font_system = font_system();
    for (text, rtl) in [
        ("abc\u{2029}שלום", false),
        ("abc\u{85}مر", false),
        ("a.txt\u{1c}ש", false),
        ("\u{2029}שלום", false),
        ("12\u{2029}שלום", false),
        ("שלום\u{2029}abc", true),
        ("שלום\u{2029}12", true),
        ("مر\u{85}\u{85}", true),
    ] {
        let buffer = buffer(&mut font_system, text, None, Wrap::None, None);
        assert_eq!(buffer.lines.len(), 1, "{text:?}");
        let runs: Vec<_> = buffer.layout_runs().collect();
        assert_eq!(runs.len(), 1, "{text:?}");
        assert_eq!(runs[0].rtl, rtl, "{text:?}");

        // The paragraphs follow one another in that direction.
        let separator = text.find(SEPARATORS).unwrap();
        for before in runs[0].glyphs.iter().filter(|g| g.start < separator) {
            for after in runs[0].glyphs.iter().filter(|g| g.start > separator) {
                assert_eq!(after.x < before.x, rtl, "{text:?}");
            }
        }
    }
}

#[test]
fn wrapped_lines_cover_the_text_in_order() {
    let mut font_system = font_system();
    for text in lines() {
        for wrap in [Wrap::None, Wrap::Glyph, Wrap::Word, Wrap::WordOrGlyph] {
            for width in [None, Some(0.0), Some(30.0), Some(90.0)] {
                let buffer = buffer(&mut font_system, &text, width, wrap, None);
                let mut covered = vec![false; text.len()];
                let mut line_end = 0;
                for run in buffer.layout_runs() {
                    let mut run_end = line_end;
                    for glyph in run.glyphs {
                        assert!(
                            text.get(glyph.start..glyph.end).is_some(),
                            "{text:?}: {}..{}",
                            glyph.start,
                            glyph.end
                        );
                        assert!(glyph.start >= line_end, "{text:?} {wrap:?} {width:?}");
                        covered[glyph.start..glyph.end].fill(true);
                        run_end = run_end.max(glyph.end);
                    }
                    line_end = run_end;
                }
                for (i, c) in text.char_indices() {
                    assert!(
                        covered[i] || c.is_whitespace(),
                        "{text:?} {wrap:?} {width:?}: nothing for byte {i}"
                    );
                }
            }
        }
    }
}

#[test]
fn a_click_lands_on_the_glyph_under_it() {
    let mut font_system = font_system();
    for text in lines() {
        for align in [None, Some(Align::Center)] {
            let buffer = buffer(&mut font_system, &text, Some(90.0), Wrap::Word, align);
            for run in buffer.layout_runs() {
                for glyph in run.glyphs {
                    let cluster = &text[glyph.start..glyph.end];
                    if glyph.w < 1.0 || cluster.graphemes(true).count() != 1 {
                        continue;
                    }
                    for (x, right) in [(0.25, false), (0.75, true)] {
                        let cursor = buffer
                            .hit(glyph.x + glyph.w * x, run.line_top + 1.0)
                            .unwrap();
                        let index = if right == ltr(glyph) {
                            glyph.end
                        } else {
                            glyph.start
                        };
                        assert_eq!(cursor.index, index, "{text:?} {cluster:?} right={right}");
                    }
                }
            }
        }
    }
}

#[test]
fn the_cursor_walks_every_character() {
    let mut font_system = font_system();
    for text in lines() {
        let mut buffer = buffer(&mut font_system, &text, Some(90.0), Wrap::Word, None);
        let rtl = buffer.layout_runs().next().unwrap().rtl;
        let forward = if rtl { Motion::Left } else { Motion::Right };
        let back = if rtl { Motion::Right } else { Motion::Left };
        let mut stops: Vec<_> = text.grapheme_indices(true).map(|(i, _)| i).collect();
        stops.push(text.len());

        let mut cursor = Cursor::new(0, 0);
        let mut walk = |cursor: &mut Cursor, motion| {
            *cursor = buffer
                .cursor_motion(&mut font_system, *cursor, None, motion)
                .unwrap()
                .0;
            buffer.layout_cursor(&mut font_system, *cursor).unwrap();
            cursor.index
        };
        for &stop in &stops[1..] {
            assert_eq!(walk(&mut cursor, forward), stop, "{text:?}");
        }
        for &stop in stops.iter().rev().skip(1) {
            assert_eq!(walk(&mut cursor, back), stop, "{text:?}");
        }
    }
}

#[test]
fn an_editor_takes_pasted_separators() {
    let mut font_system = font_system();
    for text in lines() {
        let mut editor = Editor::new(buffer(&mut font_system, "", Some(90.0), Wrap::Word, None));
        editor.insert_string(&text, None);
        editor.shape_as_needed(&mut font_system, false);
        editor.set_selection(Selection::Normal(Cursor::new(0, 0)));
        assert_eq!(editor.copy_selection().as_deref(), Some(&*text));
        editor.set_selection(Selection::None);

        for _ in text.graphemes(true) {
            editor.action(&mut font_system, Action::Backspace);
            editor.shape_as_needed(&mut font_system, false);
        }
        let cursor = editor.cursor();
        assert_eq!((cursor.line, cursor.index), (0, 0), "{text:?}");
    }
}

#[test]
fn a_click_beside_aligned_text_goes_to_its_near_end() {
    let mut font_system = font_system();
    for (text, left, right) in [("centered", 0, 8), ("שלום", 8, 0)] {
        for align in [Align::Center, Align::Right, Align::Left] {
            let buffer = buffer(&mut font_system, text, Some(300.0), Wrap::Word, Some(align));
            let run = buffer.layout_runs().next().unwrap();
            let start = run.glyphs.iter().map(|g| g.x).fold(f32::MAX, f32::min);
            let end = run.glyphs.iter().map(|g| g.x + g.w).fold(0.0, f32::max);
            for (x, index) in [(start - 2.0, left), (end + 2.0, right)] {
                let cursor = buffer.hit(x, 5.0).unwrap();
                assert_eq!(cursor.index, index, "{text} {align:?} at {x}");
            }
        }
    }
}
