use crossterm::{
    cursor::MoveTo,
    queue,
    style::{ContentStyle, PrintStyledContent},
    terminal::{BeginSynchronizedUpdate, EndSynchronizedUpdate},
};
use std::io::{self, Write};
use unicode_width::UnicodeWidthChar;

#[derive(Clone, PartialEq, Eq)]
struct Cell {
    text: String,
    style: ContentStyle,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            text: " ".into(),
            style: ContentStyle::default(),
        }
    }
}

pub(super) struct Frame {
    width: u16,
    rows: Vec<Vec<Cell>>,
}

impl Frame {
    pub(super) fn new((width, height): (u16, u16)) -> Self {
        Self {
            width,
            rows: vec![vec![Cell::default(); width.into()]; height.into()],
        }
    }

    pub(super) fn put(&mut self, x: u16, y: u16, text: &str, style: ContentStyle) {
        let Some(row) = self.rows.get_mut(usize::from(y)) else {
            return;
        };
        let mut x = usize::from(x);
        let mut previous = None::<usize>;
        for ch in text.chars() {
            let Some(width) = ch.width() else { continue };
            if width == 0 {
                if let Some(column) = previous {
                    row[column].text.push(ch);
                }
                continue;
            }
            if x + width > row.len() {
                break;
            }
            // Overlays can cover either half of a wide glyph.
            if x > 0
                && row[x].text.is_empty()
                && row[x - 1]
                    .text
                    .chars()
                    .next()
                    .is_some_and(|c| c.width() == Some(2))
            {
                row[x - 1] = Cell::default();
            }
            if x + width < row.len()
                && row[x + width - 1]
                    .text
                    .chars()
                    .next()
                    .is_some_and(|c| c.width() == Some(2))
            {
                row[x + width] = Cell::default();
            }
            row[x] = Cell {
                text: ch.to_string(),
                style,
            };
            if width == 2 {
                row[x + 1] = Cell {
                    text: String::new(),
                    style,
                };
            }
            previous = Some(x);
            x += width;
        }
    }
}

#[derive(Default)]
pub(super) struct Screen {
    previous: Option<Frame>,
}

impl Screen {
    pub(super) fn invalidate(&mut self) {
        self.previous = None;
    }

    pub(super) fn present(&mut self, out: &mut impl Write, frame: Frame) -> io::Result<()> {
        let mut bytes = Vec::new();
        for (y, row) in frame.rows.iter().enumerate() {
            if self.previous.as_ref().is_some_and(|previous| {
                previous.width == frame.width && previous.rows.get(y) == Some(row)
            }) {
                continue;
            }
            if bytes.is_empty() {
                queue!(bytes, BeginSynchronizedUpdate)?;
            }
            queue!(bytes, MoveTo(0, y as u16))?;
            for run in row.chunk_by(|a, b| a.style == b.style) {
                let text: String = run.iter().map(|cell| cell.text.as_str()).collect();
                queue!(bytes, PrintStyledContent(run[0].style.apply(text)))?;
            }
        }
        if !bytes.is_empty() {
            queue!(bytes, EndSynchronizedUpdate)?;
            out.write_all(&bytes)?;
            out.flush()?;
        }
        self.previous = Some(frame);
        Ok(())
    }
}
