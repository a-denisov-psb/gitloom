//! Center pane: commit table with the lane graph computed by `git-graph`.
//!
//! Every row draws its own slice of the graph (segments and node), so rows
//! can be rendered independently.

use git_core::{Commit, Head, RefKind, Reference};
use git_graph::{Row, Segment};
use iced::mouse;
use iced::widget::canvas::{self, Frame, Geometry, LineDash, Path, Stroke};
use iced::widget::{
    button, column, container, responsive, row, scrollable, space, text, tooltip, Column,
};
use iced::{alignment, Color, Element, Fill, Length, Point, Rectangle, Renderer, Theme};

use crate::app::Message;
use crate::format;
use crate::graph_columns::{ColumnId, ColumnWidths};
use crate::icons::{self, Icon};
use crate::repo_view::{RepoView, Selection};
use crate::theme;
use crate::ui::muted;

pub const ROW_HEIGHT: f32 = 30.0;
const LANE_WIDTH: f32 = 18.0;
const GRAPH_PADDING: f32 = 6.0;
const ROW_PADDING: u16 = 8;
const SCROLLBAR_WIDTH: f32 = 12.0;
/// Height of the horizontal scrollbar strip below the table (M11-16).
const HBAR_HEIGHT: f32 = 10.0;
/// Room the table needs besides its columns: row paddings and scrollbar.
const FIXED_WIDTH: f32 = 2.0 * ROW_PADDING as f32 + SCROLLBAR_WIDTH;
const MIN_LANES: u16 = 2;
/// Tooltip of a stash node whose base commit is gone (finding #58).
pub const STASH_BASE_MISSING: &str = "Base commit is no longer in the history";
/// Narrowest Graph column: one whole lane (M11-02; with the cell padding
/// since M15-05, so the overflow slot's nodes are not cut off).
pub const MIN_GRAPH_WIDTH: f32 = CELL_PADDING + GRAPH_PADDING * 2.0 + LANE_WIDTH;
/// Horizontal padding of a table cell (both sides).
const CELL_PADDING: f32 = 4.0;
/// Header label size.
const HEADER_SIZE: f32 = 11.0;
const MAX_LANES: u16 = 12;
const NODE_RADIUS: f32 = 9.0;
const MERGE_RADIUS: f32 = 4.5;
/// Side of the stash square and of the icon inside it (M11-05).
const STASH_SIZE: f32 = 16.0;
const STASH_ICON: f32 = 10.0;
/// Graph line style like GitKraken's (M7-18, measured against a
/// reference screenshot; style tokens in M9): line width, the radius of
/// the rounded 90° turn where an edge leaves or joins a node, and the
/// dotted pattern of WIP and stash edges.
pub(crate) const LINE_WIDTH: f32 = 1.5;
const CORNER_RADIUS: f32 = 6.0;
const DASH: [f32; 2] = [2.0, 2.0];
/// Lines run this far past the top and bottom edge of their row. The canvas
/// clips them at the row edge, which the renderer snaps to physical pixels
/// the same way for both neighbours, so rows join without a gap at any
/// scale factor (M6-23). At least one physical pixel down to a scale of 0.5.
const EDGE_OVERLAP: f32 = 2.0;
/// Rows rendered above and below the viewport.
const OVERSCAN: usize = 10;

pub fn view<'a>(
    repo: &'a RepoView,
    avatars: &'a crate::avatars::Avatars,
    appearance: &crate::settings::Appearance,
    now: i64,
) -> Element<'a, Message> {
    let lanes = repo.snapshot.layout.max_width;
    let widths = repo.column_widths.sanitized(MIN_GRAPH_WIDTH);
    let graph_width = column_width(&widths, ColumnId::Graph, graph_width(lanes));
    // A Graph column narrower than the lanes draws the overflowing lanes'
    // nodes in its last slot (M15-05).
    let overflow = overflow_slot(graph_width, lanes);
    let columns = Columns::shown(appearance);
    let table = responsive(move |size| {
        // Every column has its own width (M11-16): the table is as wide as
        // its columns, the message fills a wider viewport, and a wider
        // table scrolls horizontally (header and rows together).
        let viewport = size.width;
        let layout = crate::graph_columns::layout(
            viewport,
            FIXED_WIDTH,
            columns.sum(&widths, graph_width),
            widths.message,
        );
        let message_width = Length::Fixed(layout.message);
        let header_cell = |label: &'static str, column: ColumnId| -> Element<'_, Message> {
            let width = match column {
                ColumnId::Message => layout.message,
                _ => column_width(&widths, column, graph_width),
            };
            // Date and SHA fit their content and have no handle (fix
            // 2026-11-12).
            if !column.is_resizable() {
                return cell(muted(label).size(HEADER_SIZE), width);
            }
            let handle = crate::ui::column_handle::column_handle(
                Message::ColumnDragStarted {
                    column,
                    origin: width,
                },
                Message::ColumnDragged,
                Message::ColumnDragEnded,
                Message::ColumnFit { column, viewport },
            );
            iced::widget::Stack::with_children([
                cell(muted(label).size(HEADER_SIZE), width),
                container(handle)
                    .width(width)
                    .height(Fill)
                    .align_x(alignment::Horizontal::Right)
                    .into(),
            ])
            .width(width)
            .into()
        };
        // The header cells line up with the row cells; the buttons lie over
        // its right end like GitKraken's gear.
        let mut header: iced::widget::Row<'_, Message> = row![
            header_cell("BRANCH / TAG", ColumnId::Refs),
            header_cell("GRAPH", ColumnId::Graph),
            header_cell("COMMIT MESSAGE", ColumnId::Message),
        ];
        if columns.author {
            header = header.push(header_cell("AUTHOR", ColumnId::Author));
        }
        if columns.date {
            header = header.push(header_cell("DATE", ColumnId::Date));
        }
        if columns.sha {
            header = header.push(header_cell("SHA", ColumnId::Sha));
        }
        // Above the vertical scrollbar's room of the rows.
        header = header.push(space::horizontal().width(SCROLLBAR_WIDTH));
        let mut buttons = row![].align_y(iced::Center);
        if repo.search.is_none() {
            let tip = match crate::actions::ActionId::SearchCommits.shortcut_text() {
                Some(keys) => format!("Search commits ({keys})"),
                None => "Search commits".to_owned(),
            };
            buttons = buttons.push(crate::ui::panel::with_tooltip_text(
                iced::widget::button(icons::tinted(Icon::Search, 13.0, |p| p.text_muted))
                    .on_press(Message::SearchOpened)
                    .padding([2, 3])
                    .style(theme::flat)
                    .into(),
                tip,
            ));
        }
        buttons = buttons.push(crate::ui::panel::with_tooltip_text(
            crate::ui::context_area::click_area(
                iced::widget::mouse_area(
                    container(icons::tinted(Icon::Settings, 13.0, |p| p.text_muted))
                        .padding([2, 3]),
                )
                .interaction(iced::mouse::Interaction::Pointer),
                Message::GraphColumnMenu,
            ),
            "Columns".to_owned(),
        ));
        // Header and rows move by the same offset (M11-16).
        let offset = repo.graph_h_offset.min(layout.max_offset);
        let header_row = crate::ui::shift::shift(
            container(header.padding([0, ROW_PADDING]).align_y(iced::Center))
                .width(layout.table)
                .height(24)
                .align_y(alignment::Vertical::Center),
            offset,
        );
        let header = iced::widget::Stack::with_children([
            header_row,
            container(
                container(buttons)
                    .padding([0, 2])
                    .height(Fill)
                    .align_y(alignment::Vertical::Center)
                    .style(theme::column_header),
            )
            .width(Fill)
            .height(24)
            .align_x(alignment::Horizontal::Right)
            .into(),
        ]);
        let header = container(header)
            .height(24)
            .width(Fill)
            .clip(true)
            .style(theme::column_header);

        // Only the visible rows (plus overscan) exist; spacers keep the scrollbar exact.
        // A truncated history ends with a note row.
        let graph_rows = repo.snapshot.layout.len();
        let total = graph_rows + usize::from(repo.snapshot.truncated);
        let (first, last) = visible_range(repo.scroll.offset, repo.scroll.height, total);
        let mut rows = Column::with_capacity(last - first + 2)
            .push(space::vertical().height(first as f32 * ROW_HEIGHT));
        for row_index in first..last {
            rows = rows.push(if row_index < graph_rows {
                graph_row(
                    repo,
                    avatars,
                    row_index,
                    &RowLayout {
                        widths: &widths,
                        graph_width,
                        overflow,
                        columns,
                        message_width,
                        now,
                    },
                )
            } else {
                truncated_row()
            });
        }
        rows = rows.push(space::vertical().height((total - last) as f32 * ROW_HEIGHT));

        // The vertical scrollbar keeps its room at the right edge of the
        // viewport (M6-22) while the rows move sideways (M11-16).
        let rows = crate::ui::shift::shift(
            container(rows).width(layout.table - SCROLLBAR_WIDTH),
            offset,
        );
        let list = scrollable(rows)
            .id(repo.graph_scroll_id.clone())
            .spacing(crate::ui::SCROLLBAR_GAP)
            .on_scroll(|viewport| Message::GraphScrolled {
                offset: viewport.absolute_offset().y,
                height: viewport.bounds().height,
            })
            .height(Fill);
        // Shift+wheel and a horizontal wheel scroll sideways like the diffs.
        let list = crate::ui::context_area::wheel_observer(list, |delta, shift| {
            crate::diff_hscroll::wheel_to_horizontal(delta, shift, cfg!(target_os = "macos"))
                .map(Message::GraphWheel)
        });
        let mut table = match &repo.search {
            Some(search) => column![search_bar(search), header],
            None => column![header],
        };
        // A running operation: a row in the warning color above the
        // commits (M12-05); a click shows the WIP panel.
        if let Some(status) = repo.operation() {
            table = table.push(operation_row(status.row));
        }
        let mut table = table.push(list);
        if layout.max_offset > 0.0 {
            table = table.push(horizontal_bar(repo, viewport, layout.max_offset));
        }
        table.into()
    });

    container(table)
        .width(Fill)
        .height(Fill)
        .style(theme::graph)
        .into()
}

/// Horizontal scrollbar below a table wider than its viewport (M11-16):
/// it reports moves and follows wheel scrolling.
fn horizontal_bar(repo: &RepoView, viewport: f32, max: f32) -> Element<'_, Message> {
    scrollable(
        space::horizontal()
            .width(viewport + max)
            .height(HBAR_HEIGHT),
    )
    .direction(scrollable::Direction::Horizontal(
        scrollable::Scrollbar::new(),
    ))
    .id(repo.graph_hscroll_id.clone())
    .on_scroll(|viewport| Message::GraphHScrolled {
        offset: viewport.absolute_offset().x,
        max: viewport.content_bounds().width - viewport.bounds().width,
    })
    .width(Fill)
    .height(HBAR_HEIGHT)
    .into()
}

/// Commit search above the graph (M5-07): query, "n of m", previous/next,
/// close.
fn search_bar(search: &crate::search::SearchState) -> Element<'_, Message> {
    let button = |icon: Icon, message: Message, tip: &str, enabled: bool| {
        crate::ui::panel::with_tooltip_text(
            iced::widget::button(icons::button_icon(icon, 14.0, enabled))
                .on_press_maybe(enabled.then_some(message))
                .padding([3, 6])
                .style(theme::flat)
                .into(),
            tip.to_owned(),
        )
    };
    let any = !search.matches.is_empty();
    let content = row![
        icons::tinted(Icon::Search, 14.0, |p| p.text_muted),
        iced::widget::text_input(
            "Search commits: message, author, email or SHA",
            &search.query
        )
        .id(crate::app::SEARCH_INPUT)
        .on_input(Message::SearchInput)
        .on_submit(Message::SearchSubmit)
        .padding([4, 8])
        .style(theme::input)
        .size(13),
        muted(search.counter()).size(12).width(70),
        button(
            Icon::ChevronUp,
            Message::SearchStep { forward: false },
            "Previous match (Shift+Enter)",
            any
        ),
        button(
            Icon::ChevronDown,
            Message::SearchStep { forward: true },
            "Next match (Enter)",
            any
        ),
        button(
            Icon::Close,
            Message::SearchClosed,
            "Close search (Esc)",
            true
        ),
    ]
    .spacing(6)
    .padding([4, ROW_PADDING])
    .align_y(iced::Center);
    container(content)
        .width(Fill)
        .style(theme::column_header)
        .into()
}

/// "A file conflict was found when attempting to merge into main".
fn operation_row<'a>(label: String) -> Element<'a, Message> {
    let content = container(
        row![
            icons::tinted(Icon::Alert, 14.0, |p| p.warning),
            text(label).size(13).wrapping(text::Wrapping::None),
        ]
        .spacing(8)
        .align_y(alignment::Vertical::Center),
    )
    .height(ROW_HEIGHT)
    .width(Fill)
    .clip(true)
    .padding([0, 12])
    .align_y(alignment::Vertical::Center)
    .style(theme::operation_row);
    iced::widget::mouse_area(content)
        .on_press(Message::WipSelected)
        .interaction(mouse::Interaction::Pointer)
        .into()
}

fn truncated_row<'a>() -> Element<'a, Message> {
    container(muted(format!(
        "History truncated at {} commits",
        format::thousands(crate::snapshot::LOG_LIMIT)
    )))
    .height(ROW_HEIGHT)
    .width(Fill)
    .padding([0, 16])
    .align_y(alignment::Vertical::Center)
    .into()
}

/// Optional columns shown next to the commit message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Columns {
    pub author: bool,
    pub date: bool,
    pub sha: bool,
}

impl Columns {
    /// The optional columns the settings show (gear menu, Preferences →
    /// Appearance; M11-03).
    pub fn shown(appearance: &crate::settings::Appearance) -> Self {
        Self {
            author: appearance.graph_author,
            date: appearance.graph_date,
            sha: appearance.graph_sha,
        }
    }

    /// Summed width of Branch/Tag, Graph and the shown optional columns.
    pub fn sum(&self, widths: &ColumnWidths, graph_width: f32) -> f32 {
        widths.refs
            + graph_width
            + if self.author { widths.author } else { 0.0 }
            + if self.date {
                fixed_width(ColumnId::Date)
            } else {
                0.0
            }
            + if self.sha {
                fixed_width(ColumnId::Sha)
            } else {
                0.0
            }
    }
}

/// Width of `column`: its stored width, or the fixed width of Date and SHA.
fn column_width(widths: &ColumnWidths, column: ColumnId, auto_graph: f32) -> f32 {
    widths
        .width(column, auto_graph)
        .unwrap_or_else(|| fixed_width(column))
}

/// Fixed width of the Date and SHA columns (fix 2026-11-12): their content
/// always has the same width. Date: `DDDD-DD-DD DD:DD` with the widest
/// digit of the cell font; SHA: 7 monospace characters; at least the
/// header label; plus cell padding and slack. Font and size are constant
/// (the zoom scales logical pixels), so it is measured once. 0 for the
/// resizable columns.
pub fn fixed_width(column: ColumnId) -> f32 {
    static WIDTHS: std::sync::OnceLock<(f32, f32)> = std::sync::OnceLock::new();
    let (date, sha) = *WIDTHS.get_or_init(|| {
        use crate::overlay::{text_width, text_width_in};
        let widest = ('0'..='9')
            .max_by(|a, b| {
                text_width(&a.to_string(), TEXT_SIZE)
                    .total_cmp(&text_width(&b.to_string(), TEXT_SIZE))
            })
            .unwrap_or('0');
        let template: String = "DDDD-DD-DD DD:DD".replace('D', &widest.to_string());
        let fit = |content: f32, label: &str| {
            content.max(text_width(label, HEADER_SIZE)) + 2.0 * CELL_PADDING + FIT_SLACK
        };
        (
            fit(text_width(&template, TEXT_SIZE), "DATE"),
            fit(
                text_width_in("0000000", TEXT_SIZE, iced::Font::MONOSPACE),
                "SHA",
            ),
        )
    });
    match column {
        ColumnId::Date => date,
        ColumnId::Sha => sha,
        _ => 0.0,
    }
}

/// Ref pill geometry, shared by [`pill`] and [`pills_width`].
const PILL_PADDING: f32 = 6.0;
const PILL_TEXT_SIZE: f32 = 12.0;
const PILL_ICON_SIZE: f32 = 11.0;
const REMOTE_ICON_SIZE: f32 = 12.0;
const PILL_SPACING: f32 = 4.0;
/// Size of the "+N" after the first pill.
const MORE_SIZE: f32 = 11.0;

/// Default text size of the table (the app's default).
const TEXT_SIZE: f32 = 13.0;
/// Slack added to measured widths so rounding never clips the text.
const FIT_SLACK: f32 = 2.0;

/// Optimal width of `column` (double click on its border, M11-02): the
/// widest content in the visible rows; Graph: all lanes of the loaded
/// layout, at most half of the `table` width. Not limited here; the caller
/// applies minimum and room.
pub fn optimal_column_width(repo: &RepoView, column: ColumnId, table: f32) -> f32 {
    use crate::overlay::text_width;
    if !column.is_resizable() {
        return fixed_width(column);
    }
    if column == ColumnId::Graph {
        return crate::graph_columns::graph_optimal(
            lanes_width(repo.snapshot.layout.max_width),
            table,
        );
    }
    let snapshot = &repo.snapshot;
    let wip = usize::from(snapshot.has_wip);
    // Before the first scroll event the height is unknown: a typical window.
    let height = if repo.scroll.height > 0.0 {
        repo.scroll.height
    } else {
        40.0 * ROW_HEIGHT
    };
    let (first, last) = crate::ui::rows_in_view(
        repo.scroll.offset,
        height,
        snapshot.layout.len(),
        ROW_HEIGHT,
        0,
    );
    let commits = (first.saturating_sub(wip)..last.saturating_sub(wip))
        .filter_map(|index| snapshot.commits.get(index).map(|commit| (index, commit)));
    let content = commits
        .map(|(index, commit)| match column {
            ColumnId::Refs => {
                let refs: Vec<&Reference> = snapshot.refs_at(index).collect();
                pills_width(&ref_labels(&refs, &snapshot.head, commit))
            }
            ColumnId::Author => text_width(&commit.author, TEXT_SIZE),
            ColumnId::Message => text_width(&commit.summary, TEXT_SIZE),
            ColumnId::Graph | ColumnId::Date | ColumnId::Sha => 0.0,
        })
        .fold(0.0_f32, f32::max);
    content + 2.0 * CELL_PADDING + FIT_SLACK
}

/// Width of the pill group [`ref_pills`] draws for `labels`.
fn pills_width(labels: &[RefLabel]) -> f32 {
    use crate::overlay::text_width;
    let Some(first) = labels.first() else {
        return 0.0;
    };
    // Padding 6 on both sides and the 1 px border.
    let mut pill = 2.0 * PILL_PADDING + 2.0 + text_width(&first.text, PILL_TEXT_SIZE);
    if first.head && first.kind == LabelKind::Local {
        pill += PILL_ICON_SIZE + PILL_SPACING;
    }
    if !first.remotes.is_empty() {
        pill += REMOTE_ICON_SIZE + PILL_SPACING;
    }
    if labels.len() > 1 {
        pill += PILL_SPACING + text_width(&more_label(labels), MORE_SIZE);
    }
    pill
}

/// Rows `first..last` intersecting the viewport, extended by [`OVERSCAN`].
pub fn visible_range(offset: f32, height: f32, total: usize) -> (usize, usize) {
    crate::ui::rows_in_view(offset, height, total, ROW_HEIGHT, OVERSCAN)
}

/// New scroll offset that brings `row` fully into view, if it is not visible.
pub fn reveal_offset(row: usize, offset: f32, height: f32) -> Option<f32> {
    let top = row as f32 * ROW_HEIGHT;
    let bottom = top + ROW_HEIGHT;
    if top < offset {
        Some(top)
    } else if bottom > offset + height {
        Some((bottom - height).max(0.0))
    } else {
        None
    }
}

/// Width of the graph column for `lanes` lanes (clamped to 2..=12).
pub fn graph_width(lanes: u16) -> f32 {
    lanes_width(lanes.clamp(MIN_LANES, MAX_LANES))
}

/// Lanes a Graph column `width` wide has room for, at least one (M15-05).
pub fn capacity(width: f32) -> u16 {
    // The same room as `lanes_width`: cell and graph paddings.
    let room = (width - CELL_PADDING - GRAPH_PADDING * 2.0) / LANE_WIDTH;
    // Saturating float-to-int cast; `room` is finite for finite widths.
    (room.floor().max(1.0) as u16).max(1)
}

/// The overflow slot of a Graph column `width` wide showing `lanes` lanes
/// (M15-05): `None` when they fit, else the last lane of the column, where
/// the nodes of every lane from it on are drawn without lines. Decided per
/// column, so lines never break between rows.
pub fn overflow_slot(width: f32, lanes: u16) -> Option<u16> {
    let capacity = capacity(width);
    (lanes > capacity).then(|| capacity - 1)
}

/// Lane a node of `lane` is drawn in: its own, or the overflow slot.
fn shown_lane(lane: u16, slot: Option<u16>) -> u16 {
    slot.map_or(lane, |slot| lane.min(slot))
}

/// Width all `lanes` need (at least one): the optimal Graph width. The
/// canvas starts at the column edge and `lane_x` adds `CELL_PADDING`, so
/// it counts here too; without it the node in the last lane lost 2 px
/// (fix with M13-04).
pub fn lanes_width(lanes: u16) -> f32 {
    CELL_PADDING + GRAPH_PADDING * 2.0 + LANE_WIDTH * f32::from(lanes.max(1))
}

/// Column geometry shared by all rows of one frame.
#[derive(Clone, Copy)]
pub struct RowLayout<'w> {
    pub widths: &'w ColumnWidths,
    pub graph_width: f32,
    /// The Graph column is narrower than the lanes: the overflow slot
    /// (M15-05).
    pub overflow: Option<u16>,
    pub columns: Columns,
    /// Fill, or the minimum when the window is too narrow.
    pub message_width: Length,
    /// Current time for the time markers (M14-06).
    pub now: i64,
}

/// The time marker of commit row `index` (M14-06): its relative date when
/// that differs from the commit above (always on the first commit).
pub fn time_marker(
    snapshot: &crate::snapshot::RepoSnapshot,
    index: usize,
    now: i64,
) -> Option<String> {
    let label = format::time_marker(snapshot.commits.get(index)?.author_time, now);
    let above = index
        .checked_sub(1)
        .and_then(|i| snapshot.commits.get(i))
        .map(|c| format::time_marker(c.author_time, now));
    (above.as_deref() != Some(label.as_str())).then_some(label)
}

/// The commit message with the time marker pill at the right edge.
fn message_with_marker(
    summary: Element<'_, Message>,
    marker: Option<String>,
) -> Element<'_, Message> {
    match marker {
        None => summary,
        // The first layer sets the stack's size: the whole cell.
        Some(label) => iced::widget::stack![
            container(summary)
                .width(Fill)
                .height(Fill)
                .align_y(iced::Center),
            container(
                container(text(label).size(11).wrapping(text::Wrapping::None))
                    .padding([1, 6])
                    .style(theme::time_marker)
            )
            .width(Fill)
            .height(Fill)
            .align_x(iced::Right)
            .align_y(iced::Center)
            .padding(iced::Padding::ZERO.right(4)),
        ]
        .into(),
    }
}

/// One table row: the WIP row or a commit row.
pub fn graph_row<'a>(
    repo: &'a RepoView,
    avatars: &crate::avatars::Avatars,
    row_index: usize,
    layout: &RowLayout<'_>,
) -> Element<'a, Message> {
    let RowLayout {
        widths,
        graph_width,
        overflow,
        columns,
        message_width,
        now,
    } = *layout;
    let snapshot = &repo.snapshot;
    let Some(layout_row) = snapshot.layout.row(row_index) else {
        return container(text("")).height(ROW_HEIGHT).into();
    };
    let color = layout_row.color.0;

    if snapshot.has_wip && row_index == 0 {
        let tree = &snapshot.working_tree;
        let count = |icon: Icon, n: usize| {
            row![
                icons::tinted(icon, 12.0, |p| p.text_muted),
                muted(n.to_string())
            ]
            .spacing(4)
            .align_y(iced::Center)
        };
        let summary = row![
            muted("// WIP"),
            count(Icon::Pencil, tree.unstaged.len()),
            count(Icon::Check, tree.staged.len()),
        ]
        .spacing(12)
        .align_y(iced::Center);
        let refs: Element<'_, Message> = match &repo.new_branch {
            Some(input) if input.row.is_none() => new_branch_input(input),
            _ => text("").into(),
        };
        let content = row![
            cell(refs, widths.refs),
            graph_column(
                graph_cell(layout_row, row_index, Node::Wip, false, false, overflow),
                graph_width,
            ),
            cell(summary, message_width),
        ];
        return row_button(
            content,
            repo.selection == Some(Selection::Wip),
            color,
            Message::WipSelected,
        );
    }

    let index = row_index - usize::from(snapshot.has_wip);
    let Some(commit) = snapshot.commits.get(index) else {
        return container(text("")).height(ROW_HEIGHT).into();
    };
    let is_stash = snapshot.is_stash(&commit.id);
    // Rows that do not match an active search are dimmed (M5-07).
    let dimmed = repo.search.as_ref().is_some_and(|s| s.dims(index));
    let node = if is_stash {
        Node::Stash
    } else if commit.parents.len() > 1 {
        Node::Merge
    } else {
        Node::Commit {
            initials: format::initials(&commit.author),
            avatar: avatars.get(&commit.email).cloned(),
        }
    };
    let summary = if dimmed {
        text(&commit.summary).style(theme::text_faint)
    } else if commit.parents.len() > 1 {
        muted(&commit.summary)
    } else {
        text(&commit.summary)
    };

    let selected =
        repo.selected_commit() == Some(commit.id.as_str()) || repo.multi.contains(&commit.id);
    let refs: Vec<&Reference> = snapshot.refs_at(index).collect();
    let labels = ref_labels(&refs, &snapshot.head, commit);
    let drag = repo.drag.as_ref();
    let refs_cell: Element<'_, Message> = match &repo.new_branch {
        Some(input) if input.row.as_deref() == Some(commit.id.as_str()) => {
            cell(new_branch_input(input), widths.refs)
        }
        _ => {
            let pills = ref_pills(&labels, drag, color, &commit.id);
            let content = match snapshot.flow_label(index) {
                // The tip of a deleted branch in the Git flow layout (M13-04).
                Some(label) => cell(
                    row![
                        pills,
                        flow_pill(label, snapshot.flow_tooltip(index).unwrap_or_default())
                    ]
                    .spacing(PILL_SPACING)
                    .align_y(iced::Center),
                    widths.refs,
                ),
                None => cell(pills, widths.refs),
            };
            // Hover-expand of hidden labels (finding #68, ADR-067).
            match overflow_labels(&labels) {
                Some(all) => {
                    let open = repo.ref_overflow.as_ref().filter(|o| o.commit == commit.id);
                    crate::ui::ref_overflow::ref_overflow(
                        content,
                        open.map(|_| overflow_list(all, drag, color)),
                        &commit.id,
                        open.is_some_and(|o| o.pinned),
                    )
                }
                None => content,
            }
        }
    };
    let head = has_halo(snapshot, row_index);
    let graph = graph_with_avatar(layout_row, row_index, node, dimmed, head, overflow);
    // The node's branch type in the Git flow layout (M13-04); a stash
    // without its base commit says why it has no line (finding #58).
    let node_tip = if snapshot.stash_base_missing(&commit.id) {
        Some(STASH_BASE_MISSING.to_owned())
    } else {
        snapshot.flow_tooltip(index)
    };
    let graph = match node_tip {
        Some(tip) => tooltip(
            graph,
            container(text(tip).size(12))
                .padding([4, 8])
                .style(theme::tooltip),
            tooltip::Position::Bottom,
        )
        .into(),
        None => graph,
    };
    let mut content = row![
        refs_cell,
        graph_column(graph, graph_width),
        cell(
            message_with_marker(
                summary.wrapping(text::Wrapping::None).into(),
                time_marker(snapshot, index, now),
            ),
            message_width
        ),
    ];
    if columns.author {
        content = content.push(cell(
            muted(&commit.author).wrapping(text::Wrapping::None),
            widths.author,
        ));
    }
    if columns.date {
        content = content.push(cell(
            muted(format::date_time(commit.author_time)).wrapping(text::Wrapping::None),
            fixed_width(ColumnId::Date),
        ));
    }
    if columns.sha {
        content = content.push(cell(
            muted(&commit.id[..commit.id.len().min(7)]).font(iced::Font::MONOSPACE),
            fixed_width(ColumnId::Sha),
        ));
    }

    let row = row_button(
        content,
        selected,
        color,
        Message::CommitSelected(commit.id.clone()),
    );
    let id = commit.id.clone();
    if is_stash {
        crate::ui::context_area::context_area(row, move |position| Message::StashContextMenu {
            id: id.clone(),
            position,
        })
    } else {
        crate::ui::context_area::context_area(row, move |position| Message::CommitContextMenu {
            id: id.clone(),
            position,
        })
    }
}

/// Row `row_index` of the graph is the HEAD commit, whose node gets a
/// halo (finding #65, ADR-065): any commit node (initials, avatar, merge)
/// and the commit of a detached HEAD; never the WIP row or a stash.
pub fn has_halo(snapshot: &crate::snapshot::RepoSnapshot, row_index: usize) -> bool {
    let Some(index) = row_index.checked_sub(usize::from(snapshot.has_wip)) else {
        return false;
    };
    snapshot.commits.get(index).is_some_and(|commit| {
        !snapshot.is_stash(&commit.id) && snapshot.head.target() == Some(commit.id.as_str())
    })
}

/// Inline input for a new branch (GitKraken); an error shows as red border
/// and tooltip.
fn new_branch_input(input: &crate::repo_view::NewBranch) -> Element<'_, Message> {
    let field = iced::widget::text_input("New branch name", &input.name)
        .id(crate::ui::NEW_BRANCH_INPUT)
        .on_input(Message::NewBranchInput)
        .on_submit(Message::NewBranchSubmit)
        .size(12)
        .padding([1, 4])
        .style(theme::inline_input(input.error.is_some()));
    match &input.error {
        Some(error) => tooltip(
            field,
            container(text(error.clone()).size(12))
                .padding([4, 8])
                .style(theme::tooltip),
            tooltip::Position::Bottom,
        )
        .into(),
        None => field.into(),
    }
}

/// What a reference pill shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefLabel {
    /// Branch or tag name ("HEAD" for a detached HEAD).
    pub text: String,
    /// Remotes with a same-named branch on the same commit (combined pill).
    pub remotes: Vec<String>,
    pub kind: LabelKind,
    /// The checked-out branch (or the detached HEAD marker).
    pub head: bool,
    /// Double click on the pill checks this out.
    pub checkout: Option<crate::app::CheckoutTarget>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LabelKind {
    /// Local branch, possibly combined with same-named remote branches.
    Local,
    Remote,
    Tag,
    /// `HEAD` pointing directly at this commit.
    DetachedHead,
}

/// Groups the references of one commit like GitKraken: a local branch and
/// remote branches with the same name share one pill; HEAD comes first.
pub fn ref_labels(refs: &[&Reference], head: &Head, commit: &Commit) -> Vec<RefLabel> {
    let mut labels = Vec::new();
    if let Head::Detached { target } = head {
        if *target == commit.id {
            labels.push(RefLabel {
                text: "HEAD".into(),
                remotes: Vec::new(),
                kind: LabelKind::DetachedHead,
                head: true,
                checkout: None,
            });
        }
    }

    let mut used = vec![false; refs.len()];
    let mut locals: Vec<(usize, &Reference)> = refs
        .iter()
        .enumerate()
        .filter(|(_, r)| r.kind == RefKind::LocalBranch)
        .map(|(i, r)| (i, *r))
        .collect();
    locals.sort_by_key(|(_, r)| !r.is_head);
    for (i, local) in locals {
        used[i] = true;
        let mut remotes = Vec::new();
        for (j, remote) in refs.iter().enumerate() {
            if !used[j] && remote.kind == RefKind::RemoteBranch && remote.local_name() == local.name
            {
                used[j] = true;
                remotes.extend(remote.remote().map(str::to_owned));
            }
        }
        labels.push(RefLabel {
            text: local.name.clone(),
            remotes,
            kind: LabelKind::Local,
            head: local.is_head,
            checkout: Some(crate::app::CheckoutTarget::Local(local.name.clone())),
        });
    }
    for kind in [RefKind::RemoteBranch, RefKind::Tag] {
        for (j, reference) in refs.iter().enumerate() {
            if !used[j] && reference.kind == kind {
                used[j] = true;
                labels.push(RefLabel {
                    text: reference.name.clone(),
                    remotes: Vec::new(),
                    kind: if kind == RefKind::Tag {
                        LabelKind::Tag
                    } else {
                        LabelKind::Remote
                    },
                    head: false,
                    checkout: (kind == RefKind::RemoteBranch)
                        .then(|| crate::app::CheckoutTarget::Remote(reference.name.clone())),
                });
            }
        }
    }
    labels
}

/// First label as pill in lane color id `lane` of its row (finding #64);
/// the rest collapse into "+N". Hovering the cell shows them all
/// ([`overflow_list`]); a click on "+N" pins that list (finding #68).
fn ref_pills<'a>(
    labels: &[RefLabel],
    drag: Option<&crate::repo_view::BranchDrag>,
    lane: u32,
    commit: &str,
) -> Element<'a, Message> {
    let Some(first) = labels.first() else {
        return text("").into();
    };
    let mut pills = row![pill(first, drag, lane)]
        .spacing(PILL_SPACING)
        .align_y(iced::Center);
    if labels.len() > 1 {
        pills = pills.push(
            iced::widget::mouse_area(muted(more_label(labels)).size(MORE_SIZE))
                .on_press(Message::RefOverflow(
                    crate::ref_overflow::OverflowEvent::PinToggled(commit.to_owned()),
                ))
                .interaction(mouse::Interaction::Pointer),
        );
    }
    pills.into()
}

/// "+N" of a row with `labels`.
fn more_label(labels: &[RefLabel]) -> String {
    format!("+{}", labels.len().saturating_sub(1))
}

/// All labels of a row that shows "+N", `None` for a row with at most one
/// label (finding #68): those have no overlay.
pub fn overflow_labels(labels: &[RefLabel]) -> Option<&[RefLabel]> {
    (labels.len() > 1).then_some(labels)
}

/// Content of the hover-expand overlay (finding #68, ADR-067): every
/// label of the row as a full pill (first one included, same order),
/// one below the other, scrolling past
/// [`crate::ui::ref_overflow::MAX_HEIGHT`].
fn overflow_list<'a>(
    labels: &[RefLabel],
    drag: Option<&crate::repo_view::BranchDrag>,
    lane: u32,
) -> Element<'a, Message> {
    let pills = Column::with_children(labels.iter().map(|label| pill(label, drag, lane)))
        .spacing(PILL_SPACING);
    // The thin scrollbar floats over the right padding.
    container(
        scrollable(container(pills).padding(6)).direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(4).scroller_width(4),
        )),
    )
    .style(theme::menu)
    .into()
}

fn pill<'a>(
    label: &RefLabel,
    drag: Option<&crate::repo_view::BranchDrag>,
    lane: u32,
) -> Element<'a, Message> {
    let kind = match label.kind {
        LabelKind::Local => RefKind::LocalBranch,
        LabelKind::Remote => RefKind::RemoteBranch,
        LabelKind::Tag => RefKind::Tag,
        LabelKind::DetachedHead => RefKind::LocalBranch,
    };
    let mut content = row![].spacing(PILL_SPACING).align_y(iced::Center);
    if label.head && label.kind == LabelKind::Local {
        content = content.push(icons::tinted(Icon::Check, PILL_ICON_SIZE, |p| p.text));
    }
    content = content.push(
        text(label.text.clone())
            .size(PILL_TEXT_SIZE)
            .wrapping(text::Wrapping::None),
    );
    if !label.remotes.is_empty() {
        // GitKraken shows a remote icon on combined pills; the names are
        // in the tooltip.
        content = content.push(tooltip(
            icons::tinted(Icon::Cloud, REMOTE_ICON_SIZE, |p| p.text_muted),
            container(text(label.remotes.join(", ")).size(12))
                .padding([4, 8])
                .style(theme::tooltip),
            tooltip::Position::Bottom,
        ));
    }
    let pill = container(content)
        .padding([1.0, PILL_PADDING])
        .clip(true)
        .style(theme::ref_pill(kind, label.head, Some(lane)));
    let pill: Element<'_, Message> = match &label.checkout {
        Some(target) => {
            crate::ui::context_area::double_click_area(pill, Message::Checkout(target.clone()))
        }
        None => pill.into(),
    };
    // Right click on a branch pill opens the branch menu, not the commit
    // menu; branch pills can be dragged onto each other (M4-11).
    let branch = |pill: Element<'a, Message>, name: &str, kind: RefKind| {
        let menu_name = name.to_owned();
        let pill = crate::ui::context_area::context_area(pill, move |position| {
            Message::BranchContextMenu {
                name: menu_name.clone(),
                kind,
                position,
            }
        });
        let highlight = drag.is_some_and(|d| d.targets(name, kind));
        crate::ui::draggable_branch(pill, name, kind, highlight)
    };
    match &label.checkout {
        Some(crate::app::CheckoutTarget::Local(name)) => branch(pill, name, RefKind::LocalBranch),
        Some(crate::app::CheckoutTarget::Remote(name)) => branch(pill, name, RefKind::RemoteBranch),
        _ if label.kind == LabelKind::Tag => {
            let name = label.text.clone();
            crate::ui::context_area::context_area(pill, move |position| {
                Message::BranchContextMenu {
                    name: name.clone(),
                    kind: RefKind::Tag,
                    position,
                }
            })
        }
        _ => pill,
    }
}

/// Graph cell `width` wide; the canvas clips at the cell edge.
fn graph_column(graph: Element<'_, Message>, width: f32) -> Element<'_, Message> {
    // No padding: the canvas spans the column and `lane_x` adds the left
    // padding (kept from M11-04; same pixels either way). Without a right
    // padding the HEAD halo of the last lane fits the cell (finding #65);
    // nothing else is drawn there.
    container(graph)
        .width(width)
        .height(Fill)
        .align_y(alignment::Vertical::Center)
        .clip(true)
        .into()
}

/// Faded label of a deleted branch (M13-04): muted text in a muted
/// outline, no fill; the tooltip names its type and source.
fn flow_pill<'a>(label: String, tip: String) -> Element<'a, Message> {
    tooltip(
        container(
            text(label)
                .size(PILL_TEXT_SIZE)
                .wrapping(text::Wrapping::None)
                .style(theme::text_muted),
        )
        .padding([1.0, PILL_PADDING])
        .clip(true)
        .style(theme::flow_pill),
        container(text(tip).size(12))
            .padding([4, 8])
            .style(theme::tooltip),
        tooltip::Position::Bottom,
    )
    .into()
}

fn cell<'a>(
    content: impl Into<Element<'a, Message>>,
    width: impl Into<Length>,
) -> Element<'a, Message> {
    container(content)
        .width(width)
        .height(Fill)
        .padding([0.0, CELL_PADDING])
        .align_y(alignment::Vertical::Center)
        .clip(true)
        .into()
}

fn row_button<'a>(
    content: iced::widget::Row<'a, Message>,
    selected: bool,
    lane_color: u32,
    on_press: Message,
) -> Element<'a, Message> {
    button(content.padding([0, ROW_PADDING]).height(Fill))
        .on_press(on_press)
        .padding(0)
        .width(Fill)
        .height(ROW_HEIGHT)
        .style(theme::graph_row(selected, lane_color))
        .into()
}

#[derive(Debug, Clone)]
enum Node {
    Wip,
    Merge,
    /// Stash entry: hollow square.
    Stash,
    /// Regular commit: the author's avatar, or initials without one.
    Commit {
        initials: String,
        avatar: Option<iced::widget::image::Handle>,
    },
}

/// Graph slice of one row.
struct GraphCell {
    row: Row,
    /// Position of the row in the graph (dash phase across rows).
    index: usize,
    node: Node,
    /// The commit does not match the search: faint node.
    dimmed: bool,
    /// The HEAD commit: a halo around the node (finding #65); never set
    /// for stash nodes and the WIP row.
    head: bool,
    /// Overflow slot of a narrow Graph column (M15-05).
    overflow: Option<u16>,
}

/// Graph cell; an avatar is an image widget on top of the node, because the
/// canvas does not round images (M5-11).
fn graph_with_avatar<'a>(
    row: Row,
    index: usize,
    node: Node,
    dimmed: bool,
    head: bool,
    overflow: Option<u16>,
) -> Element<'a, Message> {
    let avatar = match &node {
        Node::Commit {
            avatar: Some(handle),
            ..
        } => Some(handle.clone()),
        _ => None,
    };
    let x = lane_x(shown_lane(row.lane, overflow));
    let lane = row.color.0;
    let stash = matches!(node, Node::Stash);
    let cell = graph_cell(row, index, node, dimmed, head, overflow);
    if stash {
        let alpha = if dimmed { 0.3 } else { 1.0 };
        let icon = icons::colored(Icon::Stash, STASH_ICON, move |theme| {
            theme::lane_color(&theme::palette(theme), lane).scale_alpha(alpha)
        });
        return iced::widget::Stack::with_children([
            cell,
            container(icon)
                .padding(iced::Padding::default().left(x - STASH_ICON / 2.0))
                .height(Fill)
                .align_y(alignment::Vertical::Center)
                .into(),
        ])
        .into();
    }
    let Some(handle) = avatar else {
        return cell;
    };
    let size = NODE_RADIUS * 2.0;
    let image = iced::widget::image(handle)
        .width(size)
        .height(size)
        .border_radius(NODE_RADIUS)
        .opacity(if dimmed { 0.3_f32 } else { 1.0 });
    iced::widget::Stack::with_children([
        cell,
        container(image)
            .padding(iced::Padding::default().left(x - NODE_RADIUS))
            .height(Fill)
            .align_y(alignment::Vertical::Center)
            .into(),
    ])
    .into()
}

fn graph_cell<'a>(
    row: Row,
    index: usize,
    node: Node,
    dimmed: bool,
    head: bool,
    overflow: Option<u16>,
) -> Element<'a, Message> {
    // The WIP row and stash nodes never get a halo (finding #65).
    let head = head && !matches!(node, Node::Wip | Node::Stash);
    canvas::Canvas::new(GraphCell {
        row,
        index,
        node,
        dimmed,
        head,
        overflow,
    })
    .width(Fill)
    .height(Fill)
    .into()
}

/// Radius of the ring around an avatar.
const RING_RADIUS: f32 = NODE_RADIUS + 1.0;

/// HEAD halo (finding #65, ADR-065): a ring as wide as the branch lines
/// ([`LINE_WIDTH`], update 28) with this gap between the outer edge of the
/// drawn node and the inner edge of the ring.
pub(crate) const HALO_GAP: f32 = 2.5;

/// Stroke of the HEAD halo in `color`: as wide as the branch lines.
fn halo_stroke(color: Color) -> Stroke<'static> {
    Stroke::default().with_color(color).with_width(LINE_WIDTH)
}

/// Radius of the outer edge of the drawn `node`: the filled circle of an
/// initials node or merge point, the avatar's ring (its middle plus half
/// a line); `None` for nodes without a halo (WIP, stash).
fn node_edge(node: &Node) -> Option<f32> {
    match node {
        Node::Commit {
            avatar: Some(_), ..
        } => Some(RING_RADIUS + LINE_WIDTH / 2.0),
        Node::Commit { avatar: None, .. } => Some(NODE_RADIUS),
        Node::Merge => Some(MERGE_RADIUS),
        Node::Wip | Node::Stash => None,
    }
}

/// Radius (middle of the ring) of the HEAD halo around `node`: the gap
/// and half the line width beyond the node's outer edge; `None` for nodes
/// without one (WIP, stash). Around an avatar it lies outside the
/// avatar's ring: the double ring is intended.
fn halo_radius(node: &Node) -> Option<f32> {
    node_edge(node).map(|edge| edge + HALO_GAP + LINE_WIDTH / 2.0)
}

/// The halo around a node at `node` with `radius` lies inside a cell of
/// `bounds` (never cut off at the cell edge).
fn halo_fits(node: Point, radius: f32, bounds: iced::Size) -> bool {
    let outer = radius + LINE_WIDTH / 2.0;
    node.x - outer >= 0.0
        && node.x + outer <= bounds.width
        && node.y - outer >= 0.0
        && node.y + outer <= bounds.height
}

/// Center of `lane` in the graph canvas (which starts at the column edge).
fn lane_x(lane: u16) -> f32 {
    CELL_PADDING + GRAPH_PADDING + LANE_WIDTH * f32::from(lane) + LANE_WIDTH / 2.0
}

impl canvas::Program<Message> for GraphCell {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let p = theme::palette(theme);
        let mut frame = Frame::new(renderer, bounds.size());
        let height = bounds.height;
        let mid = height / 2.0;
        let node = Point::new(lane_x(shown_lane(self.row.lane, self.overflow)), mid);

        for segment in &self.row.segments {
            let (color, dashed) = match *segment {
                Segment::Through { color, dashed, .. }
                | Segment::IntoNode { color, dashed, .. }
                | Segment::FromNode { color, dashed, .. } => (color, dashed),
            };
            let Some(ops) = segment_ops(
                *segment,
                self.row.lane,
                node,
                line_top(self.index, dashed),
                height,
                self.overflow,
            ) else {
                continue;
            };
            let path = to_path(&ops);
            frame.stroke(&path, line(theme::lane_color(&p, color.0), dashed));
        }

        let color = theme::lane_color(&p, self.row.color.0);
        let color = if self.dimmed {
            color.scale_alpha(0.3)
        } else {
            color
        };
        // The HEAD halo: under the node, over the lines; left out where it
        // would not fit the cell (finding #65).
        if let Some(radius) = halo_radius(&self.node).filter(|_| self.head) {
            if halo_fits(node, radius, bounds.size()) {
                let halo = theme::head_halo_color(&p, self.row.color.0);
                let halo = if self.dimmed {
                    halo.scale_alpha(0.3)
                } else {
                    halo
                };
                frame.stroke(&Path::circle(node, radius), halo_stroke(halo));
            }
        }
        match &self.node {
            Node::Wip => {
                let circle = Path::circle(node, NODE_RADIUS - 2.0);
                frame.fill(&circle, p.bg_graph);
                frame.stroke(&circle, line(color, true));
            }
            Node::Merge => frame.fill(&Path::circle(node, MERGE_RADIUS), color),
            Node::Stash => {
                // Dashed square like GitKraken's; the archive icon lies on
                // top (`graph_with_avatar`), M11-05.
                let square = Path::rectangle(
                    Point::new(node.x - STASH_SIZE / 2.0, node.y - STASH_SIZE / 2.0),
                    iced::Size::new(STASH_SIZE, STASH_SIZE),
                );
                frame.fill(&square, p.bg_graph);
                frame.stroke(&square, line(color, true));
            }
            Node::Commit {
                avatar: Some(_), ..
            } => {
                // The avatar itself is an image on top (`graph_with_avatar`);
                // a ring in the lane color frames it.
                frame.stroke(&Path::circle(node, RING_RADIUS), line(color, false));
            }
            Node::Commit { initials, .. } => {
                frame.fill(&Path::circle(node, NODE_RADIUS), color);
                // Canvas text escapes the cell's clip: a node cut off by a
                // narrow Graph column (M11-02) shows no initials.
                if node.x + NODE_RADIUS > bounds.width {
                    return vec![frame.into_geometry()];
                }
                frame.fill_text(canvas::Text {
                    content: initials.clone(),
                    position: node,
                    color: p.node_text,
                    size: 8.into(),
                    align_x: iced::widget::text::Alignment::Center,
                    align_y: alignment::Vertical::Center,
                    ..canvas::Text::default()
                });
            }
        }

        vec![frame.into_geometry()]
    }
}

/// Path of one edge segment of a row whose node (in `lane`) is drawn at
/// `node`. With an overflow slot (M15-05) lanes from the slot on draw no
/// lines: edges between a visible lane and an overflowing one end at the
/// slot's left border; edges among overflowing lanes are not drawn.
fn segment_ops(
    segment: Segment,
    lane: u16,
    node: Point,
    top: f32,
    height: f32,
    overflow: Option<u16>,
) -> Option<Vec<Op>> {
    let hidden = |l: u16| overflow.is_some_and(|slot| l >= slot);
    let border = overflow.map(|slot| lane_x(slot) - LANE_WIDTH / 2.0);
    let edge = Point::new(border.unwrap_or(node.x), node.y);
    match segment {
        Segment::Through { lane: through, .. } => {
            let x = lane_x(through);
            (!hidden(through)).then(|| {
                vec![
                    Op::Move(Point::new(x, top)),
                    Op::Line(Point::new(x, height + EDGE_OVERLAP)),
                ]
            })
        }
        Segment::IntoNode { from, .. } => match (hidden(from), hidden(lane)) {
            (false, false) => Some(into_node(lane_x(from), top, node)),
            (false, true) => Some(into_node(lane_x(from), top, edge)),
            (true, false) => Some(vec![Op::Move(edge), Op::Line(node)]),
            (true, true) => None,
        },
        Segment::FromNode { to, .. } => match (hidden(lane), hidden(to)) {
            (false, false) => Some(from_node(node, lane_x(to), height)),
            (true, false) => Some(from_node(edge, lane_x(to), height)),
            (false, true) => Some(vec![Op::Move(node), Op::Line(edge)]),
            (true, true) => None,
        },
    }
}

/// Local y where a line entering row `index` from above starts: past the
/// top edge by at least [`EDGE_OVERLAP`]. A dashed line starts where the
/// pattern of the whole graph (from the top of row 0) is at its beginning,
/// so the dashes continue across rows.
fn line_top(index: usize, dashed: bool) -> f32 {
    if !dashed {
        return -EDGE_OVERLAP;
    }
    let period = f64::from(DASH[0] + DASH[1]);
    let phase = (index as f64 * f64::from(ROW_HEIGHT)) % period;
    (-phase - period) as f32
}

/// One step of an edge path (kept as data so the geometry is testable).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Op {
    Move(Point),
    Line(Point),
    /// Rounded corner: quadratic curve through the corner point.
    Corner {
        corner: Point,
        to: Point,
    },
}

fn to_path(ops: &[Op]) -> Path {
    Path::new(|builder| {
        for op in ops {
            match *op {
                Op::Move(point) => builder.move_to(point),
                Op::Line(point) => builder.line_to(point),
                Op::Corner { corner, to } => builder.quadratic_curve_to(corner, to),
            }
        }
    })
}

/// Edge from above in the lane at `x` into `node`: straight down from
/// `top` (past the row edge); in another lane it turns 90° with a rounded
/// corner at the node's height and runs straight into the node.
fn into_node(x: f32, top: f32, node: Point) -> Vec<Op> {
    let mut ops = vec![Op::Move(Point::new(x, top))];
    if (x - node.x).abs() < f32::EPSILON {
        ops.push(Op::Line(node));
        return ops;
    }
    let toward = (node.x - x).signum();
    let radius = corner_radius(x, node);
    ops.push(Op::Line(Point::new(x, node.y - radius)));
    ops.push(Op::Corner {
        corner: Point::new(x, node.y),
        to: Point::new(x + toward * radius, node.y),
    });
    ops.push(Op::Line(node));
    ops
}

/// Edge from `node` to the lane at `x` and down past the bottom edge of a
/// row `height` high: straight in the node's lane, else straight out of the
/// node to the lane and a rounded 90° turn down.
fn from_node(node: Point, x: f32, height: f32) -> Vec<Op> {
    let bottom = Point::new(x, height + EDGE_OVERLAP);
    let mut ops = vec![Op::Move(node)];
    if (x - node.x).abs() < f32::EPSILON {
        ops.push(Op::Line(bottom));
        return ops;
    }
    let toward = (x - node.x).signum();
    let radius = corner_radius(x, node);
    ops.push(Op::Line(Point::new(x - toward * radius, node.y)));
    ops.push(Op::Corner {
        corner: Point::new(x, node.y),
        to: Point::new(x, node.y + radius),
    });
    ops.push(Op::Line(bottom));
    ops
}

/// [`CORNER_RADIUS`], smaller when the lanes are closer than that.
fn corner_radius(x: f32, node: Point) -> f32 {
    CORNER_RADIUS.min((x - node.x).abs())
}

fn line(color: Color, dashed: bool) -> Stroke<'static> {
    let stroke = Stroke::default().with_color(color).with_width(LINE_WIDTH);
    if dashed {
        Stroke {
            line_dash: LineDash {
                segments: &DASH,
                offset: 0,
            },
            ..stroke
        }
    } else {
        stroke
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reference(name: &str, kind: RefKind, is_head: bool) -> Reference {
        Reference {
            name: name.into(),
            kind,
            target: "c".into(),
            is_head,
            upstream: None,
            ahead_behind: None,
        }
    }

    fn commit() -> Commit {
        Commit {
            id: "c".into(),
            parents: Vec::new(),
            summary: String::new(),
            body: String::new(),
            author: String::new(),
            email: String::new(),
            author_time: 0,
            commit_time: 0,
            committer: String::new(),
        }
    }

    fn texts(labels: &[RefLabel]) -> Vec<&str> {
        labels.iter().map(|l| l.text.as_str()).collect()
    }

    fn on_branch() -> Head {
        Head::Branch {
            name: "main".into(),
            target: "c".into(),
        }
    }

    #[test]
    fn local_and_remote_with_same_name_share_a_pill() {
        let refs = [
            reference("origin/main", RefKind::RemoteBranch, false),
            reference("feature", RefKind::LocalBranch, false),
            reference("main", RefKind::LocalBranch, true),
            reference("upstream/main", RefKind::RemoteBranch, false),
            reference("origin/other", RefKind::RemoteBranch, false),
            reference("v1.0", RefKind::Tag, false),
        ];
        let refs: Vec<&Reference> = refs.iter().collect();
        let labels = ref_labels(&refs, &on_branch(), &commit());
        assert_eq!(texts(&labels), ["main", "feature", "origin/other", "v1.0"]);
        assert_eq!(labels[0].remotes, ["origin", "upstream"]);
        assert!(labels[1].remotes.is_empty());
        assert!(labels[0].head);
        assert_eq!(labels[3].kind, LabelKind::Tag);
    }

    /// Finding #68: a row with three labels expands to all three (first
    /// one included, same order); a row with one label has no "+N" and
    /// no overlay.
    #[test]
    fn hidden_labels_expand() {
        let refs = [
            reference("develop", RefKind::LocalBranch, false),
            reference("origin/claude/magical", RefKind::RemoteBranch, false),
            reference("v1.0", RefKind::Tag, false),
        ];
        let refs: Vec<&Reference> = refs.iter().collect();
        let labels = ref_labels(&refs, &on_branch(), &commit());
        let all = overflow_labels(&labels).expect("three labels expand");
        assert_eq!(texts(all), ["develop", "origin/claude/magical", "v1.0"]);
        assert_eq!(more_label(&labels), "+2");
        // The remote keeps its own checkout target in the list.
        assert_eq!(
            all[1].checkout,
            Some(crate::app::CheckoutTarget::Remote(
                "origin/claude/magical".into()
            ))
        );

        let one = ref_labels(&refs[..1], &on_branch(), &commit());
        assert!(overflow_labels(&one).is_none());
        // The cell width has no "+N" either.
        let mut two = one.clone();
        two.extend(ref_labels(&refs[2..], &on_branch(), &commit()));
        assert!(pills_width(&one) < pills_width(&two));
        assert!(overflow_labels(&[]).is_none());
    }

    #[test]
    fn detached_head_marker_comes_first() {
        let refs = [reference("v2", RefKind::Tag, false)];
        let refs: Vec<&Reference> = refs.iter().collect();
        let head = Head::Detached { target: "c".into() };
        let labels = ref_labels(&refs, &head, &commit());
        assert_eq!(texts(&labels), ["HEAD", "v2"]);
        assert_eq!(labels[0].kind, LabelKind::DetachedHead);
    }

    /// M15-05: capacity of a Graph column and the overflow slot.
    #[test]
    fn capacity_and_overflow_slot() {
        // Fits: the optimal width of 5 lanes holds 5.
        assert_eq!(capacity(lanes_width(5)), 5);
        assert_eq!(overflow_slot(lanes_width(5), 5), None);
        assert_eq!(overflow_slot(lanes_width(5) + 30.0, 5), None);
        // One lane short: lanes 0 … 2 as before, lane 3 is the slot.
        assert_eq!(capacity(lanes_width(5) - 1.0), 4);
        assert_eq!(overflow_slot(lanes_width(5) - 1.0, 5), Some(3));
        // Half width.
        let half = lanes_width(10) / 2.0;
        let slot = overflow_slot(half, 10).unwrap();
        assert_eq!(slot, capacity(half) - 1);
        assert!(slot > 0 && slot < 9);
        // Minimum width: one lane, every node in lane 0.
        assert_eq!(capacity(MIN_GRAPH_WIDTH), 1);
        assert_eq!(capacity(0.0), 1);
        assert_eq!(overflow_slot(MIN_GRAPH_WIDTH, 3), Some(0));
        assert_eq!(overflow_slot(MIN_GRAPH_WIDTH, 1), None);
        // Node lanes.
        assert_eq!(shown_lane(2, Some(3)), 2);
        assert_eq!(shown_lane(3, Some(3)), 3);
        assert_eq!(shown_lane(7, Some(3)), 3);
        assert_eq!(shown_lane(7, None), 7);
    }

    /// M15-05: lines of overflowing lanes are left out; edges between a
    /// visible and an overflowing lane end at the slot's left border.
    #[test]
    fn overflow_slot_clips_edges() {
        let color = git_graph::ColorId(0);
        let through = |lane| Segment::Through {
            lane,
            color,
            dashed: false,
        };
        let into = |from| Segment::IntoNode {
            from,
            color,
            dashed: false,
        };
        let out = |to| Segment::FromNode {
            to,
            color,
            dashed: false,
        };
        let slot = Some(2);
        let border = lane_x(2) - LANE_WIDTH / 2.0;
        let ops = |segment, lane: u16| {
            let node = Point::new(lane_x(shown_lane(lane, slot)), 10.0);
            segment_ops(segment, lane, node, -2.0, 20.0, slot)
        };
        let last_x = |ops: Vec<Op>| match ops.last() {
            Some(Op::Line(p) | Op::Move(p) | Op::Corner { to: p, .. }) => p.x,
            None => f32::NAN,
        };
        // Visible lanes as before.
        assert!(ops(through(1), 0).is_some());
        assert_eq!(
            ops(into(1), 0),
            Some(into_node(lane_x(1), -2.0, Point::new(lane_x(0), 10.0)))
        );
        // Overflowing lanes draw no lines.
        assert_eq!(ops(through(2), 0), None);
        assert_eq!(ops(through(5), 0), None);
        assert_eq!(ops(into(4), 3), None);
        assert_eq!(ops(out(2), 6), None);
        // Visible ↔ overflowing: up to the slot's left border.
        assert_eq!(
            ops(into(5), 0),
            Some(vec![
                Op::Move(Point::new(border, 10.0)),
                Op::Line(Point::new(lane_x(0), 10.0))
            ])
        );
        assert_eq!(
            ops(out(4), 1),
            Some(vec![
                Op::Move(Point::new(lane_x(1), 10.0)),
                Op::Line(Point::new(border, 10.0))
            ])
        );
        assert_eq!(last_x(ops(into(0), 4).unwrap()), border);
        let from_overflow = ops(out(1), 4).unwrap();
        assert_eq!(
            from_overflow.first(),
            Some(&Op::Move(Point::new(border, 10.0)))
        );
        // Minimum width: slot 0, no lines at all.
        let min = |segment, lane| {
            segment_ops(
                segment,
                lane,
                Point::new(lane_x(0), 10.0),
                -2.0,
                20.0,
                Some(0),
            )
        };
        for segment in [through(0), through(3), into(0), into(2), out(0), out(1)] {
            assert_eq!(min(segment, 1), None);
            assert_eq!(min(segment, 0), None);
        }
    }

    #[test]
    fn no_refs_no_labels() {
        assert!(ref_labels(&[], &on_branch(), &commit()).is_empty());
    }

    /// The renderer translates each row's mesh to the physical pixel grid
    /// (top left rounded) and clips it to its snapped bounds. A line from
    /// local `top` to `bottom` must cover that clip, plus half a pixel for
    /// anti-aliasing, at every row and scale (M6-23).
    fn covers_snapped_row(top: f32, bottom: f32, scale: f32, scroll: f32, row: usize) -> bool {
        let row_top = (row as f32 * ROW_HEIGHT - scroll) * scale;
        let row_bottom = row_top + ROW_HEIGHT * scale;
        let (clip_top, clip_bottom) = (row_top.round(), row_bottom.round());
        let line_top = clip_top + top * scale;
        let line_bottom = clip_top + bottom * scale;
        line_top <= clip_top - 0.5 && line_bottom >= clip_bottom + 0.5
    }

    #[test]
    fn lines_join_across_rows_at_fractional_scales() {
        // System scale × zoom: 1.25 × 110 % and others.
        let scales = [1.0, 1.1, 1.25, 1.375, 1.5, 1.65, 1.75, 2.25, 0.9];
        let height = ROW_HEIGHT;
        let mut naive_gap = false;
        for scale in scales {
            for scroll in [0.0, 7.3, 1234.56] {
                for row in 0..400 {
                    for dashed in [false, true] {
                        // Through segments and the straight lead-in of a
                        // segment entering a node.
                        let top = line_top(row, dashed);
                        assert!(
                            covers_snapped_row(top, height + EDGE_OVERLAP, scale, scroll, row),
                            "gap at scale {scale}, scroll {scroll}, row {row}"
                        );
                    }
                    naive_gap |= !covers_snapped_row(0.0, height, scale, scroll, row);
                }
            }
        }
        assert!(naive_gap, "lines ending at the row edges leave gaps");
    }

    #[test]
    fn edges_turn_with_rounded_corners() {
        let node = Point::new(lane_x(0), ROW_HEIGHT / 2.0);
        let x = lane_x(2);
        // Joining a node from another lane: down, corner, straight in.
        let ops = into_node(x, -EDGE_OVERLAP, node);
        assert_eq!(
            ops,
            [
                Op::Move(Point::new(x, -EDGE_OVERLAP)),
                Op::Line(Point::new(x, node.y - CORNER_RADIUS)),
                Op::Corner {
                    corner: Point::new(x, node.y),
                    to: Point::new(x - CORNER_RADIUS, node.y),
                },
                Op::Line(node),
            ]
        );
        // Leaving a node to another lane: straight out, corner, down past
        // the bottom edge (M6-23).
        let ops = from_node(node, x, ROW_HEIGHT);
        assert_eq!(
            ops,
            [
                Op::Move(node),
                Op::Line(Point::new(x - CORNER_RADIUS, node.y)),
                Op::Corner {
                    corner: Point::new(x, node.y),
                    to: Point::new(x, node.y + CORNER_RADIUS),
                },
                Op::Line(Point::new(x, ROW_HEIGHT + EDGE_OVERLAP)),
            ]
        );
        // To the left the corner mirrors.
        let right = Point::new(lane_x(3), node.y);
        assert!(matches!(
            from_node(right, lane_x(1), ROW_HEIGHT)[1],
            Op::Line(p) if p.x == lane_x(1) + CORNER_RADIUS
        ));
        // The same lane stays straight.
        assert_eq!(
            from_node(node, node.x, ROW_HEIGHT),
            [
                Op::Move(node),
                Op::Line(Point::new(node.x, ROW_HEIGHT + EDGE_OVERLAP))
            ]
        );
        assert_eq!(into_node(node.x, -9.0, node).len(), 2);
        // The radius fits between lanes and above the node.
        const { assert!(CORNER_RADIUS <= LANE_WIDTH && CORNER_RADIUS < ROW_HEIGHT / 2.0) };
        // Thinner than the 2 px before M7-18.
        const { assert!(LINE_WIDTH < 2.0) };
    }

    #[test]
    fn dashes_continue_across_rows() {
        let period = DASH[0] + DASH[1];
        for row in [0usize, 1, 2, 6, 7, 99, 100_000] {
            let top = line_top(row, true);
            assert!(top <= -EDGE_OVERLAP);
            // The pattern starts at a multiple of the period of the graph.
            let start = row as f64 * f64::from(ROW_HEIGHT) + f64::from(top);
            let rest = start.rem_euclid(f64::from(period));
            assert!(
                rest < 1e-3 || rest > f64::from(period) - 1e-3,
                "row {row}: {rest}"
            );
        }
        assert_eq!(line_top(5, false), -EDGE_OVERLAP);
    }

    #[test]
    fn row_backgrounds_snap_to_pixels() {
        let theme = crate::theme::app_theme(crate::theme::ThemeKind::Dark);
        for selected in [false, true] {
            let style =
                crate::theme::graph_row(selected, 0)(&theme, iced::widget::button::Status::Hovered);
            assert!(style.snap);
        }
    }

    #[test]
    fn visible_range_with_overscan() {
        // 100 px viewport at the top: rows 0..4 visible, plus overscan below.
        assert_eq!(visible_range(0.0, 100.0, 1000), (0, 4 + OVERSCAN));
        // Scrolled to row 50.
        let (first, last) = visible_range(50.0 * ROW_HEIGHT, 300.0, 1000);
        assert_eq!((first, last), (50 - OVERSCAN, 60 + OVERSCAN));
        // Clamped at the end and for tiny lists.
        // Scrolled to the very end: 1000 rows, 600 px viewport.
        assert_eq!(visible_range(29_400.0, 600.0, 1000), (970, 1000));
        assert_eq!(visible_range(0.0, 600.0, 3), (0, 3));
        assert_eq!(visible_range(0.0, 600.0, 0), (0, 0));
        // Offset beyond the content (list shrank after a refresh).
        assert_eq!(visible_range(1e6, 600.0, 5), (5, 5));
    }

    #[test]
    fn reveal_scrolls_only_when_needed() {
        let height = 10.0 * ROW_HEIGHT;
        assert_eq!(reveal_offset(5, 0.0, height), None);
        assert_eq!(reveal_offset(9, 0.0, height), None);
        assert_eq!(reveal_offset(10, 0.0, height), Some(ROW_HEIGHT));
        assert_eq!(reveal_offset(100, 0.0, height), Some(91.0 * ROW_HEIGHT));
        assert_eq!(
            reveal_offset(3, 50.0 * ROW_HEIGHT, height),
            Some(3.0 * ROW_HEIGHT)
        );
    }

    #[test]
    fn shown_columns_follow_the_settings() {
        let mut appearance = crate::settings::Appearance::default();
        let w = ColumnWidths::default();
        let all = Columns::shown(&appearance);
        assert_eq!(
            all,
            Columns {
                author: true,
                date: true,
                sha: true
            }
        );
        let (date, sha) = (fixed_width(ColumnId::Date), fixed_width(ColumnId::Sha));
        assert_eq!(all.sum(&w, 48.0), w.refs + 48.0 + w.author + date + sha);
        appearance.graph_date = false;
        let some = Columns::shown(&appearance);
        assert!(some.author && !some.date && some.sha);
        assert_eq!(some.sum(&w, 48.0), w.refs + 48.0 + w.author + sha);
    }

    #[test]
    fn date_and_sha_widths_fit_their_content() {
        use crate::overlay::{text_width, text_width_in};
        let date = fixed_width(ColumnId::Date);
        let sha = fixed_width(ColumnId::Sha);
        let room = 2.0 * CELL_PADDING;
        // Timestamps with many wide digits (local time: any hour fits).
        for time in [965_722_080_i64, 946_684_740, 1_234_567_890, 0] {
            let text = format::date_time(time);
            assert!(date >= text_width(&text, TEXT_SIZE) + room, "{text}");
        }
        assert!(date >= text_width("2000-08-08 08:08", TEXT_SIZE) + room);
        assert!(date >= text_width("1999-12-31 23:59", TEXT_SIZE) + room);
        assert!(sha >= text_width_in("abcdef0", TEXT_SIZE, iced::Font::MONOSPACE) + room);
        assert!(date >= text_width("DATE", HEADER_SIZE) + room);
        assert!(sha >= text_width("SHA", HEADER_SIZE) + room);
        // Constant: no stored width, independent of rows and scrolling.
        assert_eq!(fixed_width(ColumnId::Date), date);
        assert_eq!(fixed_width(ColumnId::Author), 0.0);
        let mut app = crate::app::tests::graph_app();
        for offset in [0.0, 5000.0] {
            let view = app.tabs[0].view_mut().unwrap();
            view.scroll.offset = offset;
            let view = app.tabs[0].view().unwrap();
            assert_eq!(optimal_column_width(view, ColumnId::Date, 1200.0), date);
            assert_eq!(optimal_column_width(view, ColumnId::Sha, 1200.0), sha);
        }
    }

    #[test]
    fn the_last_lane_fits_its_column() {
        let size = |width| iced::Size::new(width, ROW_HEIGHT);
        for lanes in [1_u16, 2, 5, 12] {
            // The canvas spans the column (finding #65).
            let content = lanes_width(lanes);
            let last = lane_x(lanes - 1) + NODE_RADIUS;
            assert!(last <= content, "{lanes}: {last} > {content}");
            // The HEAD halo of the last lane fits too, around every node.
            let node = Point::new(lane_x(lanes - 1), ROW_HEIGHT / 2.0);
            for kind in halo_nodes() {
                let radius = halo_radius(&kind).unwrap();
                assert!(halo_fits(node, radius, size(content)), "{lanes}");
            }
        }
        // In a narrow column the overflow slot's halo fits as well.
        for width in [MIN_GRAPH_WIDTH, 50.0, 77.7, 120.0] {
            let slot = overflow_slot(width, 12).unwrap();
            let node = Point::new(lane_x(slot), ROW_HEIGHT / 2.0);
            for kind in halo_nodes() {
                let radius = halo_radius(&kind).unwrap();
                assert!(halo_fits(node, radius, size(width)), "{width}");
            }
        }
    }

    /// The nodes with a HEAD halo: initials, avatar, merge point.
    fn halo_nodes() -> [Node; 3] {
        [
            Node::Commit {
                initials: "AB".into(),
                avatar: None,
            },
            Node::Commit {
                initials: "AB".into(),
                avatar: Some(iced::widget::image::Handle::from_bytes(Vec::new())),
            },
            Node::Merge,
        ]
    }

    /// Finding #65 (update 28): the halo is exactly as wide as the branch
    /// lines; its radii (middle of the ring) lie the 2.5 px gap and half a
    /// line beyond the node's outer edge; WIP and stash nodes have none;
    /// every ring stays inside half the 30 px row.
    #[test]
    fn halo_radii_and_nodes() {
        assert_eq!(halo_stroke(Color::WHITE).width, LINE_WIDTH);
        assert_eq!(
            halo_stroke(Color::WHITE).width,
            line(Color::WHITE, false).width
        );
        const { assert!(LINE_WIDTH < 2.0) };
        let half = LINE_WIDTH / 2.0;
        let [initials, avatar, merge] = halo_nodes();
        // 9 + 2.5 + 0.75 = 12.25
        assert_eq!(halo_radius(&initials), Some(NODE_RADIUS + HALO_GAP + half));
        assert_eq!(halo_radius(&initials), Some(12.25));
        // Avatar ring 10 + 0.75 = 10.75 outer edge; + 2.5 + 0.75 = 14
        assert_eq!(
            halo_radius(&avatar),
            Some(RING_RADIUS + half + HALO_GAP + half)
        );
        assert_eq!(halo_radius(&avatar), Some(14.0));
        // 4.5 + 2.5 + 0.75 = 7.75
        assert_eq!(halo_radius(&merge), Some(MERGE_RADIUS + HALO_GAP + half));
        assert_eq!(halo_radius(&merge), Some(7.75));
        assert_eq!(halo_radius(&Node::Wip), None);
        assert_eq!(halo_radius(&Node::Stash), None);
        // The gap between the avatar ring and the halo is the gap.
        let avatar_outer = RING_RADIUS + half;
        let halo_inner = halo_radius(&avatar).unwrap() - half;
        assert!((halo_inner - avatar_outer - HALO_GAP).abs() < 1e-6);
        // Every ring's outer edge stays below half the row height.
        for kind in halo_nodes() {
            let outer = halo_radius(&kind).unwrap() + half;
            assert!(outer < ROW_HEIGHT / 2.0, "{outer}");
        }
        let row = iced::Size::new(200.0, ROW_HEIGHT);
        let r = halo_radius(&avatar).unwrap();
        assert!(halo_fits(Point::new(lane_x(0), ROW_HEIGHT / 2.0), r, row));
        // Cut off at the right edge: left out.
        assert!(!halo_fits(Point::new(195.0, ROW_HEIGHT / 2.0), r, row));
    }

    /// Finding #65: only the HEAD commit's row has a halo: a merge as
    /// HEAD and the commit of a detached HEAD too; never the WIP row, a
    /// stash or other commits.
    #[test]
    fn only_the_head_commit_has_a_halo() {
        let app = crate::app::tests::graph_app();
        let snapshot = &app.tabs[0].view().unwrap().snapshot;
        assert!(snapshot.has_wip);
        let rows = snapshot.layout.len();
        let with_halo: Vec<usize> = (0..rows).filter(|r| has_halo(snapshot, *r)).collect();
        // Row 0 is WIP, row 1 the merge "m" that HEAD (main) points at.
        assert_eq!(with_halo, vec![1]);
        assert_eq!(snapshot.commits[0].id, "m");
        assert!(snapshot.commits[0].parents.len() > 1);
        let stash = snapshot
            .commits
            .iter()
            .position(|c| snapshot.is_stash(&c.id))
            .expect("a stash row");
        assert!(!has_halo(snapshot, stash + 1));

        // A detached HEAD on a single-parent commit; a stash never, even
        // as HEAD's target.
        let mut detached = (**snapshot).clone();
        detached.head = git_core::Head::Detached { target: "f".into() };
        let f = detached.commits.iter().position(|c| c.id == "f").unwrap();
        assert_eq!(
            (0..rows)
                .filter(|r| has_halo(&detached, *r))
                .collect::<Vec<_>>(),
            vec![f + 1]
        );
        detached.head = git_core::Head::Detached { target: "s".into() };
        assert!((0..rows).all(|r| !has_halo(&detached, r)));
        // Without a WIP row the HEAD commit is row 0.
        let mut clean = (**snapshot).clone();
        clean.has_wip = false;
        assert!(has_halo(&clean, 0));
    }

    #[test]
    fn graph_width_is_clamped() {
        assert_eq!(graph_width(0), graph_width(2));
        assert!(graph_width(5) > graph_width(2));
        assert_eq!(graph_width(40), graph_width(12));
    }
}
