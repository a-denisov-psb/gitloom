//! Rendering of the modal dialog and the context menu above the window.

use iced::widget::{
    button, column, container, mouse_area, opaque, pick_list, row, scrollable, space, text,
    text_input, Column, Row,
};
use iced::{Element, Fill, Font, Length, Padding};

use crate::app::Message;
use crate::overlay::{
    drawn_parts, ButtonKind, ContextMenu, FieldKind, Form, ItemLook, LabelPart, MenuEntry, Modal,
    PillKind, RefPart, Tone, MENU_ICON_GAP, MENU_ICON_SIZE, MENU_ICON_SLOT, MENU_ITEM_HEIGHT,
    MENU_LABEL_SIZE, MENU_PART_GAP, MENU_SHORTCUT_SIZE,
};
use crate::settings::MenuRefStyle;
use crate::theme;
use crate::ui::muted;

const DIALOG_WIDTH: f32 = 520.0;

/// Room kept between a dialog and the window edge (finding #45).
const DIALOG_MARGIN: f32 = 16.0;

/// Centers `dialog` in the window; it is never larger than the window
/// minus [`DIALOG_MARGIN`] and its content scrolls when the window is too
/// low (finding #45: small windows at a high zoom).
fn fit<'a>(dialog: iced::widget::Container<'a, Message>) -> iced::widget::Container<'a, Message> {
    container(crate::ui::vscroll(container(dialog).center_x(Fill)).width(Fill))
        .padding(DIALOG_MARGIN)
        .center(Fill)
}

/// Dialog centered over a dimmed, input-blocking backdrop.
pub fn modal(modal: &Modal) -> Element<'_, Message> {
    let mut content = column![text(&modal.title).size(17), text(&modal.text)].spacing(12);
    if let Some(details) = &modal.details {
        // Git indents file lists with tabs, which the font has no glyph for.
        let details = details.replace('\t', "    ");
        content = content.push(
            container(
                scrollable(
                    text(details)
                        .font(Font::MONOSPACE)
                        .size(12)
                        .wrapping(text::Wrapping::WordOrGlyph),
                )
                .height(Length::Shrink),
            )
            .max_height(260)
            .padding(8)
            .width(Fill)
            .style(theme::dialog_details),
        );
    }
    if let Some(note) = &modal.note {
        content = content.push(muted(note.as_str()).size(12));
    }
    let buttons = modal.buttons.iter().enumerate().map(|(index, b)| {
        let style = match b.kind {
            ButtonKind::Primary => button::primary,
            ButtonKind::Secondary => button::secondary,
            ButtonKind::Danger => button::danger,
        };
        let button = button(text(&b.label))
            .on_press_maybe(b.disabled.is_none().then_some(Message::ModalAction(index)))
            .padding([6, 14])
            .style(style);
        match &b.disabled {
            Some(reason) => crate::ui::panel::with_tooltip_text(button.into(), reason.clone()),
            None => button.into(),
        }
    });
    content = content.push(row![space::horizontal()].extend(buttons).spacing(8));

    let dialog = container(content)
        .width(Fill)
        .max_width(DIALOG_WIDTH)
        .padding(20)
        .style(theme::dialog);

    // The backdrop swallows clicks so nothing below reacts while the dialog is open.
    opaque(
        mouse_area(fit(dialog).style(theme::backdrop))
            .on_press(Message::ModalClosed)
            .interaction(iced::mouse::Interaction::Idle),
    )
}

/// Id of the first input of a form, focused when the form opens.
pub const FORM_FIRST_INPUT: &str = "form-first-input";

/// Form dialog: labelled inputs, validation message, Cancel and submit.
pub fn form(form: &Form) -> Element<'_, Message> {
    let mut content = column![text(&form.title).size(17)].spacing(12);
    if !form.text.is_empty() {
        content = content.push(text(&form.text));
    }
    let mut first_text = true;
    for (index, field) in form.fields.iter().enumerate() {
        let input: Element<'_, Message> = match &field.kind {
            FieldKind::Text => {
                let mut input = text_input("", &field.value)
                    .on_input(move |value| Message::FormInput {
                        field: index,
                        value,
                    })
                    .on_submit(Message::FormSubmit)
                    .padding(6)
                    .style(theme::input);
                if first_text {
                    input = input.id(FORM_FIRST_INPUT);
                    first_text = false;
                }
                input.into()
            }
            FieldKind::Choice(options) => {
                pick_list(options.clone(), Some(field.value.clone()), move |value| {
                    Message::FormInput {
                        field: index,
                        value,
                    }
                })
                .width(Fill)
                .into()
            }
            FieldKind::Check => {
                content = content.push(
                    iced::widget::checkbox(field.value == "true")
                        .label(field.label.clone())
                        .on_toggle(move |checked| Message::FormInput {
                            field: index,
                            value: checked.to_string(),
                        }),
                );
                continue;
            }
        };
        content = content.push(column![muted(&field.label).size(12), input].spacing(4));
    }
    if let Some(error) = &form.error {
        content = content.push(text(error).size(12).style(theme::text_danger));
    }
    content = content.push(
        row![
            space::horizontal(),
            button(text("Cancel"))
                .on_press(Message::FormClosed)
                .padding([6, 14])
                .style(button::secondary),
            button(text(&form.submit))
                .on_press(Message::FormSubmit)
                .padding([6, 14])
                .style(button::primary),
        ]
        .spacing(8),
    );
    let dialog = container(content)
        .width(Fill)
        .max_width(DIALOG_WIDTH)
        .padding(20)
        .style(theme::dialog);
    opaque(
        mouse_area(fit(dialog).style(theme::backdrop)).interaction(iced::mouse::Interaction::Idle),
    )
}

/// Keyboard shortcut list (Ctrl+/): all registered shortcuts grouped by
/// category, with a filter; actions of later tasks are marked disabled.
pub fn shortcut_list(filter: &str) -> Element<'_, Message> {
    use crate::actions::{self, MAC};

    let mut rows = Column::new().spacing(2);
    let groups = actions::shortcut_rows(filter, MAC);
    if groups.is_empty() {
        rows = rows.push(muted("No matching shortcut"));
    }
    for (category, entries) in groups {
        rows = rows.push(
            container(text(category.title()).size(13)).padding(Padding::default().top(8).bottom(2)),
        );
        for action in entries {
            let label = row![text(&action.label).size(13)].spacing(8);
            let keys = text(action.shortcut_labels(MAC))
                .size(12)
                .font(Font::MONOSPACE);
            rows = rows.push(
                row![label, space::horizontal(), keys]
                    .align_y(iced::Center)
                    .padding([2, 4]),
            );
        }
    }
    let content = column![
        row![
            text("Keyboard shortcuts").size(17),
            space::horizontal(),
            button(text("Close"))
                .on_press(Message::ShortcutListClosed)
                .padding([4, 12])
                .style(button::secondary),
        ]
        .align_y(iced::Center),
        text_input("Filter shortcuts", filter)
            .id(crate::app::SHORTCUT_FILTER_INPUT)
            .on_input(Message::ShortcutFilterChanged)
            .padding(6)
            .style(theme::input),
        crate::ui::vscroll(rows).height(Fill),
    ]
    .spacing(12);
    let dialog = container(content)
        .width(DIALOG_WIDTH + 80.0)
        .max_height(640)
        .padding(20)
        .style(theme::dialog);
    // Clicks inside the list must not reach the backdrop, which closes it.
    opaque(
        mouse_area(
            container(opaque(dialog))
                .center(Fill)
                .style(theme::backdrop),
        )
        .on_press(Message::ShortcutListClosed)
        .interaction(iced::mouse::Interaction::Idle),
    )
}

/// About dialog (M6-03): name, version, commit, license, links and the
/// third-party components.
pub fn about() -> Element<'static, Message> {
    use crate::about;
    use git_core::identity;

    let link = |label: &'static str, target: String| {
        button(text(label).size(13))
            .on_press(Message::OpenLink(target))
            .padding([4, 10])
            .style(button::secondary)
    };
    let components = about::components();
    let mut list = Column::new().spacing(1);
    for component in components {
        list = list.push(
            row![
                text(component.name).size(12).width(Fill),
                text(component.version).size(12).width(90),
                muted(component.license).size(12).width(170),
            ]
            .spacing(8),
        );
    }
    let content = column![
        row![
            column![
                text(identity::DISPLAY_NAME).size(22),
                muted(env!("CARGO_PKG_DESCRIPTION")),
            ]
            .spacing(4),
            space::horizontal(),
            button(text("Close"))
                .on_press(Message::AboutClosed)
                .padding([4, 12])
                .style(button::secondary),
        ]
        .align_y(iced::alignment::Vertical::Top),
        column![
            text(format!("Version {}", about::version())),
            muted(format!("Commit {}", about::commit())).size(12),
        ]
        .spacing(2),
        text(format!(
            "Copyright © 2026 the {} contributors. Licensed under {} – free software \
             without warranty.",
            identity::DISPLAY_NAME,
            about::LICENSE_ID
        ))
        .size(12),
        row![
            link("User guide", about::user_guide_url(about::version())),
            link("License", about::LICENSE_URL.to_owned()),
            link(
                "Third-party licenses",
                about::notices_target(std::env::current_exe().ok().as_deref())
            ),
            link("Repository", identity::REPOSITORY_URL.to_owned()),
            link("Report an issue", identity::ISSUES_URL.to_owned()),
        ]
        .spacing(8)
        .wrap(),
        text(format!("Third-party components ({})", components.len())).size(13),
        container(crate::ui::vscroll(list).height(220))
            .padding(8)
            .width(Fill)
            .style(theme::dialog_details),
    ]
    .spacing(12);
    let dialog = container(content)
        .width(DIALOG_WIDTH + 80.0)
        .padding(20)
        .style(theme::dialog);
    // Clicks inside the dialog must not reach the backdrop, which closes it.
    opaque(
        mouse_area(
            container(opaque(dialog))
                .center(Fill)
                .style(theme::backdrop),
        )
        .on_press(Message::AboutClosed)
        .interaction(iced::mouse::Interaction::Idle),
    )
}

/// Command palette (Ctrl+P): query field at the top center, results with
/// the shortcut or path on the right, disabled entries with their reason.
pub fn palette(palette: &crate::palette::Palette) -> Element<'_, Message> {
    let mut rows = Column::new().spacing(1);
    if palette.loading {
        rows = rows.push(container(muted("Loading…")).padding([6, 10]));
    } else if palette.shown_count() == 0 {
        rows = rows.push(container(muted("No matches")).padding([6, 10]));
    }
    for (index, entry) in palette.shown().enumerate() {
        let mut line = row![text(&entry.label).size(13).wrapping(text::Wrapping::None)]
            .spacing(8)
            .align_y(iced::Center);
        if let Some(reason) = &entry.disabled {
            line = line.push(muted(reason).size(11));
        }
        line = line.push(space::horizontal());
        if let Some(detail) = &entry.detail {
            line = line.push(
                muted(detail)
                    .size(11)
                    .wrapping(text::Wrapping::None)
                    .font(Font::MONOSPACE),
            );
        }
        let style = if entry.disabled.is_some() {
            theme::menu_item_disabled
        } else {
            theme::menu_item
        };
        rows = rows.push(
            button(line)
                .on_press(Message::PaletteRun(index))
                .padding([5, 10])
                .width(Fill)
                .style(move |theme, status| {
                    if index == palette.selected {
                        theme::menu_item(theme, iced::widget::button::Status::Hovered)
                    } else {
                        style(theme, status)
                    }
                }),
        );
    }
    let list = crate::ui::vscroll(rows).height(Length::Shrink);
    let content = column![
        text_input(palette.mode.placeholder(), &palette.query)
            .id(crate::app::PALETTE_INPUT)
            .on_input(Message::PaletteQuery)
            .on_submit(Message::PaletteSubmit)
            .padding(8)
            .style(theme::input)
            .size(14),
        container(list).max_height(420),
    ]
    .spacing(8);
    let dialog = container(content).width(620).padding(10).style(theme::menu);
    opaque(
        mouse_area(
            container(opaque(dialog))
                .width(Fill)
                .height(Fill)
                .align_x(iced::Center)
                .padding(Padding::default().top(60)),
        )
        .on_press(Message::PaletteClosed)
        .interaction(iced::mouse::Interaction::Idle),
    )
}

/// Menu at its origin; a click anywhere else closes it.
/// Commit message dialog (reword, squash).
/// "Clone a repository" (M10-02): URL, where to clone to, name, full path,
/// submodules; progress and Cancel while it runs.
pub fn clone_dialog(dialog: &crate::clone_dialog::CloneDialog) -> Element<'_, Message> {
    let idle = dialog.running.is_none();
    let field = |label: &'static str, input: Element<'static, Message>| {
        column![text(label).size(12), input].spacing(4)
    };
    let input = |placeholder: &str, value: &str, on_input: fn(String) -> Message| {
        let mut input = iced::widget::text_input(placeholder, value)
            .padding(6)
            .style(theme::input);
        if idle {
            input = input.on_input(on_input).on_submit(Message::CloneSubmit);
        }
        input
    };
    let url = input(
        "https://github.com/owner/repo.git",
        &dialog.url,
        Message::CloneUrlChanged,
    )
    .id(CLONE_URL_INPUT);
    let parent = row![
        input("Folder", &dialog.parent, Message::CloneParentChanged),
        button(text("Browse…"))
            .on_press_maybe(idle.then_some(Message::CloneBrowse))
            .padding([6, 12])
            .style(button::secondary),
    ]
    .spacing(6);
    let name = input("Folder name", &dialog.name, Message::CloneNameChanged);
    let full_path = dialog
        .full_path()
        .map_or_else(String::new, |p| p.display().to_string());
    let mut submodules = iced::widget::checkbox(dialog.submodules)
        .label("Clone submodules")
        .size(14)
        .text_size(12);
    if idle {
        submodules = submodules.on_toggle(Message::CloneSubmodulesToggled);
    }
    let mut content = column![
        text("Clone a repository").size(17),
        column![text("URL").size(12), url].spacing(4),
        column![text("Where to clone to").size(12), parent].spacing(4),
        column![text("Name").size(12), name].spacing(4),
        field("Full path", muted(full_path).size(12).into()),
        submodules,
    ]
    .spacing(12);
    if let Some(progress) = dialog.progress_text() {
        content = content.push(text(progress).size(12));
    }
    if let Some(error) = &dialog.error {
        content = content.push(
            text(error)
                .size(12)
                .style(theme::text_danger)
                .wrapping(text::Wrapping::WordOrGlyph),
        );
    }
    let ready = idle && dialog.problem().is_none();
    content = content.push(
        row![
            space::horizontal(),
            button(text("Cancel"))
                .on_press(Message::CloneCancel)
                .padding([6, 14])
                .style(button::secondary),
            button(text("Clone"))
                .on_press_maybe(ready.then_some(Message::CloneSubmit))
                .padding([6, 14])
                .style(button::primary),
        ]
        .spacing(8),
    );
    let dialog = container(content)
        .width(Fill)
        .max_width(DIALOG_WIDTH)
        .padding(20)
        .style(theme::dialog);
    opaque(
        mouse_area(fit(dialog).style(theme::backdrop)).interaction(iced::mouse::Interaction::Idle),
    )
}

/// "Commit message prompt" (M10-07): read-only preview, size, notes and
/// the reminder about secrets; Copy (also Ctrl+C) and Close.
pub fn prompt_dialog(prompt: &git_core::prompt::Prompt) -> Element<'_, Message> {
    let size = prompt.text.chars().count();
    let mut info = column![muted(format!("{} characters", group_digits(size))).size(12)].spacing(2);
    for note in &prompt.notes {
        info = info.push(muted(note.clone()).size(12));
    }
    info = info.push(
        text("Check the diff for secrets before sharing it.")
            .size(12)
            .style(theme::text_warning),
    );
    let preview = container(
        crate::ui::vscroll(
            text(&prompt.text)
                .font(Font::MONOSPACE)
                .size(12)
                .wrapping(text::Wrapping::WordOrGlyph),
        )
        .height(Length::Fixed(320.0)),
    )
    .padding(8)
    .width(Fill)
    .style(theme::dialog_details);
    let title = match &prompt.source {
        git_core::prompt::PromptSource::Staged => "Commit message prompt".to_owned(),
        git_core::prompt::PromptSource::Commit(id) => format!(
            "Commit message prompt for commit {}",
            id.get(..7).unwrap_or(id)
        ),
    };
    let content = column![
        text(title).size(17),
        preview,
        info,
        row![
            space::horizontal(),
            button(text("Close"))
                .on_press(Message::PromptClosed)
                .padding([6, 14])
                .style(button::secondary),
            button(text("Copy"))
                .on_press(Message::PromptCopy)
                .padding([6, 14])
                .style(button::primary),
        ]
        .spacing(8),
    ]
    .spacing(12);
    let dialog = container(content)
        .width(Fill)
        .max_width(720)
        .padding(20)
        .style(theme::dialog);
    opaque(
        mouse_area(fit(dialog).style(theme::backdrop)).interaction(iced::mouse::Interaction::Idle),
    )
}

/// `12345` as "12,345".
pub fn group_digits(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// "Start a local repository" (M10-03): name, where, full path, default
/// branch, README and `.gitignore`.
pub fn init_dialog(dialog: &crate::clone_dialog::InitDialog) -> Element<'_, Message> {
    let idle = !dialog.running;
    let input = |placeholder: &str, value: &str, on_input: fn(String) -> Message| {
        let mut input = iced::widget::text_input(placeholder, value)
            .padding(6)
            .style(theme::input);
        if idle {
            input = input.on_input(on_input).on_submit(Message::InitSubmit);
        }
        input
    };
    let full_path = dialog
        .full_path()
        .map_or_else(String::new, |p| p.display().to_string());
    let mut readme = iced::widget::checkbox(dialog.readme)
        .label("Create README.md")
        .size(14)
        .text_size(12);
    if idle {
        readme = readme.on_toggle(Message::InitReadmeToggled);
    }
    let templates: Vec<String> = std::iter::once(crate::clone_dialog::NO_GITIGNORE.to_owned())
        .chain(
            git_core::init::GITIGNORE_TEMPLATES
                .iter()
                .map(|(name, _)| (*name).to_owned()),
        )
        .collect();
    let chosen = dialog
        .gitignore
        .clone()
        .unwrap_or_else(|| crate::clone_dialog::NO_GITIGNORE.to_owned());
    let gitignore = pick_list(templates, Some(chosen), Message::InitGitignoreChosen)
        .padding(6)
        .width(Fill);
    let mut content = column![
        text("Start a local repository").size(17),
        column![
            text("Name").size(12),
            input("my-project", &dialog.name, Message::InitNameChanged).id(INIT_NAME_INPUT)
        ]
        .spacing(4),
        column![
            text("Initialize in").size(12),
            row![
                input("Folder", &dialog.parent, Message::InitParentChanged),
                button(text("Browse…"))
                    .on_press_maybe(idle.then_some(Message::InitBrowse))
                    .padding([6, 12])
                    .style(button::secondary),
            ]
            .spacing(6)
        ]
        .spacing(4),
        column![text("Full path").size(12), muted(full_path).size(12)].spacing(4),
        column![
            text("Default branch").size(12),
            input("main", &dialog.branch, Message::InitBranchChanged)
        ]
        .spacing(4),
        readme,
        column![text(".gitignore template").size(12), gitignore].spacing(4),
    ]
    .spacing(12);
    if let Some(error) = &dialog.error {
        content = content.push(
            text(error)
                .size(12)
                .style(theme::text_danger)
                .wrapping(text::Wrapping::WordOrGlyph),
        );
    }
    let ready = idle && dialog.problem().is_none();
    content = content.push(
        row![
            space::horizontal(),
            button(text("Cancel"))
                .on_press_maybe(idle.then_some(Message::InitClosed))
                .padding([6, 14])
                .style(button::secondary),
            button(text("Create repository"))
                .on_press_maybe(ready.then_some(Message::InitSubmit))
                .padding([6, 14])
                .style(button::primary),
        ]
        .spacing(8),
    );
    let dialog = container(content)
        .width(Fill)
        .max_width(DIALOG_WIDTH)
        .padding(20)
        .style(theme::dialog);
    opaque(
        mouse_area(fit(dialog).style(theme::backdrop)).interaction(iced::mouse::Interaction::Idle),
    )
}

/// Id of the name field (focused when the init dialog opens).
pub const INIT_NAME_INPUT: &str = "init-name";

/// Id of the URL field (focused when the clone dialog opens).
pub const CLONE_URL_INPUT: &str = "clone-url";

pub fn message_dialog(dialog: &crate::overlay::MessageDialog) -> Element<'_, Message> {
    let mut content = column![
        text(&dialog.title).size(17),
        iced::widget::text_editor(&dialog.editor)
            .on_action(Message::CommitMessageEdited)
            .padding(6)
            .style(theme::editor)
            .height(180),
    ]
    .spacing(12);
    if let Some(error) = &dialog.error {
        content = content.push(text(error).size(12).style(theme::text_danger));
    }
    content = content.push(
        row![
            space::horizontal(),
            button(text("Cancel"))
                .on_press(Message::CommitMessageClosed)
                .padding([6, 14])
                .style(button::secondary),
            button(text(&dialog.submit))
                .on_press(Message::CommitMessageSubmit)
                .padding([6, 14])
                .style(button::primary),
        ]
        .spacing(8),
    );
    let dialog = container(content)
        .width(Fill)
        .max_width(DIALOG_WIDTH)
        .padding(20)
        .style(theme::dialog);
    opaque(
        mouse_area(fit(dialog).style(theme::backdrop)).interaction(iced::mouse::Interaction::Idle),
    )
}

/// Label of a menu item: plain text, or text and ref names in `style`
/// (finding #64; Plain menus have no rich labels left).
fn menu_label<'a>(
    label: &str,
    look: &ItemLook,
    enabled: bool,
    style: MenuRefStyle,
) -> Element<'a, Message> {
    if look.parts.is_empty() {
        return text(label.to_owned())
            .size(MENU_LABEL_SIZE)
            .wrapping(text::Wrapping::None)
            .into();
    }
    let mut line = Row::new().align_y(iced::Center);
    for (gap, part) in drawn_parts(&look.parts) {
        if gap {
            line = line.push(space::horizontal().width(MENU_PART_GAP));
        }
        line = line.push(match part {
            LabelPart::Text(t) => {
                Element::from(text(t).size(MENU_LABEL_SIZE).wrapping(text::Wrapping::None))
            }
            LabelPart::Ref(part) => match style {
                MenuRefStyle::Pills => menu_pill(part, enabled),
                MenuRefStyle::Colored => colored_ref(part, enabled),
                MenuRefStyle::Plain => Element::from(
                    text(part.name)
                        .size(MENU_LABEL_SIZE)
                        .wrapping(text::Wrapping::None),
                ),
            },
        });
    }
    line.into()
}

/// A ref name in the Colored style (finding #64, update 26): semibold in
/// the lane color of its commit, readable on the menu; the checked-out
/// branch keeps its check icon.
fn colored_ref<'a>(part: RefPart, enabled: bool) -> Element<'a, Message> {
    let color = theme::menu_ref_text(
        part.kind.ref_kind(),
        part.look.head,
        part.look.lane,
        enabled,
    );
    let mut content = row![]
        .spacing(crate::overlay::MENU_PILL_SPACING)
        .align_y(iced::Center);
    if crate::overlay::shows_check(&part) {
        let (kind, head, lane) = (part.kind.ref_kind(), part.look.head, part.look.lane);
        content = content.push(crate::icons::colored(
            crate::icons::Icon::Check,
            crate::overlay::MENU_PILL_ICON_SIZE,
            move |theme| theme::menu_ref_text(kind, head, lane, enabled)(theme),
        ));
    }
    content
        .push(
            text(part.name)
                .size(MENU_LABEL_SIZE)
                .font(crate::overlay::MENU_REF_FONT)
                .wrapping(text::Wrapping::None)
                .style(move |theme| text::Style {
                    color: Some(color(theme)),
                }),
        )
        .into()
}

/// A ref pill in a menu label: the graph's pill, a little smaller.
fn menu_pill<'a>(part: RefPart, enabled: bool) -> Element<'a, Message> {
    use crate::icons::{tinted, Icon};
    let mut content = row![]
        .spacing(crate::overlay::MENU_PILL_SPACING)
        .align_y(iced::Center);
    if part.look.head && part.kind == PillKind::Local {
        content = content.push(tinted(
            Icon::Check,
            crate::overlay::MENU_PILL_ICON_SIZE,
            |p| p.text,
        ));
    }
    content = content.push(
        text(part.name)
            .size(crate::overlay::MENU_PILL_TEXT_SIZE)
            .wrapping(text::Wrapping::None),
    );
    if part.look.remote {
        content = content.push(tinted(
            Icon::Cloud,
            crate::overlay::MENU_PILL_REMOTE_SIZE,
            |p| p.text_muted,
        ));
    }
    container(content)
        .padding([0.0, crate::overlay::MENU_PILL_PADDING])
        .style(theme::menu_pill(
            part.kind.ref_kind(),
            part.look.head,
            part.look.lane,
            enabled,
        ))
        .into()
}

/// A menu item (`MenuEntry::Item`): label with ref names in `style`,
/// shortcut, the icon column when `icons` is reserved, the danger tone,
/// the keyboard highlight and the tooltip. `on_press` is `None` for a
/// disabled item. Also draws the sample line in Preferences → Appearance.
pub fn menu_item<'a>(
    entry: &MenuEntry,
    icons: f32,
    highlighted: bool,
    on_press: Option<Message>,
    style: MenuRefStyle,
) -> Element<'a, Message> {
    let MenuEntry::Item {
        label,
        shortcut,
        enabled,
        hint,
        look,
        ..
    } = entry
    else {
        return space::horizontal().into();
    };
    let enabled = *enabled;
    let danger = look.tone == Tone::Danger;
    let mut line = Row::new().align_y(iced::Center);
    // The icon column on the left (ADR-064): reserved in every item when
    // one item of the menu has an icon; items without one leave it empty.
    if icons > 0.0 {
        let icon = look.icon.map(|icon| {
            Element::from(crate::icons::colored(icon, MENU_ICON_SIZE, move |theme| {
                theme::menu_icon_color(&theme::palette(theme), danger, enabled)
            }))
        });
        line = line.push(icon_slot(icon));
    }
    // Items never wrap: a wrapped label would overlap the next item.
    line = line
        .push(menu_label(label, look, enabled, style))
        .push(space::horizontal());
    if let Some(shortcut) = shortcut {
        line = line.push(muted(shortcut.text().to_owned()).size(MENU_SHORTCUT_SIZE));
    }
    let item = button(line.align_y(iced::Center))
        .on_press_maybe(on_press.filter(|_| enabled))
        .height(MENU_ITEM_HEIGHT)
        .padding([4, 10])
        .width(Fill)
        .style(move |theme, status| {
            // The keyboard highlight looks like hover.
            let status = if highlighted && status == button::Status::Active {
                button::Status::Hovered
            } else {
                status
            };
            if danger {
                theme::menu_item_danger(theme, status)
            } else {
                theme::menu_item(theme, status)
            }
        });
    match hint {
        Some(hint) => crate::ui::panel::with_tooltip_text(item.into(), hint.clone()),
        None => item.into(),
    }
}

/// The icon column of a menu item (ADR-064): `icon` centered in its slot,
/// then the gap before the label; empty without an icon.
fn icon_slot(icon: Option<Element<'_, Message>>) -> Element<'_, Message> {
    let slot = match icon {
        Some(icon) => container(icon).center_x(MENU_ICON_SLOT),
        None => container(space::horizontal()).width(MENU_ICON_SLOT),
    };
    row![slot, space::horizontal().width(MENU_ICON_GAP)].into()
}

/// The sample line of Preferences → Appearance → "Names in context
/// menus" (finding #64, update 26): "Merge feature/x into develop" as a
/// real menu item in `style`, with lane colors of the active theme.
pub fn menu_sample<'a>(style: MenuRefStyle) -> Element<'a, Message> {
    use crate::overlay::{PillLook, SAMPLE_LANES};
    let pill = |name: &str, kind, look| {
        LabelPart::Ref(RefPart {
            name: name.into(),
            kind,
            look,
        })
    };
    let (feature, develop) = SAMPLE_LANES;
    let entry = MenuEntry::item("", Message::Noop)
        .with_parts(vec![
            LabelPart::text("Merge "),
            pill(
                "feature/x",
                PillKind::Local,
                PillLook {
                    lane: Some(feature),
                    ..PillLook::default()
                },
            ),
            LabelPart::text(" into "),
            pill(
                "develop",
                PillKind::Local,
                PillLook {
                    lane: Some(develop),
                    head: true,
                    remote: false,
                },
            ),
        ])
        .with_icon(crate::icons::Icon::Merge);
    let menu = ContextMenu::styled(iced::Point::ORIGIN, vec![entry], style);
    let icons = crate::overlay::icon_column(&menu.entries);
    let item = menu
        .entries
        .first()
        .map(|entry| menu_item(entry, icons, false, Some(Message::Noop), style))
        .unwrap_or_else(|| space::horizontal().into());
    container(item)
        .width(menu.width)
        .padding(4)
        .style(theme::menu)
        .into()
}

pub fn context_menu(menu: &ContextMenu, window: iced::Size) -> Element<'_, Message> {
    let origin = menu.origin(window);
    let icons = crate::overlay::icon_column(&menu.entries);
    let entries = Column::with_children(menu.entries.iter().enumerate().map(|(index, entry)| {
        match entry {
            MenuEntry::Check { label, checked, .. } => {
                // The check mark uses the icon column (ADR-064).
                let mark = checked.then(|| {
                    Element::from(crate::icons::icon(
                        crate::icons::Icon::Check,
                        MENU_ICON_SIZE,
                    ))
                });
                let line = row![
                    icon_slot(mark),
                    text(label)
                        .size(MENU_LABEL_SIZE)
                        .wrapping(text::Wrapping::None),
                ]
                .align_y(iced::Center);
                let highlighted = menu.highlighted == Some(index);
                button(line)
                    .on_press(Message::MenuSelected(index))
                    .height(MENU_ITEM_HEIGHT)
                    .padding([4, 10])
                    .width(Fill)
                    .style(move |theme, status| {
                        let status = if highlighted && status == button::Status::Active {
                            button::Status::Hovered
                        } else {
                            status
                        };
                        theme::menu_item(theme, status)
                    })
                    .into()
            }
            MenuEntry::Separator => container(space::horizontal())
                .height(1)
                .width(Fill)
                .style(theme::menu_separator)
                .padding(Padding::from([4, 0]))
                .into(),
            MenuEntry::Item { enabled, .. } => menu_item(
                entry,
                icons,
                menu.highlighted == Some(index),
                enabled.then_some(Message::MenuSelected(index)),
                menu.ref_style,
            ),
        }
    }));

    let menu = container(entries)
        .width(menu.width.min(window.width))
        .padding(4)
        .style(theme::menu);

    opaque(
        mouse_area(
            container(menu)
                .padding(Padding::default().left(origin.x).top(origin.y))
                .width(Fill)
                .height(Fill),
        )
        .on_press(Message::MenuClosed)
        .on_right_press(Message::MenuClosed),
    )
}

#[cfg(test)]
mod prompt_tests {
    #[test]
    fn digits_are_grouped() {
        assert_eq!(super::group_digits(0), "0");
        assert_eq!(super::group_digits(999), "999");
        assert_eq!(super::group_digits(12_345), "12,345");
        assert_eq!(super::group_digits(1_234_567), "1,234,567");
    }
}
