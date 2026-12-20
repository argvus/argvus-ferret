//! Mouse support of the chat view. The wheel scrolls the transcript, and a
//! left-button drag selects transcript text, which is copied when the button
//! is released.
//!
//! Ferret draws the whole screen, so the terminal has no scrollback of the
//! conversation and cannot select it while the mouse is captured. Both are
//! handled here using the rendered transcript.

use std::time::{Duration, Instant};

use ratatui::buffer::Buffer;
use ratatui::layout::{Position, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::widgets::{Paragraph, Widget};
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

/// A wrapped transcript row and its column, in reading order.
type Cell = (usize, u16);

#[derive(Clone, Copy, Debug)]
pub(super) struct Selection {
  anchor: Cell,
  cursor: Cell,
  pub(super) dragging: bool,
  pub(super) pointer: Option<Position>,
  last_scroll: Instant,
}

impl Selection {
  pub(super) fn start(at: Position, area: Rect, offset: u16) -> Self {
    let cell = transcript_cell(at, area, offset);
    Self {
      anchor: cell,
      cursor: cell,
      dragging: true,
      pointer: None,
      last_scroll: Instant::now(),
    }
  }

  pub(super) fn extend(&mut self, to: Position, area: Rect, offset: u16) {
    self.pointer = Some(to);
    self.cursor = transcript_cell(to, area, offset);
  }

  pub(super) fn autoscroll(&mut self, area: Rect, offset: u16, end: u16, now: Instant) -> u16 {
    let Some(at) = self.pointer.filter(|_| self.dragging && !area.is_empty()) else {
      return offset;
    };
    if now.duration_since(self.last_scroll) < Duration::from_millis(50) {
      return offset;
    }
    let next = if at.y < area.top() || (area.height > 1 && at.y == area.top()) {
      offset.saturating_sub(1)
    } else if at.y >= area.bottom() || (area.height > 1 && at.y == area.bottom() - 1) {
      offset.saturating_add(1).min(end)
    } else {
      return offset;
    };
    self.last_scroll = now;
    self.extend(at, area, next);
    next
  }

  pub(super) fn is_empty(&self) -> bool {
    self.anchor == self.cursor
  }

  fn ordered(&self) -> (Cell, Cell) {
    (self.anchor.min(self.cursor), self.anchor.max(self.cursor))
  }

  pub(super) fn text(&self, mut paragraph: Paragraph<'_>, viewport: Rect) -> String {
    if viewport.is_empty() {
      return String::new();
    }
    let ((start, _), (end, _)) = self.ordered();
    let mut rows = Vec::new();
    let mut row = start;
    while row <= end {
      let offset = row.min(usize::from(u16::MAX)) as u16;
      let mut height = (end - usize::from(offset) + 1).min(usize::from(viewport.height));
      // Keep the last batch addressable by Paragraph's u16 scroll offset.
      if row < usize::from(u16::MAX) && row + height <= end {
        height = height.min(usize::from(u16::MAX) - row);
      }
      let area = Rect::new(0, 0, viewport.width, height as u16);
      let mut buffer = Buffer::empty(area);
      paragraph = paragraph.scroll((offset, 0));
      (&paragraph).render(area, &mut buffer);
      let block = selected_rows(&mut buffer, area, offset, self, false);
      rows.extend(block);
      row = usize::from(offset) + height;
    }
    rows.join("\n")
  }
}

fn transcript_cell(at: Position, area: Rect, offset: u16) -> Cell {
  let at = clamp(at, area);
  (
    usize::from(offset) + usize::from(at.y - area.y),
    at.x - area.x,
  )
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

pub(super) fn highlight(buffer: &mut Buffer, area: Rect, offset: u16, selection: &Selection) {
  selected_rows(buffer, area, offset, selection, true);
}

fn selected_rows(
  buffer: &mut Buffer,
  area: Rect,
  offset: u16,
  selection: &Selection,
  highlight: bool,
) -> Vec<String> {
  let mut lines = Vec::new();
  if area.is_empty() {
    return lines;
  }
  let ((start_row, start_col), (end_row, end_col)) = selection.ordered();
  for y in area.top()..area.bottom() {
    let row = usize::from(offset) + usize::from(y - area.y);
    if row < start_row || row > end_row {
      continue;
    }
    let first = if row == start_row { start_col } else { 0 };
    let last = if row == end_row {
      end_col
    } else {
      area.width - 1
    };
    let mut line = String::new();
    let mut hidden = 0usize;
    for x in first..=last.min(area.width - 1) {
      let cell = &mut buffer[(area.x + x, y)];
      if highlight {
        cell.set_style(Style::new().add_modifier(Modifier::REVERSED));
      } else if hidden > 0 {
        hidden -= 1;
      } else {
        let symbol = cell.symbol();
        line.push_str(symbol);
        hidden = symbol.width().saturating_sub(1);
      }
    }
    if !highlight {
      lines.push(line.trim_end().to_owned());
    }
  }
  lines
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
    let mut selection = Selection::start(Position::new(10, 1), area, 0);
    selection.extend(Position::new(6, 0), area, 0);
    highlight(&mut screen, area, 0, &selection);
    let text = selected_rows(&mut screen, area, 0, &selection, false).join("\n");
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
    let mut selection = Selection::start(Position::new(0, 1), area, 0);
    selection.extend(Position::new(40, 9), area, 0);
    assert_eq!(
      selected_rows(&mut screen, area, 0, &selection, false).join("\n"),
      "inside text"
    );
    assert!(!screen[(0, 2)].modifier.contains(Modifier::REVERSED));
  }

  #[test]
  fn a_wide_character_is_copied_once() {
    let mut screen = buffer(&["日本 ok"]);
    let area = screen.area;
    let mut selection = Selection::start(Position::new(0, 0), area, 0);
    selection.extend(Position::new(6, 0), area, 0);
    assert_eq!(
      selected_rows(&mut screen, area, 0, &selection, false).join("\n"),
      "日本 ok"
    );
  }

  #[test]
  fn holding_at_either_edge_copies_rows_outside_the_view() {
    use ratatui::widgets::Wrap;

    let area = Rect::new(0, 1, 8, 2);
    let paragraph = Paragraph::new("one\ntwo\nthree\nfour\nfive").wrap(Wrap { trim: false });
    let end = 3;
    for (start, anchor, edge, up) in [(0, 1, 2, false), (3, 2, 1, true)] {
      let mut selection =
        Selection::start(Position::new(if up { 7 } else { 0 }, anchor), area, start);
      let now = selection.last_scroll;
      let at = Position::new(if up { 0 } else { 7 }, edge);
      selection.extend(at, area, start);
      assert_eq!(selection.autoscroll(area, start, end, now), start);
      let mut offset = start;
      for tick in 1..=4 {
        offset = selection.autoscroll(area, offset, end, now + Duration::from_millis(tick * 50));
      }
      assert_eq!(offset, if up { 0 } else { end });
      assert_eq!(
        selection.text(paragraph.clone(), area),
        "one\ntwo\nthree\nfour\nfive"
      );
    }
  }

  #[test]
  fn returning_to_the_interior_stops_autoscroll() {
    let area = Rect::new(0, 1, 8, 3);
    let mut selection = Selection::start(Position::new(0, 2), area, 1);
    let now = selection.last_scroll;
    selection.extend(Position::new(3, 3), area, 1);
    let offset = selection.autoscroll(area, 1, 5, now + Duration::from_millis(50));
    assert_eq!(offset, 2);
    selection.extend(Position::new(3, 2), area, offset);
    assert_eq!(
      selection.autoscroll(area, offset, 5, now + Duration::from_millis(100)),
      offset
    );
  }

  #[test]
  fn copied_rows_use_the_paragraphs_word_wrapping() {
    use ratatui::widgets::Wrap;

    let area = Rect::new(0, 0, 5, 1);
    let paragraph = Paragraph::new("abc def ghi").wrap(Wrap { trim: false });
    let mut selection = Selection::start(Position::new(0, 0), area, 0);
    selection.extend(Position::new(4, 0), area, 2);
    assert_eq!(selection.text(paragraph, area), "abc\ndef\nghi");
  }

  #[test]
  fn a_click_without_a_drag_selects_nothing() {
    let area = Rect::new(0, 0, 8, 2);
    let selection = Selection::start(Position::new(3, 0), area, 0);
    assert!(selection.is_empty());
  }
}
