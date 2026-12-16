//! Mouse support of the chat view. The wheel scrolls the transcript, and a
//! left-button drag selects transcript text, which is copied when the button
//! is released.
//!
//! Ferret draws the whole screen, so the terminal has no scrollback of the
//! conversation and cannot select it while the mouse is captured. Both are
//! done here, on the cells of the last drawn frame.

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Modifier, Style};
use unicode_width::UnicodeWidthStr;

/// Rows the transcript moves for one wheel step.
const WHEEL_ROWS: u16 = 3;

/// The transcript position after one wheel step.
///
/// `position` is the stored position, where `u16::MAX` follows the end of the
/// transcript, and `end` is the last position that still fills the view.
/// Scrolling down onto the end follows the end again, so new output stays
/// visible.
pub(super) fn wheel(position: u16, end: u16, up: bool) -> u16 {
  let current = position.min(end);
  if up {
    return current.saturating_sub(WHEEL_ROWS);
  }
  let next = current.saturating_add(WHEEL_ROWS);
  if next >= end { u16::MAX } else { next }
}

/// Text selected with the mouse, as two screen cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Selection {
  anchor: Position,
  cursor: Position,
  /// The left button is still held.
  pub(super) dragging: bool,
}

impl Selection {
  /// A selection started by a press at `at`.
  pub(super) fn start(at: Position) -> Self {
    Self {
      anchor: at,
      cursor: at,
      dragging: true,
    }
  }

  /// Moves the free end of the selection to `to`, kept inside `area`.
  pub(super) fn extend(&mut self, to: Position, area: Rect) {
    self.cursor = clamp(to, area);
  }

  /// A press released where it started selects nothing.
  pub(super) fn is_empty(&self) -> bool {
    self.anchor == self.cursor
  }

  /// The two ends in reading order.
  fn ordered(&self) -> (Position, Position) {
    let key = |position: Position| (position.y, position.x);
    if key(self.anchor) <= key(self.cursor) {
      (self.anchor, self.cursor)
    } else {
      (self.cursor, self.anchor)
    }
  }
}

fn clamp(position: Position, area: Rect) -> Position {
  Position {
    x: position
      .x
      .clamp(area.left(), area.right().saturating_sub(1).max(area.left())),
    y: position
      .y
      .clamp(area.top(), area.bottom().saturating_sub(1).max(area.top())),
  }
}

/// Shows `selection` reversed in `area` and returns its text: one line per
/// row, without the blanks that end a row.
pub(super) fn highlight(buffer: &mut Buffer, area: Rect, selection: &Selection) -> String {
  if area.is_empty() {
    return String::new();
  }
  let (start, end) = selection.ordered();
  let (top, bottom) = (start.y.max(area.top()), end.y.min(area.bottom() - 1));
  let mut lines = Vec::new();
  for y in top..=bottom {
    let first = if y == start.y { start.x } else { area.left() };
    let last = if y == end.y { end.x } else { area.right() - 1 };
    let (first, last) = (first.max(area.left()), last.min(area.right() - 1));
    let mut line = String::new();
    let mut hidden = 0usize;
    for x in first..=last {
      let cell = &mut buffer[(x, y)];
      cell.set_style(Style::new().add_modifier(Modifier::REVERSED));
      // The cells after a wide character repeat no text.
      if hidden > 0 {
        hidden -= 1;
        continue;
      }
      let symbol = cell.symbol();
      line.push_str(symbol);
      hidden = symbol.width().saturating_sub(1);
    }
    lines.push(line.trim_end().to_owned());
  }
  lines.join("\n")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn the_wheel_moves_three_rows_and_follows_the_end_again() {
    // Following the end: the first step up starts from the last position.
    assert_eq!(wheel(u16::MAX, 40, true), 37);
    assert_eq!(wheel(2, 40, true), 0);
    assert_eq!(wheel(10, 40, false), 13);
    assert_eq!(wheel(37, 40, false), u16::MAX);
    // A transcript shorter than the view has nothing to scroll.
    assert_eq!(wheel(u16::MAX, 0, true), 0);
    assert_eq!(wheel(0, 0, false), u16::MAX);
  }

  fn buffer(rows: &[&str]) -> Buffer {
    Buffer::with_lines(rows.iter().copied())
  }

  #[test]
  fn a_drag_selects_text_in_reading_order_and_highlights_it() {
    let mut screen = buffer(&["hello world ", "second line ", "third       "]);
    let area = screen.area;
    // Dragged backwards, from the end of "line" up to "world".
    let mut selection = Selection::start(Position::new(10, 1));
    selection.extend(Position::new(6, 0), area);
    let text = highlight(&mut screen, area, &selection);
    assert_eq!(text, "world\nsecond line");
    assert!(
      screen[(6, 0)].modifier.contains(Modifier::REVERSED),
      "the selected cells are highlighted"
    );
    assert!(!screen[(5, 0)].modifier.contains(Modifier::REVERSED));
  }

  #[test]
  fn a_selection_stays_inside_the_transcript_area() {
    let mut screen = buffer(&["header      ", "inside text ", "footer      "]);
    let area = Rect::new(0, 1, 12, 1);
    let mut selection = Selection::start(Position::new(0, 1));
    selection.extend(Position::new(40, 9), area);
    assert_eq!(highlight(&mut screen, area, &selection), "inside text");
    assert!(!screen[(0, 2)].modifier.contains(Modifier::REVERSED));
  }

  #[test]
  fn a_wide_character_is_copied_once() {
    let mut screen = buffer(&["日本 ok"]);
    let area = screen.area;
    let mut selection = Selection::start(Position::new(0, 0));
    selection.extend(Position::new(6, 0), area);
    assert_eq!(highlight(&mut screen, area, &selection), "日本 ok");
  }

  #[test]
  fn a_click_without_a_drag_selects_nothing() {
    let selection = Selection::start(Position::new(3, 0));
    assert!(selection.is_empty());
  }
}
