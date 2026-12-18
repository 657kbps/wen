use std::ops::Range;
use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId, ElementInputHandler,
    Entity, EntityInputHandler, FocusHandle, Focusable, GlobalElementId, Hsla, InspectorElementId,
    LayoutId, LineLayout, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad,
    Pixels, Point, ShapedGlyph, ShapedGlyphs, ShapedLine, ShapedRun, SharedString, Style, Task,
    TextAlign, TextRun, UTF16Selection, UnderlineStyle, Window, actions, div, fill, point,
    prelude::*, px, size,
};
use unicode_segmentation::UnicodeSegmentation;

use crate::kinsoku::wrap_paragraph_kinsoku;

actions!(
    wen_editor,
    [
        Backspace,
        Delete,
        WordBackspace,
        WordDelete,
        Enter,
        Left,
        Right,
        Up,
        Down,
        SelectLeft,
        SelectRight,
        SelectUp,
        SelectDown,
        Home,
        End,
        SelectHome,
        SelectEnd,
        DocStart,
        DocEnd,
        SelectAll,
        Copy,
        Cut,
        Paste,
        Undo,
        Redo,
    ]
);

pub fn bind_editor_keys(cx: &mut App) {
    cx.bind_keys([
        gpui::KeyBinding::new("backspace", Backspace, Some("WenEditor")),
        gpui::KeyBinding::new("delete", Delete, Some("WenEditor")),
        gpui::KeyBinding::new("ctrl-backspace", WordBackspace, Some("WenEditor")),
        gpui::KeyBinding::new("alt-backspace", WordBackspace, Some("WenEditor")),
        gpui::KeyBinding::new("ctrl-delete", WordDelete, Some("WenEditor")),
        gpui::KeyBinding::new("alt-delete", WordDelete, Some("WenEditor")),
        gpui::KeyBinding::new("enter", Enter, Some("WenEditor")),
        gpui::KeyBinding::new("left", Left, Some("WenEditor")),
        gpui::KeyBinding::new("right", Right, Some("WenEditor")),
        gpui::KeyBinding::new("up", Up, Some("WenEditor")),
        gpui::KeyBinding::new("down", Down, Some("WenEditor")),
        gpui::KeyBinding::new("shift-left", SelectLeft, Some("WenEditor")),
        gpui::KeyBinding::new("shift-right", SelectRight, Some("WenEditor")),
        gpui::KeyBinding::new("shift-up", SelectUp, Some("WenEditor")),
        gpui::KeyBinding::new("shift-down", SelectDown, Some("WenEditor")),
        gpui::KeyBinding::new("home", Home, Some("WenEditor")),
        gpui::KeyBinding::new("end", End, Some("WenEditor")),
        gpui::KeyBinding::new("shift-home", SelectHome, Some("WenEditor")),
        gpui::KeyBinding::new("shift-end", SelectEnd, Some("WenEditor")),
        gpui::KeyBinding::new("ctrl-home", DocStart, Some("WenEditor")),
        gpui::KeyBinding::new("ctrl-end", DocEnd, Some("WenEditor")),
        gpui::KeyBinding::new("ctrl-a", SelectAll, Some("WenEditor")),
        gpui::KeyBinding::new("cmd-a", SelectAll, Some("WenEditor")),
        gpui::KeyBinding::new("ctrl-c", Copy, Some("WenEditor")),
        gpui::KeyBinding::new("cmd-c", Copy, Some("WenEditor")),
        gpui::KeyBinding::new("ctrl-x", Cut, Some("WenEditor")),
        gpui::KeyBinding::new("cmd-x", Cut, Some("WenEditor")),
        gpui::KeyBinding::new("ctrl-v", Paste, Some("WenEditor")),
        gpui::KeyBinding::new("cmd-v", Paste, Some("WenEditor")),
        gpui::KeyBinding::new("ctrl-z", Undo, Some("WenEditor")),
        gpui::KeyBinding::new("cmd-z", Undo, Some("WenEditor")),
        gpui::KeyBinding::new("ctrl-shift-z", Redo, Some("WenEditor")),
        gpui::KeyBinding::new("cmd-shift-z", Redo, Some("WenEditor")),
        gpui::KeyBinding::new("ctrl-y", Redo, Some("WenEditor")),
    ]);
}

#[derive(Clone, Debug)]
pub enum PlainTextEditorEvent {
    Changed(String),
    CenterCaret {
        /// Y coordinate of the caret relative to the editor element top.
        caret_y: f32,
        /// Height of one line in pixels.
        line_height: f32,
        smooth: bool,
    },
}

#[derive(Clone)]
struct HistoryEntry {
    content: String,
    selection: Range<usize>,
    selection_reversed: bool,
}

enum VisualLineContent {
    /// Full `ShapedLine` used for empty lines, single-line unmarked paragraphs,
    /// IME composition (marked) lines, and non-monotonic BiDi fallback.
    Shaped(ShapedLine),
    /// Slice of an already-shaped paragraph `LineLayout` — avoids a redundant
    /// second HarfBuzz pass for every wrapped line.
    Sliced { layout: LineLayout, color: Hsla },
}

impl VisualLineContent {
    fn x_for_index(&self, idx: usize) -> Pixels {
        match self {
            Self::Shaped(s) => s.x_for_index(idx),
            Self::Sliced { layout, .. } => layout.x_for_index(idx),
        }
    }

    fn closest_index_for_x(&self, x: Pixels) -> usize {
        match self {
            Self::Shaped(s) => s.closest_index_for_x(x),
            Self::Sliced { layout, .. } => layout.closest_index_for_x(x),
        }
    }

    fn paint(&self, origin: Point<Pixels>, line_height: Pixels, window: &mut Window, cx: &mut App) {
        match self {
            Self::Shaped(s) => {
                let _ = s.paint(origin, line_height, TextAlign::Left, None, window, cx);
            }
            Self::Sliced { layout, color } => {
                let padding_top = (line_height - layout.ascent - layout.descent) / 2.0;
                let baseline_offset = point(px(0.0), padding_top + layout.ascent);
                let text_system = cx.text_system().clone();
                let content_mask = window.content_mask().bounds;
                for run in &layout.runs {
                    let max_glyph_size =
                        text_system.bounding_box(run.font_id, layout.font_size).size;
                    for glyph in &run.glyphs {
                        let glyph_origin = point(origin.x + glyph.position.x, origin.y);
                        let max_glyph_bounds = Bounds {
                            origin: glyph_origin,
                            size: max_glyph_size,
                        };
                        if max_glyph_bounds.intersects(&content_mask) {
                            if glyph.is_emoji {
                                let _ = window.paint_emoji(
                                    glyph_origin + baseline_offset,
                                    run.font_id,
                                    glyph.id,
                                    layout.font_size,
                                );
                            } else {
                                let _ = window.paint_glyph(
                                    glyph_origin + baseline_offset,
                                    run.font_id,
                                    glyph.id,
                                    layout.font_size,
                                    *color,
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}

struct VisualLine {
    /// Byte range relative to the containing paragraph.
    local_range: Range<usize>,
    content: VisualLineContent,
}

struct ParagraphLayout {
    raw_text: String,
    marked_local: Option<Range<usize>>,
    byte_range: Range<usize>,
    top_y: Pixels,
    height: Pixels,
    lines: Vec<VisualLine>,
}

impl ParagraphLayout {
    fn row_count(&self) -> usize {
        self.lines.len().max(1)
    }

    fn position_for_local_index(&self, local_idx: usize, line_height: Pixels) -> Point<Pixels> {
        let clamped = local_idx.min(self.byte_range.len());
        for (row, vl) in self.lines.iter().enumerate() {
            let is_last = row + 1 == self.lines.len();
            if clamped < vl.local_range.end || is_last {
                let in_line = clamped
                    .saturating_sub(vl.local_range.start)
                    .min(vl.local_range.len());
                let x = if vl.local_range.is_empty() {
                    px(0.0)
                } else {
                    vl.content.x_for_index(in_line)
                };
                return point(x, line_height * row as f32);
            }
        }
        point(px(0.0), px(0.0))
    }

    fn closest_local_index_for_position(&self, pos: Point<Pixels>, line_height: Pixels) -> usize {
        if self.lines.is_empty() || self.byte_range.is_empty() {
            return 0;
        }
        let lh = f32::from(line_height).max(1.0);
        let row = (f32::from(pos.y) / lh)
            .floor()
            .clamp(0.0, (self.lines.len() - 1) as f32) as usize;
        let vl = &self.lines[row];
        if vl.local_range.is_empty() {
            return vl.local_range.start;
        }
        let idx = vl.content.closest_index_for_x(pos.x.max(px(0.0)));
        vl.local_range.start + idx.min(vl.local_range.len())
    }
}

#[derive(Clone, PartialEq)]
struct LayoutKey {
    content_version: u64,
    wrap_width_tenths: i32,
    font_family: SharedString,
    font_size_tenths: i32,
    line_height_tenths: i32,
    paragraph_spacing_tenths: i32,
    text_color: Hsla,
    marked_range: Option<Range<usize>>,
}

#[derive(Clone, PartialEq)]
struct StyleKey {
    wrap_width_tenths: i32,
    font_family: SharedString,
    font_size_tenths: i32,
    line_height_tenths: i32,
    paragraph_spacing_tenths: i32,
    text_color: Hsla,
}

struct EditorLayoutCache {
    paragraphs: Vec<ParagraphLayout>,
    total_height: Pixels,
    line_height: Pixels,
    bounds: Bounds<Pixels>,
    key: LayoutKey,
    style_key: StyleKey,
}

pub struct PlainTextEditor {
    focus_handle: FocusHandle,
    content: String,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    preferred_x: Option<Pixels>,
    is_selecting: bool,
    layout: Option<EditorLayoutCache>,
    content_version: u64,
    font_family: SharedString,
    font_size: Pixels,
    line_height: Pixels,
    paragraph_spacing: Pixels,
    bottom_padding: Pixels,
    text_color: Hsla,
    selection_bg: Hsla,
    last_blink: Instant,
    blink_task: Option<Task<()>>,
    undo_stack: Vec<HistoryEntry>,
    redo_stack: Vec<HistoryEntry>,
    last_edit_time: Option<Instant>,
    last_edit_was_insert: bool,
    pending_center: Option<bool>, // Some(smooth)
}

impl gpui::EventEmitter<PlainTextEditorEvent> for PlainTextEditor {}

impl PlainTextEditor {
    pub fn new(cx: &mut Context<Self>, initial_text: String) -> Self {
        let normalized = initial_text.replace("\r\n", "\n").replace('\r', "\n");
        let end = normalized.len();
        Self {
            focus_handle: cx.focus_handle(),
            content: normalized,
            selected_range: end..end,
            selection_reversed: false,
            marked_range: None,
            preferred_x: None,
            is_selecting: false,
            layout: None,
            content_version: 0,
            font_family: gpui::Font::from(gpui::font(".SystemUIFont")).family,
            font_size: px(18.0),
            line_height: px(27.0),
            paragraph_spacing: px(27.0),
            bottom_padding: px(360.0),
            text_color: gpui::black(),
            selection_bg: gpui::black().opacity(0.2),
            last_blink: Instant::now(),
            blink_task: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_edit_time: None,
            last_edit_was_insert: false,
            pending_center: Some(false),
        }
    }

    pub fn reset_content(
        &mut self,
        text: String,
        pending_center: Option<bool>,
        cx: &mut Context<Self>,
    ) {
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let end = normalized.len();
        self.content = normalized;
        self.selected_range = end..end;
        self.selection_reversed = false;
        self.marked_range = None;
        self.preferred_x = None;
        self.layout = None;
        self.content_version = self.content_version.wrapping_add(1);
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_edit_time = None;
        self.last_edit_was_insert = false;
        self.pending_center = pending_center;
        self.last_blink = Instant::now();
        cx.notify();
    }

    pub fn apply_style(
        &mut self,
        font_family: SharedString,
        font_size_px: f32,
        line_height_mult: f32,
        paragraph_spacing_em: f32,
        viewport_height_px: f32,
        text_color: Hsla,
        selection_bg: Hsla,
    ) {
        self.font_family = font_family;
        self.font_size = px(font_size_px);
        self.line_height = px(font_size_px * line_height_mult);
        self.paragraph_spacing = px(font_size_px * paragraph_spacing_em);
        self.bottom_padding = px((viewport_height_px * 0.5).max(160.0));
        self.text_color = text_color;
        self.selection_bg = selection_bg;
    }

    pub fn ensure_blink_timer(&mut self, is_focused: bool, cx: &mut Context<Self>) {
        if !is_focused {
            self.blink_task = None;
            return;
        }
        if self.blink_task.is_some() {
            return;
        }
        self.blink_task = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(530))
                    .await;
                let keep_going = this
                    .update(cx, |editor, cx| {
                        if editor.blink_task.is_none() {
                            return false;
                        }
                        cx.notify();
                        true
                    })
                    .unwrap_or(false);
                if !keep_going {
                    break;
                }
            }
        }));
    }

    pub fn focus_end(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let end = self.content.len();
        self.selected_range = end..end;
        self.selection_reversed = false;
        self.preferred_x = None;
        self.last_blink = Instant::now();
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub fn caret_y_in_editor(&self) -> Option<(f32, f32)> {
        let layout = self.layout.as_ref()?;
        let cursor = self.cursor_offset();
        let (para, local_idx) = self.find_paragraph(layout, cursor);
        let pos = para.position_for_local_index(local_idx, layout.line_height);
        Some((f32::from(para.top_y + pos.y), f32::from(layout.line_height)))
    }

    fn make_style_key(&self, wrap_width: Pixels) -> StyleKey {
        StyleKey {
            wrap_width_tenths: (f32::from(wrap_width.max(px(64.0))) * 10.0).round() as i32,
            font_family: self.font_family.clone(),
            font_size_tenths: (f32::from(self.font_size) * 10.0).round() as i32,
            line_height_tenths: (f32::from(self.line_height) * 10.0).round() as i32,
            paragraph_spacing_tenths: (f32::from(self.paragraph_spacing) * 10.0).round() as i32,
            text_color: self.text_color,
        }
    }

    fn make_layout_key(&self, style_key: &StyleKey) -> LayoutKey {
        LayoutKey {
            content_version: self.content_version,
            wrap_width_tenths: style_key.wrap_width_tenths,
            font_family: style_key.font_family.clone(),
            font_size_tenths: style_key.font_size_tenths,
            line_height_tenths: style_key.line_height_tenths,
            paragraph_spacing_tenths: style_key.paragraph_spacing_tenths,
            text_color: style_key.text_color,
            marked_range: self.marked_range.clone(),
        }
    }

    /// Shape (or incrementally update) the cached layout once for the current content & style.
    /// Eliminates redundant HarfBuzz shaping across initial open, `request_layout`, `prepaint`,
    /// cursor blinks, and mouse moves.
    pub fn ensure_layout(&mut self, wrap_width: Pixels, window: &Window) -> (f32, f32) {
        let style_key = self.make_style_key(wrap_width);
        let key = self.make_layout_key(&style_key);

        if let Some(existing) = self.layout.as_ref()
            && existing.key == key
        {
            return self
                .caret_y_in_editor()
                .unwrap_or((0.0, f32::from(self.line_height)));
        }

        let reuse_prev = self
            .layout
            .as_mut()
            .filter(|prev| prev.style_key == style_key)
            .map(|prev| std::mem::take(&mut prev.paragraphs));

        let (paragraphs, total_height) = shape_paragraphs(
            &self.content,
            self.marked_range.as_ref(),
            wrap_width,
            self.font_family.clone(),
            self.font_size,
            self.line_height,
            self.paragraph_spacing,
            self.text_color,
            window,
            reuse_prev,
        );

        let prev_bounds = self.layout.as_ref().map(|l| l.bounds).unwrap_or_default();

        self.layout = Some(EditorLayoutCache {
            paragraphs,
            total_height,
            line_height: self.line_height,
            bounds: prev_bounds,
            key,
            style_key,
        });

        self.caret_y_in_editor()
            .unwrap_or((0.0, f32::from(self.line_height)))
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn push_history(&mut self, is_insert: bool) {
        let now = Instant::now();
        let coalesce = is_insert
            && self.last_edit_was_insert
            && self
                .last_edit_time
                .is_some_and(|t| now.duration_since(t) < Duration::from_millis(600));

        if !coalesce {
            self.undo_stack.push(HistoryEntry {
                content: self.content.clone(),
                selection: self.selected_range.clone(),
                selection_reversed: self.selection_reversed,
            });
            if self.undo_stack.len() > 200 {
                self.undo_stack.remove(0);
            }
        }
        self.redo_stack.clear();
        self.last_edit_time = Some(now);
        self.last_edit_was_insert = is_insert;
    }

    fn move_to(&mut self, offset: usize, keep_preferred_x: bool, cx: &mut Context<Self>) {
        let clamped = offset.min(self.content.len());
        self.selected_range = clamped..clamped;
        self.selection_reversed = false;
        if !keep_preferred_x {
            self.preferred_x = None;
        }
        self.last_blink = Instant::now();
        cx.notify();
    }

    fn select_to(&mut self, offset: usize, keep_preferred_x: bool, cx: &mut Context<Self>) {
        let clamped = offset.min(self.content.len());
        if self.selection_reversed {
            self.selected_range.start = clamped;
        } else {
            self.selected_range.end = clamped;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        if !keep_preferred_x {
            self.preferred_x = None;
        }
        self.last_blink = Instant::now();
        cx.notify();
    }

    fn previous_grapheme(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_grapheme(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    fn previous_word_boundary(&self, offset: usize) -> usize {
        let prefix = &self.content[..offset];
        let mut chars = prefix.char_indices().rev().peekable();
        // Skip trailing whitespace
        while let Some(&(_, c)) = chars.peek() {
            if c.is_whitespace() {
                chars.next();
            } else {
                break;
            }
        }
        let Some(&(last_idx, last_c)) = chars.peek() else {
            return 0;
        };
        let is_word = last_c.is_alphanumeric() || last_c == '_';
        let mut boundary = last_idx;
        for (idx, c) in chars {
            let cur_is_word = c.is_alphanumeric() || c == '_';
            if cur_is_word != is_word || c.is_whitespace() {
                break;
            }
            boundary = idx;
        }
        boundary
    }

    fn next_word_boundary(&self, offset: usize) -> usize {
        let suffix = &self.content[offset..];
        let mut chars = suffix.char_indices().peekable();
        while let Some(&(_, c)) = chars.peek() {
            if c.is_whitespace() {
                chars.next();
            } else {
                break;
            }
        }
        let Some(&(_, first_c)) = chars.peek() else {
            return self.content.len();
        };
        let is_word = first_c.is_alphanumeric() || first_c == '_';
        for (idx, c) in chars {
            let cur_is_word = c.is_alphanumeric() || c == '_';
            if cur_is_word != is_word || c.is_whitespace() {
                return offset + idx;
            }
        }
        self.content.len()
    }

    fn word_range_at(&self, offset: usize) -> Range<usize> {
        let start = self
            .content
            .split_word_bound_indices()
            .find_map(|(idx, word)| {
                let end = idx + word.len();
                (offset >= idx && offset <= end).then_some(idx..end)
            });
        start.unwrap_or(offset..offset)
    }

    fn paragraph_range_at(&self, offset: usize) -> Range<usize> {
        let start = self.content[..offset]
            .rfind('\n')
            .map(|i| i + 1)
            .unwrap_or(0);
        let end = self.content[offset..]
            .find('\n')
            .map(|i| offset + i)
            .unwrap_or(self.content.len());
        start..end
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8 = 0;
        let mut utf16 = 0;
        for ch in self.content.chars() {
            if utf16 >= offset {
                break;
            }
            utf16 += ch.len_utf16();
            utf8 += ch.len_utf8();
        }
        utf8
    }

    fn offset_to_utf16(&self, offset: usize) -> usize {
        let clamped = offset.min(self.content.len());
        self.content[..clamped].encode_utf16().count()
    }

    fn range_to_utf16(&self, range: &Range<usize>) -> Range<usize> {
        self.offset_to_utf16(range.start)..self.offset_to_utf16(range.end)
    }

    fn range_from_utf16(&self, range_utf16: &Range<usize>) -> Range<usize> {
        self.offset_from_utf16(range_utf16.start)..self.offset_from_utf16(range_utf16.end)
    }

    fn find_paragraph<'a>(
        &self,
        layout: &'a EditorLayoutCache,
        byte_offset: usize,
    ) -> (&'a ParagraphLayout, usize) {
        for para in &layout.paragraphs {
            if byte_offset <= para.byte_range.end {
                let local = byte_offset.saturating_sub(para.byte_range.start);
                return (para, local.min(para.byte_range.len()));
            }
        }
        let last = layout.paragraphs.last().expect("at least one paragraph");
        (last, last.byte_range.len())
    }

    fn find_paragraph_index(&self, layout: &EditorLayoutCache, byte_offset: usize) -> usize {
        for (i, para) in layout.paragraphs.iter().enumerate() {
            if byte_offset <= para.byte_range.end {
                return i;
            }
        }
        layout.paragraphs.len().saturating_sub(1)
    }

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        let Some(layout) = self.layout.as_ref() else {
            return self.content.len();
        };
        let local_x = (position.x - layout.bounds.left()).max(px(0.0));
        let local_y = position.y - layout.bounds.top();
        if local_y <= px(0.0) {
            return 0;
        }

        for para in &layout.paragraphs {
            let para_bottom = para.top_y + para.height;
            if local_y < para_bottom {
                let py = (local_y - para.top_y).max(px(0.0));
                if para.byte_range.is_empty() {
                    return para.byte_range.start;
                }
                let local_idx =
                    para.closest_local_index_for_position(point(local_x, py), layout.line_height);
                return para.byte_range.start + local_idx.min(para.byte_range.len());
            }
        }
        self.content.len()
    }

    fn vertical_target(&mut self, delta_lines: isize) -> usize {
        let Some(layout) = self.layout.as_ref() else {
            return self.cursor_offset();
        };
        let cursor = self.cursor_offset();
        let para_idx = self.find_paragraph_index(layout, cursor);
        let para = &layout.paragraphs[para_idx];
        let local_idx = cursor.saturating_sub(para.byte_range.start);
        let pos = para.position_for_local_index(local_idx, layout.line_height);
        let target_x = self.preferred_x.unwrap_or(pos.x);
        self.preferred_x = Some(target_x);

        let cur_visual_row = (f32::from(pos.y) / f32::from(layout.line_height)).round() as isize;
        let para_rows = para.row_count() as isize;
        let next_row = cur_visual_row + delta_lines;

        if next_row >= 0 && next_row < para_rows {
            let py = layout.line_height * (next_row as f32 + 0.5);
            let idx =
                para.closest_local_index_for_position(point(target_x, py), layout.line_height);
            para.byte_range.start + idx.min(para.byte_range.len())
        } else if delta_lines < 0 {
            if para_idx == 0 {
                0
            } else {
                let prev = &layout.paragraphs[para_idx - 1];
                if prev.byte_range.is_empty() {
                    return prev.byte_range.start;
                }
                let last_row = prev.row_count().saturating_sub(1) as f32;
                let py = layout.line_height * (last_row + 0.5);
                let idx =
                    prev.closest_local_index_for_position(point(target_x, py), layout.line_height);
                prev.byte_range.start + idx.min(prev.byte_range.len())
            }
        } else if para_idx + 1 >= layout.paragraphs.len() {
            self.content.len()
        } else {
            let next = &layout.paragraphs[para_idx + 1];
            if next.byte_range.is_empty() {
                return next.byte_range.start;
            }
            let py = layout.line_height * 0.5;
            let idx =
                next.closest_local_index_for_position(point(target_x, py), layout.line_height);
            next.byte_range.start + idx.min(next.byte_range.len())
        }
    }

    fn visual_line_edge(&self, end: bool) -> usize {
        let Some(layout) = self.layout.as_ref() else {
            return if end { self.content.len() } else { 0 };
        };
        let cursor = self.cursor_offset();
        let (para, local_idx) = self.find_paragraph(layout, cursor);
        if para.byte_range.is_empty() || para.lines.is_empty() {
            return para.byte_range.start;
        }
        let pos = para.position_for_local_index(local_idx, layout.line_height);
        let row = (f32::from(pos.y) / f32::from(layout.line_height).max(1.0))
            .round()
            .clamp(0.0, (para.lines.len() - 1) as f32) as usize;
        let vl = &para.lines[row];
        let local = if end {
            vl.local_range.end
        } else {
            vl.local_range.start
        };
        para.byte_range.start + local
    }

    fn replace_range_internal(
        &mut self,
        range: Range<usize>,
        new_text: &str,
        record_history: bool,
        is_insert: bool,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if record_history {
            self.push_history(is_insert);
        }
        let start = range.start.min(self.content.len());
        let end = range.end.min(self.content.len()).max(start);
        self.content = format!(
            "{}{}{}",
            &self.content[..start],
            new_text,
            &self.content[end..]
        );
        let cursor = start + new_text.len();
        self.content_version = self.content_version.wrapping_add(1);
        self.selected_range = cursor..cursor;
        self.selection_reversed = false;
        self.marked_range = None;
        self.preferred_x = None;
        self.last_blink = Instant::now();
        cx.emit(PlainTextEditorEvent::Changed(self.content.clone()));
        self.pending_center = Some(true);
        cx.notify();
    }

    fn left(&mut self, _: &Left, _window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_grapheme(self.cursor_offset()), false, cx);
        } else {
            self.move_to(self.selected_range.start, false, cx);
        }
    }

    fn right(&mut self, _: &Right, _window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_grapheme(self.selected_range.end), false, cx);
        } else {
            self.move_to(self.selected_range.end, false, cx);
        }
    }

    fn up(&mut self, _: &Up, _window: &mut Window, cx: &mut Context<Self>) {
        let target = self.vertical_target(-1);
        self.move_to(target, true, cx);
    }

    fn down(&mut self, _: &Down, _window: &mut Window, cx: &mut Context<Self>) {
        let target = self.vertical_target(1);
        self.move_to(target, true, cx);
    }

    fn select_left(&mut self, _: &SelectLeft, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_grapheme(self.cursor_offset()), false, cx);
    }

    fn select_right(&mut self, _: &SelectRight, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_grapheme(self.cursor_offset()), false, cx);
    }

    fn select_up(&mut self, _: &SelectUp, _window: &mut Window, cx: &mut Context<Self>) {
        let target = self.vertical_target(-1);
        self.select_to(target, true, cx);
    }

    fn select_down(&mut self, _: &SelectDown, _window: &mut Window, cx: &mut Context<Self>) {
        let target = self.vertical_target(1);
        self.select_to(target, true, cx);
    }

    fn home(&mut self, _: &Home, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.visual_line_edge(false), false, cx);
    }

    fn end(&mut self, _: &End, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.visual_line_edge(true), false, cx);
    }

    fn select_home(&mut self, _: &SelectHome, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.visual_line_edge(false), false, cx);
    }

    fn select_end(&mut self, _: &SelectEnd, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.visual_line_edge(true), false, cx);
    }

    fn doc_start(&mut self, _: &DocStart, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, false, cx);
    }

    fn doc_end(&mut self, _: &DocEnd, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.content.len(), false, cx);
    }

    fn select_all(&mut self, _: &SelectAll, _window: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = 0..self.content.len();
        self.selection_reversed = false;
        cx.notify();
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        let range = if self.selected_range.is_empty() {
            let prev = self.previous_grapheme(self.cursor_offset());
            if prev == self.cursor_offset() {
                return;
            }
            prev..self.cursor_offset()
        } else {
            self.selected_range.clone()
        };
        self.replace_range_internal(range, "", true, false, window, cx);
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        let range = if self.selected_range.is_empty() {
            let next = self.next_grapheme(self.cursor_offset());
            if next == self.cursor_offset() {
                return;
            }
            self.cursor_offset()..next
        } else {
            self.selected_range.clone()
        };
        self.replace_range_internal(range, "", true, false, window, cx);
    }

    fn word_backspace(&mut self, _: &WordBackspace, window: &mut Window, cx: &mut Context<Self>) {
        let range = if self.selected_range.is_empty() {
            let prev = self.previous_word_boundary(self.cursor_offset());
            if prev == self.cursor_offset() {
                return;
            }
            prev..self.cursor_offset()
        } else {
            self.selected_range.clone()
        };
        self.replace_range_internal(range, "", true, false, window, cx);
    }

    fn word_delete(&mut self, _: &WordDelete, window: &mut Window, cx: &mut Context<Self>) {
        let range = if self.selected_range.is_empty() {
            let next = self.next_word_boundary(self.cursor_offset());
            if next == self.cursor_offset() {
                return;
            }
            self.cursor_offset()..next
        } else {
            self.selected_range.clone()
        };
        self.replace_range_internal(range, "", true, false, window, cx);
    }

    fn enter(&mut self, _: &Enter, window: &mut Window, cx: &mut Context<Self>) {
        let range = self
            .marked_range
            .clone()
            .unwrap_or_else(|| self.selected_range.clone());
        self.replace_range_internal(range, "\n", true, false, window, cx);
    }

    fn copy(&mut self, _: &Copy, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            let range = self.selected_range.clone();
            self.replace_range_internal(range, "", true, false, window, cx);
        }
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let mut normalized = text.replace("\r\n", "\n").replace('\r', "\n");
            // Match src/lib/editorText.ts splitPastedLines trailing blank newline stripping
            while normalized.ends_with("\n\n") {
                normalized.pop();
            }
            let range = self
                .marked_range
                .clone()
                .unwrap_or_else(|| self.selected_range.clone());
            self.replace_range_internal(range, &normalized, true, false, window, cx);
        }
    }

    fn undo(&mut self, _: &Undo, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(entry) = self.undo_stack.pop() else {
            return;
        };
        self.redo_stack.push(HistoryEntry {
            content: self.content.clone(),
            selection: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
        });
        self.content = entry.content;
        self.content_version = self.content_version.wrapping_add(1);
        self.selected_range = entry.selection;
        self.selection_reversed = entry.selection_reversed;
        self.marked_range = None;
        self.preferred_x = None;
        self.last_edit_time = None;
        self.last_edit_was_insert = false;
        self.last_blink = Instant::now();
        cx.emit(PlainTextEditorEvent::Changed(self.content.clone()));
        cx.notify();
    }

    fn redo(&mut self, _: &Redo, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(entry) = self.redo_stack.pop() else {
            return;
        };
        self.undo_stack.push(HistoryEntry {
            content: self.content.clone(),
            selection: self.selected_range.clone(),
            selection_reversed: self.selection_reversed,
        });
        self.content = entry.content;
        self.content_version = self.content_version.wrapping_add(1);
        self.selected_range = entry.selection;
        self.selection_reversed = entry.selection_reversed;
        self.marked_range = None;
        self.preferred_x = None;
        self.last_edit_time = None;
        self.last_edit_was_insert = false;
        self.last_blink = Instant::now();
        cx.emit(PlainTextEditorEvent::Changed(self.content.clone()));
        cx.notify();
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        self.is_selecting = true;
        let idx = self.index_for_mouse_position(event.position);
        if event.click_count >= 3 {
            self.selected_range = self.paragraph_range_at(idx);
            self.selection_reversed = false;
        } else if event.click_count == 2 {
            self.selected_range = self.word_range_at(idx);
            self.selection_reversed = false;
        } else if event.modifiers.shift {
            self.select_to(idx, false, cx);
        } else {
            self.move_to(idx, false, cx);
        }
        cx.notify();
    }

    fn on_mouse_up(&mut self, _: &MouseUpEvent, _window: &mut Window, _cx: &mut Context<Self>) {
        self.is_selecting = false;
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            let idx = self.index_for_mouse_position(event.position);
            self.select_to(idx, false, cx);
        }
    }
}

impl Focusable for PlainTextEditor {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for PlainTextEditor {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.selected_range),
            reversed: self.selection_reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.marked_range = None;
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());
        let normalized = new_text.replace("\r\n", "\n").replace('\r', "\n");
        self.replace_range_internal(range, &normalized, true, true, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let normalized = new_text.replace("\r\n", "\n").replace('\r', "\n");
        self.content = format!(
            "{}{}{}",
            &self.content[..range.start],
            normalized,
            &self.content[range.end..]
        );
        self.content_version = self.content_version.wrapping_add(1);
        if !normalized.is_empty() {
            self.marked_range = Some(range.start..range.start + normalized.len());
        } else {
            self.marked_range = None;
        }
        let insertion_start_utf16 = self.offset_to_utf16(range.start);
        let inserted_len_utf16 = normalized.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|sel| {
                self.range_from_utf16(
                    &(insertion_start_utf16 + sel.start.min(inserted_len_utf16)
                        ..insertion_start_utf16 + sel.end.min(inserted_len_utf16)),
                )
            })
            .unwrap_or_else(|| {
                let end = range.start + normalized.len();
                end..end
            });
        self.selection_reversed = false;
        self.last_blink = Instant::now();
        cx.emit(PlainTextEditorEvent::Changed(self.content.clone()));
        self.pending_center = Some(true);
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.layout.as_ref()?;
        let range = self.range_from_utf16(&range_utf16);
        let (para, local_start) = self.find_paragraph(layout, range.start);
        let pos = para.position_for_local_index(local_start, layout.line_height);
        Some(Bounds::new(
            point(bounds.left() + pos.x, bounds.top() + para.top_y + pos.y),
            size(px(2.0), layout.line_height),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let idx = self.index_for_mouse_position(point);
        Some(self.offset_to_utf16(idx))
    }
}

struct EditorCanvasElement {
    editor: Entity<PlainTextEditor>,
}

struct EditorPrepaint {
    selection_quads: Vec<PaintQuad>,
    cursor: Option<PaintQuad>,
    line_height: Pixels,
}

fn build_marked_runs(
    segment: &str,
    seg_start_in_para: usize,
    para_start: usize,
    marked_range: Option<&Range<usize>>,
    font: &gpui::Font,
    text_color: Hsla,
) -> Vec<TextRun> {
    let seg_end_in_para = seg_start_in_para + segment.len();
    let seg_abs_start = para_start + seg_start_in_para;
    let seg_abs_end = para_start + seg_end_in_para;

    if let Some(marked) = marked_range
        && marked.start < seg_abs_end
        && marked.end > seg_abs_start
    {
        let m_start = marked
            .start
            .saturating_sub(seg_abs_start)
            .min(segment.len());
        let m_end = marked.end.saturating_sub(seg_abs_start).min(segment.len());
        let mut r = Vec::new();
        if m_start > 0 {
            r.push(TextRun {
                len: m_start,
                font: font.clone(),
                color: text_color,
                background_color: None,
                underline: None,
                strikethrough: None,
            });
        }
        if m_end > m_start {
            r.push(TextRun {
                len: m_end - m_start,
                font: font.clone(),
                color: text_color,
                background_color: None,
                underline: Some(UnderlineStyle {
                    thickness: px(1.0),
                    color: Some(text_color),
                    wavy: false,
                }),
                strikethrough: None,
            });
        }
        if m_end < segment.len() {
            r.push(TextRun {
                len: segment.len() - m_end,
                font: font.clone(),
                color: text_color,
                background_color: None,
                underline: None,
                strikethrough: None,
            });
        }
        r
    } else {
        vec![TextRun {
            len: segment.len(),
            font: font.clone(),
            color: text_color,
            background_color: None,
            underline: None,
            strikethrough: None,
        }]
    }
}

fn shape_paragraphs(
    content: &str,
    marked_range: Option<&Range<usize>>,
    wrap_width: Pixels,
    font_family: SharedString,
    font_size: Pixels,
    line_height: Pixels,
    paragraph_spacing: Pixels,
    text_color: Hsla,
    window: &Window,
    mut prev_paragraphs: Option<Vec<ParagraphLayout>>,
) -> (Vec<ParagraphLayout>, Pixels) {
    use std::collections::HashMap;

    // Build lookup map of unchanged paragraphs (text + marked range) so typing inside
    // one paragraph only re-shapes that single paragraph (O(1) per keystroke).
    let mut reusable: HashMap<(String, Option<Range<usize>>), Vec<VisualLine>> = HashMap::new();
    if let Some(prev) = prev_paragraphs.take() {
        for p in prev {
            let key = (p.raw_text, p.marked_local);
            reusable.entry(key).or_insert(p.lines);
        }
    }

    let font = gpui::font(font_family);
    let max_w = f32::from(wrap_width.max(px(64.0)));
    let mut paragraphs = Vec::new();
    let mut y = px(0.0);
    let mut offset = 0usize;

    for raw_para in content.split('\n') {
        let p_start = offset;
        let p_end = offset + raw_para.len();
        offset = p_end + 1;

        let marked_local = marked_range.and_then(|m| {
            if m.start < p_end && m.end > p_start {
                let s = m.start.saturating_sub(p_start).min(raw_para.len());
                let e = m.end.saturating_sub(p_start).min(raw_para.len());
                (e > s).then_some(s..e)
            } else {
                None
            }
        });

        let cache_key = (raw_para.to_string(), marked_local.clone());
        let visual_lines = if let Some(cached_lines) = reusable.remove(&cache_key) {
            cached_lines
        } else if raw_para.is_empty() {
            let shaped = window.text_system().shape_line(
                SharedString::from(" "),
                font_size,
                &[TextRun {
                    len: 1,
                    font: font.clone(),
                    color: text_color.opacity(0.0),
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }],
                None,
            );
            vec![VisualLine {
                local_range: 0..0,
                content: VisualLineContent::Shaped(shaped),
            }]
        } else {
            let full_line = window.text_system().shape_line(
                SharedString::from(raw_para.to_string()),
                font_size,
                &[TextRun {
                    len: raw_para.len(),
                    font: font.clone(),
                    color: text_color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                }],
                None,
            );

            let (ranges, sliced_ok) = if f32::from(full_line.width) <= max_w + 0.01 {
                (vec![0..raw_para.len()], true)
            } else {
                // Single O(G) pass collecting (byte_index, x) so kinsoku lookup is O(G) instead of O(G^2).
                let mut glyph_xs: Vec<(usize, f32)> = Vec::new();
                let mut monotonic = true;
                let mut prev_idx = 0usize;
                for run in &full_line.runs {
                    for g in &run.glyphs {
                        if g.index < prev_idx {
                            monotonic = false;
                        }
                        prev_idx = g.index;
                        glyph_xs.push((g.index, f32::from(g.position.x)));
                    }
                }
                let full_w = f32::from(full_line.width);
                let mut cursor = 0usize;
                let wrapped = if monotonic {
                    wrap_paragraph_kinsoku(raw_para, max_w, |idx| {
                        while cursor < glyph_xs.len() && glyph_xs[cursor].0 < idx {
                            cursor += 1;
                        }
                        if cursor < glyph_xs.len() {
                            glyph_xs[cursor].1
                        } else {
                            full_w
                        }
                    })
                } else {
                    wrap_paragraph_kinsoku(raw_para, max_w, |idx| {
                        f32::from(full_line.x_for_index(idx))
                    })
                };
                (wrapped, monotonic)
            };

            let single_line_unmarked = ranges.len() == 1 && marked_local.is_none();

            if single_line_unmarked {
                vec![VisualLine {
                    local_range: 0..raw_para.len(),
                    content: VisualLineContent::Shaped(full_line),
                }]
            } else if marked_local.is_none() && sliced_ok {
                // Zero-reshape path: slice already-shaped glyphs directly per wrapped line.
                let full_w = f32::from(full_line.width);
                let full_len = full_line.len();
                let mut flat: Vec<(gpui::FontId, &ShapedGlyph)> = Vec::new();
                for run in &full_line.runs {
                    for g in &run.glyphs {
                        flat.push((run.font_id, g));
                    }
                }
                let mut cursor = 0usize;
                ranges
                    .into_iter()
                    .map(|r| {
                        while cursor < flat.len() && flat[cursor].1.index < r.start {
                            cursor += 1;
                        }
                        let start_x = if cursor < flat.len() {
                            f32::from(flat[cursor].1.position.x)
                        } else {
                            full_w
                        };
                        let mut end_cursor = cursor;
                        let mut runs: Vec<ShapedRun> = Vec::new();
                        while end_cursor < flat.len() && flat[end_cursor].1.index < r.end {
                            let (fid, g) = flat[end_cursor];
                            let sg = ShapedGlyph {
                                id: g.id,
                                position: point(
                                    px(f32::from(g.position.x) - start_x),
                                    g.position.y,
                                ),
                                index: g.index - r.start,
                                is_emoji: g.is_emoji,
                            };
                            if let Some(last) = runs.last_mut().filter(|lr| lr.font_id == fid) {
                                last.glyphs.push(sg);
                            } else {
                                runs.push(ShapedRun {
                                    font_id: fid,
                                    glyphs: ShapedGlyphs::from_vec(vec![sg]),
                                });
                            }
                            end_cursor += 1;
                        }
                        let end_x = if r.end >= full_len || end_cursor >= flat.len() {
                            full_w
                        } else {
                            f32::from(flat[end_cursor].1.position.x)
                        };
                        cursor = end_cursor;
                        VisualLine {
                            local_range: r.clone(),
                            content: VisualLineContent::Sliced {
                                layout: LineLayout {
                                    font_size: full_line.font_size,
                                    width: px((end_x - start_x).max(0.0)),
                                    ascent: full_line.ascent,
                                    descent: full_line.descent,
                                    runs,
                                    len: r.end - r.start,
                                },
                                color: text_color,
                            },
                        }
                    })
                    .collect()
            } else {
                ranges
                    .into_iter()
                    .map(|r| {
                        let seg = &raw_para[r.clone()];
                        let runs = build_marked_runs(
                            seg,
                            r.start,
                            p_start,
                            marked_range,
                            &font,
                            text_color,
                        );
                        let shaped = window.text_system().shape_line(
                            SharedString::from(seg.to_string()),
                            font_size,
                            &runs,
                            None,
                        );
                        VisualLine {
                            local_range: r,
                            content: VisualLineContent::Shaped(shaped),
                        }
                    })
                    .collect()
            }
        };

        let para_height = line_height * visual_lines.len() as f32;
        paragraphs.push(ParagraphLayout {
            raw_text: cache_key.0,
            marked_local,
            byte_range: p_start..p_end,
            top_y: y,
            height: para_height,
            lines: visual_lines,
        });
        y += para_height + paragraph_spacing;
    }

    if !paragraphs.is_empty() {
        y -= paragraph_spacing;
    }

    (paragraphs, y)
}

impl Element for EditorCanvasElement {
    type RequestLayoutState = ();
    type PrepaintState = EditorPrepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let wrap_w = (window.viewport_size().width.min(px(896.0)) - px(48.0)).max(px(200.0));
        let (total_text_h, bottom_padding) = self.editor.update(cx, |editor, _| {
            editor.ensure_layout(wrap_w, window);
            let h = editor
                .layout
                .as_ref()
                .map(|l| l.total_height)
                .unwrap_or(px(0.0));
            (h, editor.bottom_padding)
        });

        let mut style = Style::default();
        style.size.width = gpui::relative(1.0).into();
        style.size.height = (total_text_h + bottom_padding).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let (
            selected_range,
            cursor_offset,
            is_focused,
            last_blink,
            font_size,
            text_color,
            selection_bg,
            line_height,
        ) = self.editor.update(cx, |editor, _| {
            editor.ensure_layout(bounds.size.width, window);
            if let Some(layout) = editor.layout.as_mut() {
                layout.bounds = bounds;
            }
            (
                editor.selected_range.clone(),
                editor.cursor_offset(),
                editor.focus_handle.is_focused(window),
                editor.last_blink,
                editor.font_size,
                editor.text_color,
                editor.selection_bg,
                editor.line_height,
            )
        });

        let editor = self.editor.read(cx);
        let paragraphs = editor
            .layout
            .as_ref()
            .map(|l| l.paragraphs.as_slice())
            .unwrap_or(&[]);

        // Compute selection highlight quads across wrapped lines and paragraphs.
        let mut selection_quads = Vec::new();
        if !selected_range.is_empty() {
            for para in paragraphs {
                if selected_range.end <= para.byte_range.start
                    || selected_range.start > para.byte_range.end
                {
                    continue;
                }
                let local_start = selected_range
                    .start
                    .saturating_sub(para.byte_range.start)
                    .min(para.byte_range.len());
                let local_end = selected_range
                    .end
                    .saturating_sub(para.byte_range.start)
                    .min(para.byte_range.len());

                if para.byte_range.is_empty() {
                    selection_quads.push(fill(
                        Bounds::new(
                            point(bounds.left(), bounds.top() + para.top_y),
                            size(px(8.0), line_height),
                        ),
                        selection_bg,
                    ));
                    continue;
                }

                let start_pos = para.position_for_local_index(local_start, line_height);
                let end_pos = para.position_for_local_index(local_end, line_height);

                let start_row = (f32::from(start_pos.y) / f32::from(line_height)).round() as usize;
                let end_row = (f32::from(end_pos.y) / f32::from(line_height)).round() as usize;

                if start_row == end_row {
                    let x0 = bounds.left() + start_pos.x;
                    let x1 = bounds.left() + end_pos.x;
                    selection_quads.push(fill(
                        Bounds::from_corners(
                            point(x0, bounds.top() + para.top_y + start_pos.y),
                            point(
                                x1.max(x0 + px(4.0)),
                                bounds.top() + para.top_y + start_pos.y + line_height,
                            ),
                        ),
                        selection_bg,
                    ));
                } else {
                    for row in start_row..=end_row {
                        let row_y = bounds.top() + para.top_y + line_height * row as f32;
                        let x0 = if row == start_row {
                            bounds.left() + start_pos.x
                        } else {
                            bounds.left()
                        };
                        let x1 = if row == end_row {
                            bounds.left() + end_pos.x
                        } else {
                            bounds.right()
                        };
                        selection_quads.push(fill(
                            Bounds::from_corners(
                                point(x0, row_y),
                                point(x1.max(x0 + px(4.0)), row_y + line_height),
                            ),
                            selection_bg,
                        ));
                    }
                }
            }
        }

        let cursor_visible =
            is_focused && (last_blink.elapsed().as_millis() / 530).is_multiple_of(2);
        let cursor = if cursor_visible && selected_range.is_empty() {
            let mut found = None;
            for para in paragraphs {
                if cursor_offset <= para.byte_range.end {
                    let local_idx = cursor_offset
                        .saturating_sub(para.byte_range.start)
                        .min(para.byte_range.len());
                    let pos = if para.byte_range.is_empty() {
                        point(px(0.0), px(0.0))
                    } else {
                        para.position_for_local_index(local_idx, line_height)
                    };
                    let caret_h = (font_size * 1.2).min(line_height);
                    let caret_y_offset = (line_height - caret_h) / 2.0;
                    found = Some(fill(
                        Bounds::new(
                            point(
                                bounds.left() + pos.x,
                                bounds.top() + para.top_y + pos.y + caret_y_offset,
                            ),
                            size(px(1.5), caret_h),
                        ),
                        text_color,
                    ));
                    break;
                }
            }
            found
        } else {
            None
        };

        EditorPrepaint {
            selection_quads,
            cursor,
            line_height,
        }
    }

    fn paint(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focus_handle = self.editor.read(cx).focus_handle.clone();
        let is_focused = focus_handle.is_focused(window);
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.editor.clone()),
            cx,
        );

        for quad in prepaint.selection_quads.drain(..) {
            window.paint_quad(quad);
        }

        let line_height = prepaint.line_height;
        // Clone only the lightweight ShapedLine handles? No, just read directly while painting!
        // Because window.paint_quad / ShapedLine::paint needs &mut App, take paragraphs briefly
        // and restore them right after painting so the cache stays warm with ZERO cloning.
        let paragraphs = self.editor.update(cx, |editor, _| {
            editor
                .layout
                .as_mut()
                .map(|l| std::mem::take(&mut l.paragraphs))
                .unwrap_or_default()
        });

        for para in &paragraphs {
            // Skip paragraphs completely outside the viewport for faster painting of long chapters.
            let para_top = bounds.top() + para.top_y;
            let para_bottom = para_top + para.height;
            if para_bottom < px(-64.0) || para_top > window.viewport_size().height + px(64.0) {
                continue;
            }
            for (row, vl) in para.lines.iter().enumerate() {
                let origin = point(bounds.left(), para_top + line_height * row as f32);
                vl.content.paint(origin, line_height, window, cx);
            }
        }

        let pending_center = self.editor.update(cx, |editor, _| {
            if let Some(layout) = editor.layout.as_mut() {
                layout.paragraphs = paragraphs;
            }
            editor.pending_center.take()
        });

        if let Some(cursor) = prepaint.cursor.take() {
            window.paint_quad(cursor);
        }

        if let Some(smooth) = pending_center {
            let entity = self.editor.clone();
            if let Some((caret_y, lh)) = entity.read(cx).caret_y_in_editor() {
                window.defer(cx, move |_, cx| {
                    entity.update(cx, |_, cx| {
                        cx.emit(PlainTextEditorEvent::CenterCaret {
                            caret_y,
                            line_height: lh,
                            smooth,
                        });
                    });
                });
            }
        }

        // Single managed blink loop — never spawn detached timers inside paint()!
        self.editor.update(cx, |editor, cx| {
            editor.ensure_blink_timer(is_focused, cx);
        });
    }
}

impl Render for PlainTextEditor {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("wen-plain-text-editor")
            .key_context("WenEditor")
            .track_focus(&self.focus_handle)
            .cursor(CursorStyle::IBeam)
            .w_full()
            .flex_1()
            .min_h(px(240.0))
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::word_backspace))
            .on_action(cx.listener(Self::word_delete))
            .on_action(cx.listener(Self::enter))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::up))
            .on_action(cx.listener(Self::down))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_up))
            .on_action(cx.listener(Self::select_down))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::select_home))
            .on_action(cx.listener(Self::select_end))
            .on_action(cx.listener(Self::doc_start))
            .on_action(cx.listener(Self::doc_end))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::undo))
            .on_action(cx.listener(Self::redo))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .child(EditorCanvasElement {
                editor: cx.entity(),
            })
    }
}
