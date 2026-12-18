use std::ops::Range;
use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, ClipboardItem, Context, CursorStyle, Element, ElementId, ElementInputHandler,
    Entity, EntityInputHandler, FocusHandle, Focusable, GlobalElementId, Hsla, InspectorElementId,
    LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, PaintQuad, Pixels, Point,
    ShapedLine, SharedString, Style, Task, TextAlign, TextRun, UTF16Selection, UnderlineStyle,
    Window, actions, div, fill, point, prelude::*, px, size,
};
use unicode_segmentation::UnicodeSegmentation;

actions!(
    wen_text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        SelectLeft,
        SelectRight,
        SelectAll,
        Home,
        End,
        Paste,
        Cut,
        Copy,
        Enter,
        Escape,
    ]
);

pub fn bind_text_input_keys(cx: &mut App) {
    cx.bind_keys([
        gpui::KeyBinding::new("backspace", Backspace, Some("WenTextInput")),
        gpui::KeyBinding::new("delete", Delete, Some("WenTextInput")),
        gpui::KeyBinding::new("left", Left, Some("WenTextInput")),
        gpui::KeyBinding::new("right", Right, Some("WenTextInput")),
        gpui::KeyBinding::new("shift-left", SelectLeft, Some("WenTextInput")),
        gpui::KeyBinding::new("shift-right", SelectRight, Some("WenTextInput")),
        gpui::KeyBinding::new("ctrl-a", SelectAll, Some("WenTextInput")),
        gpui::KeyBinding::new("cmd-a", SelectAll, Some("WenTextInput")),
        gpui::KeyBinding::new("ctrl-c", Copy, Some("WenTextInput")),
        gpui::KeyBinding::new("cmd-c", Copy, Some("WenTextInput")),
        gpui::KeyBinding::new("ctrl-x", Cut, Some("WenTextInput")),
        gpui::KeyBinding::new("cmd-x", Cut, Some("WenTextInput")),
        gpui::KeyBinding::new("ctrl-v", Paste, Some("WenTextInput")),
        gpui::KeyBinding::new("cmd-v", Paste, Some("WenTextInput")),
        gpui::KeyBinding::new("home", Home, Some("WenTextInput")),
        gpui::KeyBinding::new("end", End, Some("WenTextInput")),
        gpui::KeyBinding::new("enter", Enter, Some("WenTextInput")),
        gpui::KeyBinding::new("escape", Escape, Some("WenTextInput")),
    ]);
}

#[derive(Clone, Debug)]
pub enum TextInputEvent {
    Changed(String),
    Submit(String),
    Cancel,
    Focus,
    Blur,
}

pub struct TextInput {
    focus_handle: FocusHandle,
    content: String,
    placeholder: String,
    selected_range: Range<usize>,
    selection_reversed: bool,
    marked_range: Option<Range<usize>>,
    last_layout: Option<ShapedLine>,
    last_bounds: Option<Bounds<Pixels>>,
    is_selecting: bool,
    disabled: bool,
    text_align: TextAlign,
    font_family: SharedString,
    font_size: Pixels,
    line_height: Pixels,
    text_color: Hsla,
    placeholder_color: Hsla,
    selection_bg: Hsla,
    cursor_color: Hsla,
    last_blink: Instant,
    blink_task: Option<Task<()>>,
    was_focused: bool,
}

impl gpui::EventEmitter<TextInputEvent> for TextInput {}

impl TextInput {
    pub fn new(cx: &mut Context<Self>, placeholder: impl Into<String>) -> Self {
        Self {
            focus_handle: cx.focus_handle(),
            content: String::new(),
            placeholder: placeholder.into(),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            last_layout: None,
            last_bounds: None,
            is_selecting: false,
            disabled: false,
            text_align: TextAlign::Left,
            font_family: gpui::Font::from(gpui::font(".SystemUIFont")).family,
            font_size: px(16.0),
            line_height: px(24.0),
            text_color: gpui::black(),
            placeholder_color: gpui::black().opacity(0.45),
            selection_bg: gpui::black().opacity(0.2),
            cursor_color: gpui::black(),
            last_blink: Instant::now(),
            blink_task: None,
            was_focused: false,
        }
    }

    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        let next = value.into();
        if self.content == next {
            return;
        }
        self.content = next;
        let len = self.content.len();
        self.selected_range = len..len;
        self.selection_reversed = false;
        self.marked_range = None;
        cx.notify();
    }

    pub fn value(&self) -> &str {
        &self.content
    }

    pub fn set_placeholder(&mut self, placeholder: impl Into<String>, cx: &mut Context<Self>) {
        let next = placeholder.into();
        if self.placeholder != next {
            self.placeholder = next;
            cx.notify();
        }
    }

    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
    }

    pub fn set_text_align(&mut self, align: TextAlign) {
        self.text_align = align;
    }

    pub fn apply_style(
        &mut self,
        font_family: SharedString,
        font_size: Pixels,
        line_height: Pixels,
        text_color: Hsla,
        placeholder_color: Hsla,
        selection_bg: Hsla,
    ) {
        self.font_family = font_family;
        self.font_size = font_size;
        self.line_height = line_height;
        self.text_color = text_color;
        self.placeholder_color = placeholder_color;
        self.selection_bg = selection_bg;
        self.cursor_color = text_color;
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
                    .update(cx, |input, cx| {
                        if input.blink_task.is_none() {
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

    pub fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
    }

    fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn move_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        self.last_blink = Instant::now();
        cx.notify();
    }

    fn select_to(&mut self, offset: usize, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset;
        } else {
            self.selected_range.end = offset;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        self.last_blink = Instant::now();
        cx.notify();
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(idx, _)| (idx < offset).then_some(idx))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(idx, _)| (idx > offset).then_some(idx))
            .unwrap_or(self.content.len())
    }

    fn offset_from_utf16(&self, offset: usize) -> usize {
        let mut utf8_offset = 0;
        let mut utf16_count = 0;
        for ch in self.content.chars() {
            if utf16_count >= offset {
                break;
            }
            utf16_count += ch.len_utf16();
            utf8_offset += ch.len_utf8();
        }
        utf8_offset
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

    fn index_for_mouse_position(&self, position: Point<Pixels>) -> usize {
        if self.content.is_empty() {
            return 0;
        }
        let (Some(bounds), Some(line)) = (self.last_bounds.as_ref(), self.last_layout.as_ref())
        else {
            return self.content.len();
        };
        let text_left = match self.text_align {
            TextAlign::Right => bounds.right() - line.width,
            TextAlign::Center => bounds.left() + (bounds.size.width - line.width) / 2.0,
            TextAlign::Left => bounds.left(),
        };
        line.closest_index_for_x(position.x - text_left)
    }

    fn left(&mut self, _: &Left, _window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), cx);
        } else {
            self.move_to(self.selected_range.start, cx);
        }
    }

    fn right(&mut self, _: &Right, _window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.selected_range.end), cx);
        } else {
            self.move_to(self.selected_range.end, cx);
        }
    }

    fn select_left(&mut self, _: &SelectLeft, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.previous_boundary(self.cursor_offset()), cx);
    }

    fn select_right(&mut self, _: &SelectRight, _window: &mut Window, cx: &mut Context<Self>) {
        self.select_to(self.next_boundary(self.cursor_offset()), cx);
    }

    fn select_all(&mut self, _: &SelectAll, _window: &mut Window, cx: &mut Context<Self>) {
        self.selected_range = 0..self.content.len();
        self.selection_reversed = false;
        cx.notify();
    }

    fn home(&mut self, _: &Home, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(0, cx);
    }

    fn end(&mut self, _: &End, _window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.content.len(), cx);
    }

    fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if self.selected_range.is_empty() {
            let prev = self.previous_boundary(self.cursor_offset());
            if prev == self.cursor_offset() {
                return;
            }
            self.select_to(prev, cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if self.selected_range.is_empty() {
            let next = self.next_boundary(self.cursor_offset());
            if next == self.cursor_offset() {
                return;
            }
            self.select_to(next, cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    fn copy(&mut self, _: &Copy, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if !self.selected_range.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx);
        }
    }

    fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled {
            return;
        }
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let single_line = text.replace(['\r', '\n'], " ");
            self.replace_text_in_range(None, &single_line, window, cx);
        }
    }

    fn enter(&mut self, _: &Enter, _window: &mut Window, cx: &mut Context<Self>) {
        if !self.disabled {
            cx.emit(TextInputEvent::Submit(self.content.clone()));
        }
    }

    fn escape(&mut self, _: &Escape, _window: &mut Window, cx: &mut Context<Self>) {
        cx.emit(TextInputEvent::Cancel);
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        window.focus(&self.focus_handle, cx);
        self.is_selecting = true;
        let idx = self.index_for_mouse_position(event.position);
        if event.click_count >= 2 {
            self.selected_range = 0..self.content.len();
            self.selection_reversed = false;
        } else if event.modifiers.shift {
            self.select_to(idx, cx);
        } else {
            self.move_to(idx, cx);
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
            self.select_to(idx, cx);
        }
    }
}

impl Focusable for TextInput {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for TextInput {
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
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let sanitized = new_text.replace(['\r', '\n'], "");
        self.content = format!(
            "{}{}{}",
            &self.content[..range.start],
            sanitized,
            &self.content[range.end..]
        );
        let cursor = range.start + sanitized.len();
        self.selected_range = cursor..cursor;
        self.selection_reversed = false;
        self.marked_range = None;
        self.last_blink = Instant::now();
        cx.emit(TextInputEvent::Changed(self.content.clone()));
        cx.notify();
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled {
            return;
        }
        let range = range_utf16
            .as_ref()
            .map(|r| self.range_from_utf16(r))
            .or(self.marked_range.clone())
            .unwrap_or_else(|| self.selected_range.clone());

        let sanitized = new_text.replace(['\r', '\n'], "");
        self.content = format!(
            "{}{}{}",
            &self.content[..range.start],
            sanitized,
            &self.content[range.end..]
        );
        if !sanitized.is_empty() {
            self.marked_range = Some(range.start..range.start + sanitized.len());
        } else {
            self.marked_range = None;
        }

        let insertion_start_utf16 = self.offset_to_utf16(range.start);
        let inserted_len_utf16 = sanitized.encode_utf16().count();
        self.selected_range = new_selected_range_utf16
            .map(|sel| {
                self.range_from_utf16(
                    &(insertion_start_utf16 + sel.start.min(inserted_len_utf16)
                        ..insertion_start_utf16 + sel.end.min(inserted_len_utf16)),
                )
            })
            .unwrap_or_else(|| {
                let end = range.start + sanitized.len();
                end..end
            });
        self.selection_reversed = false;
        self.last_blink = Instant::now();
        cx.emit(TextInputEvent::Changed(self.content.clone()));
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let line = self.last_layout.as_ref()?;
        let range = self.range_from_utf16(&range_utf16);
        let text_left = match self.text_align {
            TextAlign::Right => bounds.right() - line.width,
            TextAlign::Center => bounds.left() + (bounds.size.width - line.width) / 2.0,
            TextAlign::Left => bounds.left(),
        };
        Some(Bounds::from_corners(
            point(text_left + line.x_for_index(range.start), bounds.top()),
            point(text_left + line.x_for_index(range.end), bounds.bottom()),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let line = self.last_layout.as_ref()?;
        let bounds = self.last_bounds.as_ref()?;
        let text_left = match self.text_align {
            TextAlign::Right => bounds.right() - line.width,
            TextAlign::Center => bounds.left() + (bounds.size.width - line.width) / 2.0,
            TextAlign::Left => bounds.left(),
        };
        let idx = line.closest_index_for_x(point.x - text_left);
        Some(self.offset_to_utf16(idx))
    }
}

struct TextInputElement {
    input: Entity<TextInput>,
}

struct TextInputPrepaint {
    line: Option<ShapedLine>,
    cursor: Option<PaintQuad>,
    selection: Option<PaintQuad>,
    text_origin: Point<Pixels>,
}

impl Element for TextInputElement {
    type RequestLayoutState = ();
    type PrepaintState = TextInputPrepaint;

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
        let line_height = self.input.read(cx).line_height;
        let mut style = Style::default();
        style.size.width = gpui::relative(1.0).into();
        style.size.height = line_height.into();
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
        let input = self.input.read(cx);
        let content = &input.content;
        let selected_range = input.selected_range.clone();
        let cursor_idx = input.cursor_offset();
        let is_focused = input.focus_handle.is_focused(window);
        let font = gpui::font(input.font_family.clone());
        let font_size = input.font_size;
        let line_height = input.line_height;

        let (display_text, color) = if content.is_empty() {
            (
                SharedString::from(input.placeholder.clone()),
                input.placeholder_color,
            )
        } else {
            (SharedString::from(content.clone()), input.text_color)
        };

        let runs = if let Some(marked) = &input.marked_range
            && !content.is_empty()
        {
            let mut r = Vec::new();
            if marked.start > 0 {
                r.push(TextRun {
                    len: marked.start,
                    font: font.clone(),
                    color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                });
            }
            if marked.end > marked.start {
                r.push(TextRun {
                    len: marked.end - marked.start,
                    font: font.clone(),
                    color,
                    background_color: None,
                    underline: Some(UnderlineStyle {
                        thickness: px(1.0),
                        color: Some(color),
                        wavy: false,
                    }),
                    strikethrough: None,
                });
            }
            if marked.end < content.len() {
                r.push(TextRun {
                    len: content.len() - marked.end,
                    font,
                    color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                });
            }
            r
        } else {
            vec![TextRun {
                len: display_text.len(),
                font,
                color,
                background_color: None,
                underline: None,
                strikethrough: None,
            }]
        };

        let line = window
            .text_system()
            .shape_line(display_text, font_size, &runs, None);

        let text_left = match input.text_align {
            TextAlign::Right => (bounds.right() - line.width).max(bounds.left()),
            TextAlign::Center => bounds.left() + (bounds.size.width - line.width) / 2.0,
            TextAlign::Left => bounds.left(),
        };
        let text_origin = point(text_left, bounds.top());

        let selection = if !selected_range.is_empty() && !content.is_empty() {
            let start_x = line.x_for_index(selected_range.start);
            let end_x = line.x_for_index(selected_range.end);
            Some(fill(
                Bounds::from_corners(
                    point(text_left + start_x, bounds.top()),
                    point(text_left + end_x, bounds.top() + line_height),
                ),
                input.selection_bg,
            ))
        } else {
            None
        };

        let cursor_visible = if is_focused {
            let elapsed = input.last_blink.elapsed().as_millis();
            (elapsed / 530).is_multiple_of(2)
        } else {
            false
        };

        let cursor = if cursor_visible && selected_range.is_empty() {
            let x = if content.is_empty() {
                match input.text_align {
                    TextAlign::Right => bounds.right() - px(1.5),
                    TextAlign::Center => bounds.center().x,
                    TextAlign::Left => bounds.left(),
                }
            } else {
                text_left + line.x_for_index(cursor_idx)
            };
            Some(fill(
                Bounds::new(
                    point(x, bounds.top() + px(1.0)),
                    size(px(1.5), (line_height - px(2.0)).max(px(12.0))),
                ),
                input.cursor_color,
            ))
        } else {
            None
        };

        TextInputPrepaint {
            line: Some(line),
            cursor,
            selection,
            text_origin,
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
        let focus_handle = self.input.read(cx).focus_handle.clone();
        let is_focused = focus_handle.is_focused(window);
        window.handle_input(
            &focus_handle,
            ElementInputHandler::new(bounds, self.input.clone()),
            cx,
        );

        if let Some(sel) = prepaint.selection.take() {
            window.paint_quad(sel);
        }

        let line_height = self.input.read(cx).line_height;
        if let Some(line) = prepaint.line.take() {
            let _ = line.paint(
                prepaint.text_origin,
                line_height,
                TextAlign::Left,
                None,
                window,
                cx,
            );
            self.input.update(cx, |input, _| {
                input.last_layout = Some(line);
                input.last_bounds = Some(bounds);
            });
        }

        if let Some(cursor) = prepaint.cursor.take() {
            window.paint_quad(cursor);
        }

        // Single managed blink loop — never spawn detached timers inside paint()!
        self.input.update(cx, |input, cx| {
            input.ensure_blink_timer(is_focused, cx);
        });
    }
}

impl Render for TextInput {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_focused = self.focus_handle.is_focused(window);
        if is_focused && !self.was_focused {
            self.was_focused = true;
            self.last_blink = Instant::now();
            cx.emit(TextInputEvent::Focus);
        } else if !is_focused && self.was_focused {
            self.was_focused = false;
            cx.emit(TextInputEvent::Blur);
        }

        div()
            .id("wen-text-input")
            .key_context("WenTextInput")
            .track_focus(&self.focus_handle)
            .cursor(if self.disabled {
                CursorStyle::Arrow
            } else {
                CursorStyle::IBeam
            })
            .w_full()
            .min_w_0()
            .overflow_hidden()
            .on_action(cx.listener(Self::backspace))
            .on_action(cx.listener(Self::delete))
            .on_action(cx.listener(Self::left))
            .on_action(cx.listener(Self::right))
            .on_action(cx.listener(Self::select_left))
            .on_action(cx.listener(Self::select_right))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::home))
            .on_action(cx.listener(Self::end))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::enter))
            .on_action(cx.listener(Self::escape))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .child(TextInputElement { input: cx.entity() })
    }
}
