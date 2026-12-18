//! Hover-expand of the ref labels of one graph row (finding #68, ADR-067).
//!
//! A row with more than one label shows its first pill and "+N". Hovering
//! the cell opens an overlay with all labels as full pills; it stays open
//! while the pointer is over the cell or the overlay. A click on "+N" pins
//! it until a click elsewhere or Esc. The app also closes it when the graph
//! scrolls, another row is selected, a context menu opens or a drag starts.

/// The open overlay of the row of `commit`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefOverflow {
    pub commit: String,
    /// Opened by a click on "+N": hover no longer closes it.
    pub pinned: bool,
}

/// What the cell and its overlay report.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OverflowEvent {
    /// The pointer is over (`inside`) or left the cell and overlay of
    /// `commit`.
    Hover { commit: String, inside: bool },
    /// "+N" of `commit` was clicked.
    PinToggled(String),
    /// A mouse button was pressed outside the cell and the overlay.
    ClickedOutside,
}

/// State after `event`.
pub fn apply(state: Option<RefOverflow>, event: OverflowEvent) -> Option<RefOverflow> {
    match event {
        OverflowEvent::Hover {
            commit,
            inside: true,
        } => match state {
            // Hovering the open row keeps it as it is; a pinned overlay
            // stays until a click elsewhere or Esc.
            Some(open) if open.commit == commit || open.pinned => Some(open),
            // Another row: its overlay replaces the old one.
            _ => Some(RefOverflow {
                commit,
                pinned: false,
            }),
        },
        OverflowEvent::Hover {
            commit,
            inside: false,
        } => state.filter(|open| open.commit != commit || open.pinned),
        OverflowEvent::PinToggled(commit) => match state {
            Some(open) if open.commit == commit => Some(RefOverflow {
                commit,
                pinned: !open.pinned,
            }),
            _ => Some(RefOverflow {
                commit,
                pinned: true,
            }),
        },
        OverflowEvent::ClickedOutside => state.filter(|open| !open.pinned),
    }
}

/// State after another row was selected (`selected`, the selected commit
/// now): closed unless that is the open row.
pub fn after_selection(state: Option<RefOverflow>, selected: Option<&str>) -> Option<RefOverflow> {
    state.filter(|open| selected == Some(open.commit.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hover(commit: &str, inside: bool) -> OverflowEvent {
        OverflowEvent::Hover {
            commit: commit.into(),
            inside,
        }
    }

    fn open(commit: &str, pinned: bool) -> Option<RefOverflow> {
        Some(RefOverflow {
            commit: commit.into(),
            pinned,
        })
    }

    #[test]
    fn hover_opens_and_leaving_closes() {
        let state = apply(None, hover("a", true));
        assert_eq!(state, open("a", false));
        // Moving from the cell onto the overlay reports inside again.
        assert_eq!(apply(state.clone(), hover("a", true)), state);
        assert_eq!(apply(state, hover("a", false)), None);
        // Leaving a row that is not open changes nothing.
        assert_eq!(apply(open("a", false), hover("b", false)), open("a", false));
        // Hovering another row moves the overlay there.
        assert_eq!(apply(open("a", false), hover("b", true)), open("b", false));
        assert_eq!(apply(open("a", true), hover("b", true)), open("a", true));
    }

    #[test]
    fn click_on_more_pins_until_click_outside() {
        let pinned = apply(None, OverflowEvent::PinToggled("a".into()));
        assert_eq!(pinned, open("a", true));
        assert_eq!(
            apply(open("a", false), OverflowEvent::PinToggled("a".into())),
            pinned
        );
        // Hover does not close a pinned overlay.
        assert_eq!(apply(pinned.clone(), hover("a", false)), pinned);
        assert_eq!(apply(pinned.clone(), hover("a", true)), pinned);
        // A second click unpins; it stays open while hovered.
        assert_eq!(
            apply(pinned.clone(), OverflowEvent::PinToggled("a".into())),
            open("a", false)
        );
        assert_eq!(apply(pinned, OverflowEvent::ClickedOutside), None);
        // An unpinned overlay closes by hover, not by clicks.
        assert_eq!(
            apply(open("a", false), OverflowEvent::ClickedOutside),
            open("a", false)
        );
        assert_eq!(apply(None, OverflowEvent::ClickedOutside), None);
    }

    #[test]
    fn row_change_closes() {
        assert_eq!(after_selection(open("a", true), Some("b")), None);
        assert_eq!(after_selection(open("a", false), None), None);
        assert_eq!(after_selection(open("a", true), Some("a")), open("a", true));
        assert_eq!(after_selection(None, Some("a")), None);
    }
}
