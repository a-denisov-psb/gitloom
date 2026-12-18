//! State of the window-wide overlays: modal dialog and context menu.

use iced::{Point, Size};

use crate::app::Message;
use crate::settings::MenuRefStyle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    /// Destructive action, shown in the danger style.
    Danger,
}

#[derive(Debug, Clone)]
pub struct DialogButton {
    pub label: String,
    pub kind: ButtonKind,
    /// Sent after the dialog closed; `None` only closes it.
    pub message: Option<Message>,
    /// Shown disabled with this reason as tooltip (M9-04).
    pub disabled: Option<String>,
}

/// Text of the lock dialog ([`Modal::locked`]).
pub const LOCKED_TEXT: &str = "Another Git process seems to be running in this repository. \
    Wait until it has finished, then retry. If no Git process is running, a crashed process \
    left the lock file behind: delete it here.";
/// Label of the lock dialog's delete button.
pub const DELETE_LOCK: &str = "Delete lock & retry";
/// Reason of the disabled delete button while the background check runs.
pub const LOCK_CHECKING: &str = "Checking for running Git processes…";

/// Modal dialog over the whole window.
#[derive(Debug, Clone)]
pub struct Modal {
    pub title: String,
    pub text: String,
    /// Monospace, scrollable details (e.g. Git output).
    pub details: Option<String>,
    /// Small line below the details (e.g. the age of a lock file).
    pub note: Option<String>,
    pub buttons: Vec<DialogButton>,
    /// Button triggered by Enter.
    pub default: Option<usize>,
}

impl Modal {
    /// Plain message with a Close button.
    pub fn info(title: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            details: None,
            note: None,
            buttons: vec![DialogButton {
                label: "Close".into(),
                kind: ButtonKind::Primary,
                message: None,
                disabled: None,
            }],
            default: Some(0),
        }
    }

    /// Operation failed because another process holds the Git lock file
    /// `lock`. The lock is never removed automatically: the user retries or
    /// deletes it with `remove` (finding #61), which stays disabled until
    /// the background check ([`LOCK_CHECKING`]) allows it.
    pub fn locked(label: &str, lock: &str, retry: Message, remove: Message) -> Self {
        Self {
            title: format!("{label} failed"),
            text: LOCKED_TEXT.into(),
            details: Some(lock.to_owned()),
            note: None,
            buttons: vec![
                DialogButton {
                    label: "Close".into(),
                    kind: ButtonKind::Secondary,
                    message: None,
                    disabled: None,
                },
                DialogButton {
                    label: DELETE_LOCK.into(),
                    kind: ButtonKind::Danger,
                    message: Some(remove),
                    disabled: Some(LOCK_CHECKING.into()),
                },
                DialogButton {
                    label: "Retry".into(),
                    kind: ButtonKind::Primary,
                    message: Some(retry),
                    disabled: None,
                },
            ],
            default: Some(2),
        }
    }

    /// Tab and lock path of a lock dialog ([`Modal::locked`]).
    pub fn lock_target(&self) -> Option<(crate::app::TabId, &str)> {
        self.buttons.iter().find_map(|b| match &b.message {
            Some(Message::RemoveLockAndRetry { tab, lock }) => Some((*tab, lock.as_str())),
            _ => None,
        })
    }

    /// The "Delete lock & retry" button of a lock dialog for `tab` and `lock`.
    pub fn lock_button_mut(
        &mut self,
        tab: crate::app::TabId,
        lock: &str,
    ) -> Option<&mut DialogButton> {
        self.buttons.iter_mut().find(|b| {
            matches!(&b.message, Some(Message::RemoveLockAndRetry { tab: t, lock: l })
                if *t == tab && l == lock)
        })
    }

    /// "Discard all" while changes are staged: keep them (default) or
    /// discard them as well.
    pub fn discard_all_with_staged(keep_staged: Message, everything: Message) -> Self {
        Self {
            title: "Discard all changes".into(),
            text: "Some changes are staged. Discard the staged changes as well? Unstaged \
                   changes are discarded and untracked files are deleted in both cases."
                .into(),
            details: None,
            note: None,
            buttons: vec![
                DialogButton {
                    label: "Cancel".into(),
                    kind: ButtonKind::Secondary,
                    message: None,
                    disabled: None,
                },
                DialogButton {
                    label: "Keep staged".into(),
                    kind: ButtonKind::Secondary,
                    message: Some(keep_staged),
                    disabled: None,
                },
                DialogButton {
                    label: "Discard staged too".into(),
                    kind: ButtonKind::Danger,
                    message: Some(everything),
                    disabled: None,
                },
            ],
            default: Some(1),
        }
    }

    /// Asks before an action; destructive actions get the danger style.
    pub fn confirm(
        title: impl Into<String>,
        text: impl Into<String>,
        confirm_label: impl Into<String>,
        destructive: bool,
        on_confirm: Message,
    ) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            details: None,
            note: None,
            buttons: vec![
                DialogButton {
                    label: "Cancel".into(),
                    kind: ButtonKind::Secondary,
                    message: None,
                    disabled: None,
                },
                DialogButton {
                    label: confirm_label.into(),
                    kind: if destructive {
                        ButtonKind::Danger
                    } else {
                        ButtonKind::Primary
                    },
                    message: Some(on_confirm),
                    disabled: None,
                },
            ],
            default: Some(1),
        }
    }

    /// Message of button `index`, if it has one (closing happens in any case).
    pub fn action(&self, index: usize) -> Option<Message> {
        self.buttons
            .get(index)
            .filter(|b| b.disabled.is_none())
            .and_then(|b| b.message.clone())
    }

    /// Message of the default button (Enter).
    pub fn default_action(&self) -> Option<Message> {
        self.default.and_then(|i| self.action(i))
    }
}

/// Input of a [`Form`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FieldKind {
    Text,
    /// One of the given values (pick list).
    Choice(Vec<String>),
    /// Checkbox; the value is "true" or "false" (M7-10).
    Check,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormField {
    pub label: String,
    pub value: String,
    pub kind: FieldKind,
}

impl FormField {
    pub fn text(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            kind: FieldKind::Text,
        }
    }

    pub fn choice(
        label: impl Into<String>,
        value: impl Into<String>,
        options: Vec<String>,
    ) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            kind: FieldKind::Choice(options),
        }
    }

    /// Checkbox field, checked if `checked`.
    pub fn check(label: impl Into<String>, checked: bool) -> Self {
        Self {
            label: label.into(),
            value: checked.to_string(),
            kind: FieldKind::Check,
        }
    }
}

/// What submitting a [`Form`] does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormAction {
    /// Push local branch `local` of tab `tab` and make the target its upstream.
    PushSetUpstream {
        tab: crate::app::TabId,
        local: String,
    },
    /// Make the chosen remote branch the upstream of `local`.
    SetUpstream {
        tab: crate::app::TabId,
        local: String,
    },
    /// Add a remote (name, URL).
    AddRemote { tab: crate::app::TabId },
    /// Add (`None`) or edit a saved identity (name, email; M8-03).
    Identity {
        index: Option<usize>,
        /// Use the new identity in this tab's repository afterwards.
        apply: Option<crate::app::TabId>,
    },
    /// Change the author of commits `ids` (M15-11): author choice, name,
    /// e-mail.
    ChangeAuthor {
        tab: crate::app::TabId,
        ids: Vec<String>,
    },
    /// "Other…" author of the message editor (M15-11): name, e-mail.
    EditorAuthor { tab: crate::app::TabId },
    /// Finish Git flow branch `branch` (options; M7-10).
    FinishFlow {
        tab: crate::app::TabId,
        branch: String,
    },
    /// Start a Git flow branch of `kind` (name field; M7-08).
    StartFlow {
        tab: crate::app::TabId,
        kind: git_core::FlowKind,
    },
    /// Change the URL of remote `name`.
    SetRemoteUrl {
        tab: crate::app::TabId,
        name: String,
    },
    /// Rename remote `old`.
    RenameRemote { tab: crate::app::TabId, old: String },
    /// Rename the stash with commit `id` (M12-10).
    RenameStash { tab: crate::app::TabId, id: String },
    /// Create a tag (name, optional message) at commit `target`.
    CreateTag {
        tab: crate::app::TabId,
        target: String,
    },
    /// Create a branch at commit `target` whose row is not in the graph
    /// (M13-06 "Create branch here" fallback).
    CreateBranch {
        tab: crate::app::TabId,
        target: String,
    },
    /// Push tag `tag` to the chosen remote.
    PushTag { tab: crate::app::TabId, tag: String },
    /// Delete tag `tag` on the chosen remote.
    DeleteRemoteTag { tab: crate::app::TabId, tag: String },
    /// Rename the user theme `id` (M17-02; name field).
    RenameTheme { id: String },
    /// Revert merge commit `id` against the chosen parent ("1: …").
    RevertMerge { tab: crate::app::TabId, id: String },
}

/// Modal dialog with inputs (e.g. remote and branch name for a first push).
#[derive(Debug, Clone)]
pub struct Form {
    pub title: String,
    pub text: String,
    pub fields: Vec<FormField>,
    pub submit: String,
    pub action: FormAction,
    /// Validation message shown above the buttons.
    pub error: Option<String>,
}

impl Form {
    /// Trimmed value of field `index` (empty if out of range).
    pub fn value(&self, index: usize) -> &str {
        self.fields.get(index).map_or("", |f| f.value.trim())
    }

    /// Checkbox field `index` is checked.
    pub fn checked(&self, index: usize) -> bool {
        self.value(index) == "true"
    }
}

/// What the commit message dialog does on submit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageAction {
    Reword { id: String },
    Squash { ids: Vec<String> },
}

/// Dialog with a multi-line commit message (reword, squash; M4-08).
#[derive(Debug)]
pub struct MessageDialog {
    pub title: String,
    pub submit: String,
    pub editor: iced::widget::text_editor::Content,
    pub action: MessageAction,
    pub error: Option<String>,
}

impl MessageDialog {
    pub fn new(
        title: impl Into<String>,
        submit: impl Into<String>,
        message: &str,
        action: MessageAction,
    ) -> Self {
        Self {
            title: title.into(),
            submit: submit.into(),
            editor: iced::widget::text_editor::Content::with_text(message),
            action,
            error: None,
        }
    }
}

/// Kind of a ref name drawn as a pill in a menu label (finding #64).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillKind {
    Local,
    Remote,
    Tag,
    /// `HEAD` of a detached HEAD.
    Head,
}

impl PillKind {
    /// Ref kind whose pill style it uses (the detached HEAD looks like the
    /// checked-out branch, as in the graph).
    pub fn ref_kind(self) -> git_core::RefKind {
        match self {
            Self::Local | Self::Head => git_core::RefKind::LocalBranch,
            Self::Remote => git_core::RefKind::RemoteBranch,
            Self::Tag => git_core::RefKind::Tag,
        }
    }
}

/// How a ref pill looks, from the graph (see
/// [`crate::snapshot::RepoSnapshot::pill_look`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PillLook {
    /// Lane color id of the row of the ref's commit; `None`: the ref has
    /// no row (hidden, not loaded) and the pill takes its kind's color.
    pub lane: Option<u32>,
    /// The checked-out branch (check icon) or the detached HEAD.
    pub head: bool,
    /// A local branch combined with same-named remote branches on its
    /// commit, like its graph pill (cloud icon).
    pub remote: bool,
}

/// A ref name inside a menu label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefPart {
    pub name: String,
    pub kind: PillKind,
    pub look: PillLook,
}

/// Part of a rich menu label: plain text or a ref pill.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LabelPart {
    Text(String),
    Ref(RefPart),
}

impl LabelPart {
    /// Text part.
    pub fn text(text: impl Into<String>) -> Self {
        Self::Text(text.into())
    }

    /// Ref pill of `name`; its look is filled in by [`resolve_pills`].
    pub fn pill(name: impl Into<String>, kind: PillKind) -> Self {
        Self::Ref(RefPart {
            name: name.into(),
            kind,
            look: PillLook::default(),
        })
    }
}

/// Plain text of a rich label: the parts as one string.
pub fn plain_label(parts: &[LabelPart]) -> String {
    parts
        .iter()
        .map(|part| match part {
            LabelPart::Text(text) => text.as_str(),
            LabelPart::Ref(part) => part.name.as_str(),
        })
        .collect()
}

/// Color of a menu item's label and icon (finding #64).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    #[default]
    Normal,
    /// Reset, delete, drop stash, discard: the danger color.
    Danger,
}

/// Presentation of a menu item (finding #64, ADR-064).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ItemLook {
    /// Label with ref pills; empty: the plain label.
    pub parts: Vec<LabelPart>,
    /// Icon in the column on the left of the item (ADR-064).
    pub icon: Option<crate::icons::Icon>,
    pub tone: Tone,
}

/// What a menu item shows in its shortcut column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MenuShortcut {
    /// The shortcut of a registered action, shown with its text for this
    /// platform; while the menu is open, its key runs the item (finding
    /// #64, update 26).
    Action {
        id: crate::actions::ActionId,
        text: String,
    },
    /// A note such as "current"; no key.
    Note(String),
}

impl MenuShortcut {
    /// The shortcut of action `id` (`None` if it has none here).
    pub fn action(id: crate::actions::ActionId) -> Option<Self> {
        id.shortcut_text().map(|text| Self::Action { id, text })
    }

    pub fn note(text: impl Into<String>) -> Self {
        Self::Note(text.into())
    }

    /// The text in the shortcut column.
    pub fn text(&self) -> &str {
        match self {
            Self::Action { text, .. } | Self::Note(text) => text,
        }
    }

    /// The chord this item shows, as the registry defines it (the first
    /// one for the platform); notes have none.
    pub fn chord(&self, mac: bool) -> Option<crate::actions::Chord> {
        match self {
            Self::Action { id, .. } => crate::actions::shown_chord(*id, mac),
            Self::Note(_) => None,
        }
    }
}

#[derive(Debug, Clone)]
pub enum MenuEntry {
    Item {
        /// Plain text of the label (also of a rich label, see
        /// [`ItemLook::parts`]).
        label: String,
        /// Shortcut shown on the right, e.g. "S" (or a note such as
        /// "current").
        shortcut: Option<MenuShortcut>,
        enabled: bool,
        message: Box<Message>,
        /// Tooltip, e.g. "Not available yet" on disabled future actions.
        hint: Option<String>,
        /// Pills, icon and tone (finding #64).
        look: ItemLook,
    },
    /// Item with a check mark in front when `checked` (M11-03).
    Check {
        label: String,
        checked: bool,
        message: Box<Message>,
    },
    Separator,
}

impl MenuEntry {
    pub fn check(label: impl Into<String>, checked: bool, message: Message) -> Self {
        Self::Check {
            label: label.into(),
            checked,
            message: Box::new(message),
        }
    }

    pub fn item(label: impl Into<String>, message: Message) -> Self {
        Self::Item {
            label: label.into(),
            shortcut: None,
            enabled: true,
            message: Box::new(message),
            hint: None,
            look: ItemLook::default(),
        }
    }

    /// Plain text of the label (`None` for a separator).
    pub fn label(&self) -> Option<&str> {
        match self {
            Self::Item { label, .. } | Self::Check { label, .. } => Some(label),
            Self::Separator => None,
        }
    }

    /// Look of an item (`None` for checks and separators).
    #[cfg(test)]
    pub fn look(&self) -> Option<&ItemLook> {
        match self {
            Self::Item { look, .. } => Some(look),
            _ => None,
        }
    }

    fn look_mut(&mut self) -> Option<&mut ItemLook> {
        match self {
            Self::Item { look, .. } => Some(look),
            _ => None,
        }
    }

    /// The item with `parts` as its label (the plain label follows them).
    #[must_use]
    pub fn with_parts(mut self, parts: Vec<LabelPart>) -> Self {
        if let Self::Item { label, look, .. } = &mut self {
            *label = plain_label(&parts);
            look.parts = parts;
        }
        self
    }

    /// The item with `icon` in the column on the left.
    #[must_use]
    pub fn with_icon(mut self, icon: crate::icons::Icon) -> Self {
        if let Some(look) = self.look_mut() {
            look.icon = Some(icon);
        }
        self
    }

    /// The item in the danger color.
    #[must_use]
    pub fn danger(mut self) -> Self {
        if let Some(look) = self.look_mut() {
            look.tone = Tone::Danger;
        }
        self
    }
}

/// Fills in the look of every ref pill of `entries` with `lookup` (the
/// graph's lane colors, finding #64).
pub fn resolve_pills(entries: &mut [MenuEntry], lookup: impl Fn(&str, PillKind) -> PillLook) {
    for entry in entries {
        if let Some(look) = entry.look_mut() {
            for part in &mut look.parts {
                if let LabelPart::Ref(part) = part {
                    part.look = lookup(&part.name, part.kind);
                }
            }
        }
    }
}

/// Context menu opened at the cursor.
#[derive(Debug, Clone)]
pub struct ContextMenu {
    pub position: Point,
    pub entries: Vec<MenuEntry>,
    /// Entry chosen with ↑/↓ (M6-07); Enter runs it.
    pub highlighted: Option<usize>,
    /// Width that fits the longest item (measured, see [`menu_width`]).
    pub width: f32,
    /// How ref names in the labels are drawn: the setting when the menu
    /// opened (finding #64, ADR-064).
    pub ref_style: MenuRefStyle,
}

/// Narrowest menu (short menus keep a calm, even look).
pub const MENU_MIN_WIDTH: f32 = 220.0;
/// Widest menu; longer labels end in "…" with the full text as tooltip.
pub const MENU_MAX_WIDTH: f32 = 520.0;
pub const MENU_ITEM_HEIGHT: f32 = 26.0;
pub const MENU_SEPARATOR_HEIGHT: f32 = 9.0;
/// Text sizes of the menu items (label, shortcut) as the view draws them.
pub const MENU_LABEL_SIZE: f32 = 13.0;
pub const MENU_SHORTCUT_SIZE: f32 = 11.0;
/// Horizontal space of an item besides its texts: button padding (2 × 10),
/// menu padding (2 × 4), a little slack for rounding.
const MENU_ITEM_CHROME: f32 = 20.0 + 8.0 + 4.0;
/// Gap between a label and its shortcut.
const MENU_SHORTCUT_GAP: f32 = 16.0;

/// Font the menu texts are drawn in: the app's default font. Under test the
/// `iced_test` simulator draws `Font::DEFAULT` as Fira Sans.
#[cfg(not(test))]
const DRAWN_FONT: iced::Font = iced::Font::DEFAULT;
#[cfg(test)]
const DRAWN_FONT: iced::Font = iced::Font::with_name("Fira Sans");

/// The font texts are drawn in when they set none (see `DRAWN_FONT`).
pub fn text_font() -> iced::Font {
    DRAWN_FONT
}

/// Width of `text` at `size` in the default font, measured with the font
/// system the renderer uses (so it is exact on every platform).
pub fn text_width(text: &str, size: f32) -> f32 {
    text_width_in(text, size, DRAWN_FONT)
}

/// Width of `text` at `size` in `font` (see [`text_width`]).
pub fn text_width_in(text: &str, size: f32, font: iced::Font) -> f32 {
    use iced::advanced::text::Paragraph as _;
    let paragraph = iced::advanced::graphics::text::Paragraph::with_text(iced::advanced::Text {
        content: text,
        bounds: Size::INFINITE,
        size: size.into(),
        line_height: iced::widget::text::LineHeight::default(),
        font,
        align_x: iced::advanced::text::Alignment::Default,
        align_y: iced::alignment::Vertical::Top,
        shaping: iced::widget::text::Shaping::default(),
        wrapping: iced::widget::text::Wrapping::None,
    });
    paragraph.min_bounds().width
}

/// Text size, horizontal padding, icon sizes and gaps of a ref pill in a
/// menu label (finding #64): a little smaller than in the graph.
pub const MENU_PILL_TEXT_SIZE: f32 = 12.0;
pub const MENU_PILL_PADDING: f32 = 4.0;
pub const MENU_PILL_ICON_SIZE: f32 = 11.0;
pub const MENU_PILL_REMOTE_SIZE: f32 = 12.0;
pub const MENU_PILL_SPACING: f32 = 3.0;
/// Gap between the parts of a rich label (text parts are drawn trimmed).
pub const MENU_PART_GAP: f32 = 4.0;
/// Icon column on the left of an item (ADR-064): the icon (or the check
/// mark of a [`MenuEntry::Check`]), the slot it is centered in, and the
/// gap before the label.
pub const MENU_ICON_SIZE: f32 = 14.0;
pub const MENU_ICON_SLOT: f32 = 16.0;
pub const MENU_ICON_GAP: f32 = 8.0;

/// Lane color ids of `feature/x` and `develop` in the sample line of
/// Preferences → Appearance → "Names in context menus".
pub const SAMPLE_LANES: (u32, u32) = (2, 0);

/// Font of a ref name in the Colored style (finding #64): the label font,
/// semibold.
pub const MENU_REF_FONT: iced::Font = iced::Font {
    weight: iced::font::Weight::Semibold,
    ..DRAWN_FONT
};

/// Font of the name in the pill of the checked-out branch or a detached
/// HEAD in the graph (finding #65, ADR-065): the default font, bold. A
/// font without a bold face falls back to the next heavier, then the next
/// lighter weight (semibold) by the font system's weight matching.
pub const HEAD_PILL_FONT: iced::Font = iced::Font {
    weight: iced::font::Weight::Bold,
    ..DRAWN_FONT
};

/// The ref is the checked-out branch: its pill or name has a check icon.
pub fn shows_check(part: &RefPart) -> bool {
    part.look.head && part.kind == PillKind::Local
}

/// Width of a pill for `part`: text, padding, the 1 px frame, and the
/// check and cloud icons.
pub fn pill_width(part: &RefPart) -> f32 {
    let mut width = text_width(&part.name, MENU_PILL_TEXT_SIZE) + 2.0 * MENU_PILL_PADDING + 2.0;
    if shows_check(part) {
        width += MENU_PILL_ICON_SIZE + MENU_PILL_SPACING;
    }
    if part.look.remote {
        width += MENU_PILL_REMOTE_SIZE + MENU_PILL_SPACING;
    }
    width
}

/// Width of a ref name in the Colored style: the semibold name and the
/// check icon of the checked-out branch (no frame, no cloud).
pub fn colored_width(part: &RefPart) -> f32 {
    let mut width = text_width_in(&part.name, MENU_LABEL_SIZE, MENU_REF_FONT);
    if shows_check(part) {
        width += MENU_PILL_ICON_SIZE + MENU_PILL_SPACING;
    }
    width
}

/// Width of a ref name drawn in `style`.
fn ref_width(part: &RefPart, style: MenuRefStyle) -> f32 {
    match style {
        MenuRefStyle::Plain => text_width(&part.name, MENU_LABEL_SIZE),
        MenuRefStyle::Colored => colored_width(part),
        MenuRefStyle::Pills => pill_width(part),
    }
}

/// The parts of a rich label as the view draws them: text parts trimmed
/// (empty ones left out), each with whether a [`MENU_PART_GAP`] comes
/// before it: where the label has a space between two drawn parts
/// ("Rename <pill>…" keeps the "…" at the pill).
pub fn drawn_parts(parts: &[LabelPart]) -> Vec<(bool, LabelPart)> {
    let mut drawn: Vec<(bool, LabelPart)> = Vec::new();
    let mut space = false;
    for part in parts {
        match part {
            LabelPart::Text(text) => {
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    space |= !text.is_empty();
                    continue;
                }
                space |= text.starts_with(char::is_whitespace);
                drawn.push((space && !drawn.is_empty(), LabelPart::text(trimmed)));
                space = text.ends_with(char::is_whitespace);
            }
            LabelPart::Ref(_) => {
                drawn.push((space && !drawn.is_empty(), part.clone()));
                space = false;
            }
        }
    }
    drawn
}

/// Width of a rich label as the view draws it in `style`.
fn parts_width(parts: &[LabelPart], style: MenuRefStyle) -> f32 {
    drawn_parts(parts)
        .iter()
        .map(|(gap, part)| {
            let gap = if *gap { MENU_PART_GAP } else { 0.0 };
            gap + match part {
                LabelPart::Text(text) => text_width(text, MENU_LABEL_SIZE),
                LabelPart::Ref(part) => ref_width(part, style),
            }
        })
        .sum()
}

/// Width of an item's label: plain or rich.
fn label_width(label: &str, look: &ItemLook, style: MenuRefStyle) -> f32 {
    if look.parts.is_empty() {
        text_width(label, MENU_LABEL_SIZE)
    } else {
        parts_width(&look.parts, style)
    }
}

/// Room of the icon column on the left: reserved in every item of a menu
/// in which one item has an icon or a check mark, so the labels stay
/// aligned (ADR-064).
pub fn icon_column(entries: &[MenuEntry]) -> f32 {
    let any = entries.iter().any(|entry| match entry {
        MenuEntry::Item { look, .. } => look.icon.is_some(),
        MenuEntry::Check { .. } => true,
        MenuEntry::Separator => false,
    });
    if any {
        MENU_ICON_SLOT + MENU_ICON_GAP
    } else {
        0.0
    }
}

/// Room an item needs: label, shortcut with its gap, and the icon column.
fn item_width(
    label: &str,
    look: &ItemLook,
    shortcut: Option<&str>,
    icons: f32,
    style: MenuRefStyle,
) -> f32 {
    let shortcut = shortcut.map_or(0.0, |s| {
        text_width(s, MENU_SHORTCUT_SIZE) + MENU_SHORTCUT_GAP
    });
    label_width(label, look, style) + shortcut + icons + MENU_ITEM_CHROME
}

/// Width of a menu with `entries` with ref names in `style`: the widest
/// item, between [`MENU_MIN_WIDTH`] and [`MENU_MAX_WIDTH`].
pub fn menu_width(entries: &[MenuEntry], style: MenuRefStyle) -> f32 {
    let icons = icon_column(entries);
    entries
        .iter()
        .filter_map(|entry| match entry {
            MenuEntry::Item {
                label,
                shortcut,
                look,
                ..
            } => Some(item_width(
                label,
                look,
                shortcut.as_ref().map(MenuShortcut::text),
                icons,
                style,
            )),
            MenuEntry::Check { label, .. } => {
                Some(item_width(label, &ItemLook::default(), None, icons, style))
            }
            MenuEntry::Separator => None,
        })
        .fold(MENU_MIN_WIDTH, f32::max)
        .ceil()
        .min(MENU_MAX_WIDTH)
}

/// Longest prefix of `text` plus "…" that `fits` (binary search over the
/// char count); just "…" if none does.
fn shorten(text: &str, fits: impl Fn(&str) -> bool) -> String {
    let chars: Vec<char> = text.chars().collect();
    let (mut low, mut high) = (0, chars.len());
    while low < high {
        let mid = (low + high).div_ceil(2);
        let candidate: String = chars[..mid].iter().collect::<String>() + "…";
        if fits(&candidate) {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    chars[..low]
        .iter()
        .collect::<String>()
        .trim_end()
        .to_owned()
        + "…"
}

/// Shortens `label` with "…" until its item fits `width`.
fn fit_label(label: &str, shortcut: Option<&str>, icons: f32, width: f32) -> String {
    let plain = ItemLook::default();
    let style = MenuRefStyle::Plain;
    if item_width(label, &plain, shortcut, icons, style) <= width {
        return label.to_owned();
    }
    shorten(label, |candidate| {
        item_width(candidate, &plain, shortcut, icons, style) <= width
    })
}

/// `part` (trimmed text or pill) shortened with "…" so that it fits after
/// `kept`; `None` if not even "…" of it does.
fn shortened_part(
    kept: &[LabelPart],
    part: &LabelPart,
    fits: &impl Fn(&[LabelPart]) -> bool,
) -> Option<LabelPart> {
    let make = |candidate: &str| match part {
        LabelPart::Text(_) => LabelPart::Text(candidate.to_owned()),
        LabelPart::Ref(r) => LabelPart::Ref(RefPart {
            name: candidate.to_owned(),
            ..r.clone()
        }),
    };
    let text = match part {
        LabelPart::Text(text) => text.as_str(),
        LabelPart::Ref(r) => r.name.as_str(),
    };
    let fits_after = |candidate: &str| {
        let mut with = kept.to_vec();
        with.push(make(candidate));
        fits(&with)
    };
    let candidate = shorten(text, fits_after);
    (candidate != "…" || fits_after("…")).then(|| make(&candidate))
}

/// Shortens a rich label until its item fits `width`: the parts that fit
/// stay, the first one that does not ends in "…" (a pill keeps its frame
/// and never wraps), the rest is left out.
fn fit_parts(
    parts: &[LabelPart],
    shortcut: Option<&str>,
    icons: f32,
    width: f32,
    style: MenuRefStyle,
) -> Vec<LabelPart> {
    let fits = |parts: &[LabelPart]| {
        let look = ItemLook {
            parts: parts.to_vec(),
            ..ItemLook::default()
        };
        item_width("", &look, shortcut, icons, style) <= width
    };
    if fits(parts) {
        return parts.to_vec();
    }
    let mut kept: Vec<LabelPart> = Vec::new();
    for part in parts {
        let mut with = kept.clone();
        with.push(part.clone());
        if fits(&with) {
            kept = with;
            continue;
        }
        if let Some(part) = shortened_part(&kept, part, &fits) {
            kept.push(part);
            break;
        }
        // Not even "…" of this part fits: the parts before it end in "…"
        // instead (the last pill shortened, a text left out).
        while let Some(last) = kept.pop() {
            if let LabelPart::Ref(_) = last {
                if let Some(part) = shortened_part(&kept, &last, &fits) {
                    kept.push(part);
                    break;
                }
            }
            let mut with = kept.clone();
            with.push(LabelPart::text("…"));
            if fits(&with) {
                kept = with;
                break;
            }
        }
        if kept.is_empty() {
            kept.push(LabelPart::text("…"));
        }
        break;
    }
    kept
}

impl ContextMenu {
    /// Menu at `position` with ref names in the default style (Colored).
    #[cfg(test)]
    pub fn new(position: Point, entries: Vec<MenuEntry>) -> Self {
        Self::styled(position, entries, MenuRefStyle::default())
    }

    /// Menu at `position` with ref names in `style`, as wide as its
    /// longest item; items longer than [`MENU_MAX_WIDTH`] are shortened
    /// with "…" and show their full text as tooltip. Plain drops the
    /// rich labels: the plain label is what was shown before finding #64.
    pub fn styled(position: Point, mut entries: Vec<MenuEntry>, style: MenuRefStyle) -> Self {
        if style == MenuRefStyle::Plain {
            for entry in &mut entries {
                if let Some(look) = entry.look_mut() {
                    look.parts.clear();
                }
            }
        }
        let width = menu_width(&entries, style);
        let icons = icon_column(&entries);
        for entry in &mut entries {
            if let MenuEntry::Item {
                label,
                shortcut,
                hint,
                look,
                ..
            } = entry
            {
                let (fitted, parts) = if look.parts.is_empty() {
                    let shortcut = shortcut.as_ref().map(MenuShortcut::text);
                    (fit_label(label, shortcut, icons, width), None)
                } else {
                    let shortcut = shortcut.as_ref().map(MenuShortcut::text);
                    let parts = fit_parts(&look.parts, shortcut, icons, width, style);
                    if parts == look.parts {
                        (label.clone(), None)
                    } else {
                        (plain_label(&parts), Some(parts))
                    }
                };
                if fitted != *label {
                    *hint = Some(match hint.take() {
                        Some(reason) => format!("{label}\n{reason}"),
                        None => label.clone(),
                    });
                    *label = fitted;
                }
                if let Some(parts) = parts {
                    look.parts = parts;
                }
            }
        }
        Self {
            position,
            entries,
            highlighted: None,
            width,
            ref_style: style,
        }
    }

    /// Label, shortcut, icon column and the menu width of item `index`
    /// fit together.
    #[cfg(test)]
    pub fn item_fits(&self, index: usize) -> bool {
        let icons = icon_column(&self.entries);
        match self.entries.get(index) {
            Some(MenuEntry::Item {
                label,
                shortcut,
                look,
                ..
            }) => {
                let shortcut = shortcut.as_ref().map(MenuShortcut::text);
                item_width(label, look, shortcut, icons, self.ref_style) <= self.width
            }
            _ => true,
        }
    }

    fn enabled(&self, index: usize) -> bool {
        matches!(
            self.entries.get(index),
            Some(MenuEntry::Item { enabled: true, .. } | MenuEntry::Check { .. })
        )
    }

    /// Moves the keyboard highlight to the next (or previous) enabled item,
    /// wrapping around; the first press starts at the top (or bottom).
    pub fn move_highlight(&mut self, down: bool) {
        let count = self.entries.len();
        if count == 0 {
            return;
        }
        let mut index = match (self.highlighted, down) {
            (Some(i), true) => (i + 1) % count,
            (Some(i), false) => (i + count - 1) % count,
            (None, true) => 0,
            (None, false) => count - 1,
        };
        for _ in 0..count {
            if self.enabled(index) {
                self.highlighted = Some(index);
                return;
            }
            index = if down {
                (index + 1) % count
            } else {
                (index + count - 1) % count
            };
        }
    }

    /// The item whose shown shortcut is the key `key` with `modifiers`
    /// (finding #64, update 26): letters in any case, modifiers exact.
    /// Disabled items are found too, so the app can say why they do not
    /// run.
    pub fn shortcut_entry(
        &self,
        key: &iced::keyboard::Key,
        modifiers: iced::keyboard::Modifiers,
        mac: bool,
    ) -> Option<usize> {
        self.entries.iter().position(|entry| match entry {
            MenuEntry::Item {
                shortcut: Some(shortcut),
                ..
            } => shortcut
                .chord(mac)
                .is_some_and(|chord| chord.matches(key, modifiers, mac)),
            _ => false,
        })
    }

    /// Message of entry `index` if it is an enabled item.
    pub fn select(&self, index: usize) -> Option<Message> {
        match self.entries.get(index)? {
            MenuEntry::Item {
                enabled: true,
                message,
                ..
            } => Some(message.as_ref().clone()),
            MenuEntry::Check { message, .. } => Some(message.as_ref().clone()),
            _ => None,
        }
    }

    pub fn height(&self) -> f32 {
        self.entries
            .iter()
            .map(|e| match e {
                MenuEntry::Item { .. } | MenuEntry::Check { .. } => MENU_ITEM_HEIGHT,
                MenuEntry::Separator => MENU_SEPARATOR_HEIGHT,
            })
            .sum::<f32>()
            + 8.0
    }

    /// Top-left corner keeping the menu inside a window of `window` size:
    /// flips left/up when there is not enough room right/below the cursor,
    /// and stays as close to the cursor as the window allows when there is
    /// no room on either side (small window, high zoom).
    pub fn origin(&self, window: Size) -> Point {
        fn axis(cursor: f32, size: f32, room: f32) -> f32 {
            if cursor + size <= room {
                cursor
            } else if cursor - size >= 0.0 {
                cursor - size
            } else {
                (room - size).max(0.0)
            }
        }
        Point::new(
            axis(self.position.x, self.width, window.width),
            axis(self.position.y, self.height(), window.height),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu() -> ContextMenu {
        ContextMenu::new(
            Point::new(100.0, 100.0),
            vec![
                MenuEntry::item("First", Message::DismissNotice),
                MenuEntry::Separator,
                MenuEntry::Item {
                    label: "Disabled".into(),
                    shortcut: MenuShortcut::action(crate::actions::ActionId::StageSelected),
                    enabled: false,
                    message: Box::new(Message::Refresh),
                    hint: None,
                    look: ItemLook::default(),
                },
            ],
        )
    }

    #[test]
    fn arrows_skip_separators_and_disabled_items() {
        let mut menu = ContextMenu::new(
            Point::ORIGIN,
            vec![
                MenuEntry::item("A", Message::DismissNotice),
                MenuEntry::Separator,
                MenuEntry::Item {
                    label: "Off".into(),
                    shortcut: None,
                    enabled: false,
                    message: Box::new(Message::Refresh),
                    hint: None,
                    look: ItemLook::default(),
                },
                MenuEntry::item("B", Message::Refresh),
            ],
        );
        menu.move_highlight(true);
        assert_eq!(menu.highlighted, Some(0));
        menu.move_highlight(true);
        assert_eq!(menu.highlighted, Some(3));
        menu.move_highlight(true);
        assert_eq!(menu.highlighted, Some(0), "wraps");
        menu.move_highlight(false);
        assert_eq!(menu.highlighted, Some(3));
        let mut up = ContextMenu::new(Point::ORIGIN, menu.entries.clone());
        up.move_highlight(false);
        assert_eq!(up.highlighted, Some(3), "starts at the bottom");
        let mut none = ContextMenu::new(Point::ORIGIN, vec![MenuEntry::Separator]);
        none.move_highlight(true);
        assert_eq!(none.highlighted, None);
    }

    #[test]
    fn only_enabled_items_can_be_selected() {
        let menu = menu();
        assert!(matches!(menu.select(0), Some(Message::DismissNotice)));
        assert!(menu.select(1).is_none(), "separator");
        assert!(menu.select(2).is_none(), "disabled");
        assert!(menu.select(9).is_none(), "out of range");
    }

    #[test]
    fn menu_stays_inside_the_window() {
        let menu = menu();
        let window = Size::new(800.0, 600.0);
        assert_eq!(menu.origin(window), Point::new(100.0, 100.0));

        let corner = ContextMenu::new(Point::new(790.0, 590.0), menu.entries.clone());
        let origin = corner.origin(window);
        assert_eq!(origin.x, 790.0 - menu.width);
        assert!(origin.y + corner.height() <= 600.0);
        // No room above or below (high zoom): as low as the window allows.
        let height = corner.height();
        let short = Size::new(800.0, height + 40.0);
        let mut middle = corner.clone();
        middle.position = Point::new(100.0, 60.0);
        assert_eq!(middle.origin(short).y, 40.0);
        let tiny = Size::new(800.0, height - 10.0);
        assert_eq!(middle.origin(tiny).y, 0.0);
    }

    /// Finding #64: a rich label keeps its plain text (menu tests and
    /// `select_label` use it); pills get their look from the lookup.
    #[test]
    fn rich_labels_keep_their_plain_text() {
        let entry = MenuEntry::item("", Message::Refresh)
            .with_parts(vec![
                LabelPart::text("Merge "),
                LabelPart::pill("origin/topic", PillKind::Remote),
                LabelPart::text(" into "),
                LabelPart::pill("main", PillKind::Local),
            ])
            .with_icon(crate::icons::Icon::Merge);
        assert_eq!(entry.label(), Some("Merge origin/topic into main"));
        assert!(
            matches!(&entry, MenuEntry::Item { label, .. } if label == "Merge origin/topic into main")
        );
        let look = entry.look().cloned().unwrap_or_default();
        assert_eq!(look.icon, Some(crate::icons::Icon::Merge));
        assert_eq!(look.tone, Tone::Normal);
        assert_eq!(MenuEntry::Separator.label(), None);
        assert_eq!(
            MenuEntry::check("Dark", true, Message::Refresh).label(),
            Some("Dark")
        );
        let danger = MenuEntry::item("Delete", Message::Refresh).danger();
        assert_eq!(danger.look().map(|l| l.tone), Some(Tone::Danger));
        // Checks and separators take no look.
        assert!(MenuEntry::Separator
            .with_icon(crate::icons::Icon::Trash)
            .look()
            .is_none());

        let mut entries = vec![entry, MenuEntry::Separator];
        resolve_pills(&mut entries, |name, kind| PillLook {
            lane: (kind == PillKind::Local).then_some(3),
            head: name == "main",
            remote: false,
        });
        let parts = &entries[0]
            .look()
            .map(|l| l.parts.clone())
            .unwrap_or_default();
        let looks: Vec<PillLook> = parts
            .iter()
            .filter_map(|p| match p {
                LabelPart::Ref(r) => Some(r.look),
                LabelPart::Text(_) => None,
            })
            .collect();
        assert_eq!(
            looks,
            [
                PillLook::default(),
                PillLook {
                    lane: Some(3),
                    head: true,
                    remote: false
                }
            ]
        );
    }

    #[test]
    fn the_icon_column_is_reserved_when_one_item_has_an_icon() {
        let plain = vec![
            MenuEntry::item("Copy SHA", Message::Refresh),
            MenuEntry::Separator,
        ];
        assert_eq!(icon_column(&plain), 0.0);
        let mut with = plain.clone();
        with.push(
            MenuEntry::item("Revert", Message::Refresh).with_icon(crate::icons::Icon::Revert),
        );
        assert_eq!(icon_column(&with), MENU_ICON_SLOT + MENU_ICON_GAP);
        // Check marks use the same column.
        let checks = vec![MenuEntry::check("Author", true, Message::Refresh)];
        assert_eq!(icon_column(&checks), MENU_ICON_SLOT + MENU_ICON_GAP);
    }

    /// Finding #64 (update 26): the shown shortcut finds its item, letters
    /// in any case, modifiers exact; notes and unknown keys find nothing.
    #[test]
    fn shown_shortcuts_find_their_item() {
        use crate::actions::ActionId;
        use iced::keyboard::{key::Named, Key, Modifiers};
        let item = |label: &str, shortcut| MenuEntry::Item {
            label: label.into(),
            shortcut,
            enabled: true,
            message: Box::new(Message::Refresh),
            hint: None,
            look: ItemLook::default(),
        };
        let menu = ContextMenu::new(
            Point::ORIGIN,
            vec![
                item("Current", Some(MenuShortcut::note("current"))),
                item("Stage", MenuShortcut::action(ActionId::StageSelected)),
                MenuEntry::Separator,
                item("Fetch all", MenuShortcut::action(ActionId::FetchAll)),
            ],
        );
        let ch = |c: &str| Key::Character(c.into());
        for mac in [false, true] {
            let command = if mac {
                Modifiers::LOGO
            } else {
                Modifiers::CTRL
            };
            assert_eq!(
                menu.shortcut_entry(&ch("s"), Modifiers::empty(), mac),
                Some(1)
            );
            assert_eq!(
                menu.shortcut_entry(&ch("S"), Modifiers::empty(), mac),
                Some(1)
            );
            assert_eq!(menu.shortcut_entry(&ch("s"), Modifiers::SHIFT, mac), None);
            assert_eq!(menu.shortcut_entry(&ch("s"), command, mac), None);
            assert_eq!(menu.shortcut_entry(&ch("l"), command, mac), Some(3));
            assert_eq!(menu.shortcut_entry(&ch("l"), Modifiers::empty(), mac), None);
            assert_eq!(menu.shortcut_entry(&ch("c"), Modifiers::empty(), mac), None);
            let enter = Key::Named(Named::Enter);
            assert_eq!(menu.shortcut_entry(&enter, Modifiers::empty(), mac), None);
        }
        assert_eq!(
            MenuShortcut::action(ActionId::StageSelected).map(|s| s.text().to_owned()),
            Some("S".to_owned())
        );
    }

    #[test]
    fn confirm_dialog_defaults_to_the_action() {
        let modal = Modal::confirm("Discard?", "Really?", "Discard", true, Message::Refresh);
        assert_eq!(modal.buttons[1].kind, ButtonKind::Danger);
        assert!(matches!(modal.default_action(), Some(Message::Refresh)));
        assert!(modal.action(0).is_none(), "cancel only closes");
    }
}
