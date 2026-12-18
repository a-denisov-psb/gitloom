//! The Branch/Tag cell of a graph row with several labels and its
//! hover-expand overlay (finding #68, ADR-067).
//!
//! The cell reports when the pointer enters it; the app then passes the
//! overlay, which lies directly below the cell (above it when there is
//! more room there), over the rows below, and may be wider than the
//! column (kept inside the window). The overlay reports when the pointer
//! has left both the cell and the overlay, and clicks outside of both.
//! State and rules: [`crate::ref_overflow`].

use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{layout, mouse, overlay, renderer, Clipboard, Layout, Shell, Widget};
use iced::{Element, Event, Length, Point, Rectangle, Renderer, Size, Theme, Vector};

use crate::app::Message;
use crate::ref_overflow::OverflowEvent;

/// Highest overlay; more labels scroll.
pub const MAX_HEIGHT: f32 = 320.0;

/// Wraps the Branch/Tag `cell` of the row of `commit`; `overlay` is the
/// open overlay's content (all labels as pills), `None` while closed.
pub fn ref_overflow<'a>(
    cell: Element<'a, Message>,
    overlay: Option<Element<'a, Message>>,
    commit: &str,
    pinned: bool,
) -> Element<'a, Message> {
    Element::new(RefOverflowCell {
        cell,
        overlay,
        commit: commit.to_owned(),
        pinned,
    })
}

struct RefOverflowCell<'a> {
    cell: Element<'a, Message>,
    overlay: Option<Element<'a, Message>>,
    commit: String,
    pinned: bool,
}

impl RefOverflowCell<'_> {
    fn hover(&self, inside: bool) -> Message {
        Message::RefOverflow(OverflowEvent::Hover {
            commit: self.commit.clone(),
            inside,
        })
    }
}

impl Widget<Message, Theme, Renderer> for RefOverflowCell<'_> {
    fn children(&self) -> Vec<Tree> {
        std::iter::once(&self.cell)
            .chain(&self.overlay)
            .map(Tree::new)
            .collect()
    }

    fn diff(&self, tree: &mut Tree) {
        let children: Vec<&dyn Widget<Message, Theme, Renderer>> = std::iter::once(&self.cell)
            .chain(&self.overlay)
            .map(Element::as_widget)
            .collect();
        tree.diff_children(&children);
    }

    fn size(&self) -> Size<Length> {
        self.cell.as_widget().size()
    }

    fn layout(
        &mut self,
        tree: &mut Tree,
        renderer: &Renderer,
        limits: &layout::Limits,
    ) -> layout::Node {
        self.cell
            .as_widget_mut()
            .layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &Renderer,
        operation: &mut dyn Operation,
    ) {
        self.cell
            .as_widget_mut()
            .operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        // Opening only: once open, the overlay decides about closing (it
        // knows both bounds, and the cell does not see the pointer while
        // it is over the overlay).
        if self.overlay.is_none()
            && matches!(event, Event::Mouse(mouse::Event::CursorMoved { .. }))
            && cursor.is_over(layout.bounds())
        {
            shell.publish(self.hover(true));
        }
        self.cell.as_widget_mut().update(
            &mut tree.children[0],
            event,
            layout,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.cell.as_widget().mouse_interaction(
            &tree.children[0],
            layout,
            cursor,
            viewport,
            renderer,
        )
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.cell.as_widget().draw(
            &tree.children[0],
            renderer,
            theme,
            style,
            layout,
            cursor,
            viewport,
        );
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, Theme, Renderer>> {
        let hover_out = self.hover(false);
        let (cell_tree, rest) = tree.children.split_first_mut()?;
        let nested =
            self.cell
                .as_widget_mut()
                .overlay(cell_tree, layout, renderer, viewport, translation);
        let expanded = match (&mut self.overlay, rest.first_mut()) {
            (Some(content), Some(tree)) => {
                Some(overlay::Element::new(Box::new(Expanded {
                    content,
                    tree,
                    // Window coordinates, also inside the scrolled graph.
                    cell: layout.bounds() + translation,
                    pinned: self.pinned,
                    hover_out,
                })))
            }
            _ => None,
        };
        let children: Vec<_> = nested.into_iter().chain(expanded).collect();
        (!children.is_empty()).then(|| overlay::Group::with_children(children).overlay())
    }
}

/// The open overlay.
struct Expanded<'a, 'b> {
    content: &'b mut Element<'a, Message>,
    tree: &'b mut Tree,
    cell: Rectangle,
    pinned: bool,
    hover_out: Message,
}

/// Where the overlay of `size` goes in a window of `window` for `cell`:
/// below the cell, or above it when it does not fit below and there is
/// more room above; never past the right or left window edge.
pub fn place(cell: Rectangle, size: Size, window: Size) -> Point {
    let below = window.height - (cell.y + cell.height);
    let y = if size.height <= below || below >= cell.y {
        cell.y + cell.height
    } else {
        cell.y - size.height
    };
    let x = cell.x.min(window.width - size.width).max(0.0);
    Point::new(x, y)
}

impl overlay::Overlay<Message, Theme, Renderer> for Expanded<'_, '_> {
    fn layout(&mut self, renderer: &Renderer, bounds: Size) -> layout::Node {
        let below = bounds.height - (self.cell.y + self.cell.height);
        let room = below.max(self.cell.y).clamp(0.0, MAX_HEIGHT);
        let limits = layout::Limits::new(Size::ZERO, Size::new(bounds.width, room));
        let node = self
            .content
            .as_widget_mut()
            .layout(self.tree, renderer, &limits);
        let at = place(self.cell, node.size(), bounds);
        node.move_to(at)
    }

    fn draw(
        &self,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
    ) {
        self.content.as_widget().draw(
            self.tree,
            renderer,
            theme,
            style,
            layout,
            cursor,
            &layout.bounds(),
        );
    }

    fn operate(&mut self, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        self.content
            .as_widget_mut()
            .operate(self.tree, layout, renderer, operation);
    }

    fn update(
        &mut self,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
    ) {
        let bounds = layout.bounds();
        let inside = cursor.is_over(bounds) || cursor.is_over(self.cell);
        match event {
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft)
                if !inside && !self.pinned =>
            {
                shell.publish(self.hover_out.clone());
            }
            // Never captured: the click still reaches what is below.
            Event::Mouse(mouse::Event::ButtonPressed(_)) if !inside && self.pinned => {
                shell.publish(Message::RefOverflow(OverflowEvent::ClickedOutside));
            }
            _ => {}
        }
        self.content.as_widget_mut().update(
            self.tree, event, layout, cursor, renderer, clipboard, shell, &bounds,
        );
    }

    fn mouse_interaction(
        &self,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        let bounds = layout.bounds();
        if !cursor.is_over(bounds) {
            return mouse::Interaction::None;
        }
        // Anything but `None` hides the pointer from the rows below, so
        // they do not show a hover under the overlay.
        match self
            .content
            .as_widget()
            .mouse_interaction(self.tree, layout, cursor, &bounds, renderer)
        {
            mouse::Interaction::None => mouse::Interaction::Idle,
            interaction => interaction,
        }
    }

    fn overlay<'c>(
        &'c mut self,
        layout: Layout<'c>,
        renderer: &Renderer,
    ) -> Option<overlay::Element<'c, Message, Theme, Renderer>> {
        // Tooltips of the pills (remotes of a combined pill); context
        // areas learn their (zero) translation here.
        let bounds = layout.bounds();
        self.content
            .as_widget_mut()
            .overlay(self.tree, layout, renderer, &bounds, Vector::ZERO)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlay_goes_below_and_stays_in_the_window() {
        let window = Size::new(800.0, 600.0);
        let cell = Rectangle::new(Point::new(10.0, 100.0), Size::new(120.0, 30.0));
        assert_eq!(
            place(cell, Size::new(200.0, 90.0), window),
            Point::new(10.0, 130.0)
        );
        // Wider than the rest of the window: moved left to its edge.
        let right = Rectangle::new(Point::new(700.0, 100.0), Size::new(120.0, 30.0));
        assert_eq!(
            place(right, Size::new(200.0, 90.0), window),
            Point::new(600.0, 130.0)
        );
        // No room below but above: above the cell, touching it.
        let low = Rectangle::new(Point::new(10.0, 520.0), Size::new(120.0, 30.0));
        assert_eq!(
            place(low, Size::new(200.0, 90.0), window),
            Point::new(10.0, 430.0)
        );
        // Wider than the window: starts at its left edge.
        assert_eq!(place(cell, Size::new(900.0, 90.0), window).x, 0.0);
    }
}
