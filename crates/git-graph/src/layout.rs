//! Lane layout: per-row graph geometry (see `docs/ARCHITECTURE.md` → "Graph layout").
//!
//! Wide histories keep hundreds of lanes open, so storing a `Through`
//! segment per lane and row would grow with rows × lanes. The layout
//! therefore stores vertical runs ([`Span`]) and the curve segments per row,
//! and rebuilds full [`Row`]s on demand.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

use crate::{check_ids, Error, GraphCommit, Id};

/// Color of a lane. Assigned sequentially; the UI maps it onto its palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ColorId(pub u32);

/// Virtual "work in progress" row drawn above all commits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wip {
    /// Commit HEAD points to; `None` in a repository without commits.
    pub head: Option<Id>,
}

/// Rows between two checkpoints of the span index.
const BUCKET: usize = 64;

/// Geometry of all rows: the WIP row first (if requested), then one row per
/// commit in the given order. Use [`Layout::row`] to get a row's segments.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Layout {
    /// Node lane, node color and width per row.
    nodes: Vec<(u16, ColorId, u16)>,
    /// `IntoNode` and `FromNode` segments of all rows, row by row.
    curves: Vec<Segment>,
    /// `curves[curve_start[r]..curve_start[r + 1]]` belong to row `r`.
    curve_start: Vec<u32>,
    /// Vertical runs of `Through` segments, sorted by first row.
    spans: Vec<Span>,
    /// Spans covering row `b * BUCKET`, for every bucket `b`.
    checkpoints: Vec<Vec<u32>>,
    /// Maximum [`Row::width`] over all rows.
    pub max_width: u16,
}

/// `Through` segments of one lane in rows `start..end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Span {
    start: u32,
    end: u32,
    lane: u16,
    color: ColorId,
    dashed: bool,
}

impl Layout {
    /// Number of rows.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Lane of the node in row `index` (cheaper than building the row).
    pub fn node_lane(&self, index: usize) -> Option<u16> {
        self.nodes.get(index).map(|n| n.0)
    }

    /// Geometry of row `index`.
    pub fn row(&self, index: usize) -> Option<Row> {
        let &(lane, color, width) = self.nodes.get(index)?;
        let curves =
            &self.curves[self.curve_start[index] as usize..self.curve_start[index + 1] as usize];

        let mut segments: Vec<Segment> = self
            .spans_at(index)
            .map(|span| Segment::Through {
                lane: span.lane,
                color: span.color,
                dashed: span.dashed,
            })
            .chain(
                curves
                    .iter()
                    .copied()
                    .filter(|s| matches!(s, Segment::IntoNode { .. })),
            )
            .collect();
        // Every lane appears at most once in the upper half.
        segments.sort_unstable_by_key(|s| s.lane());
        segments.extend(
            curves
                .iter()
                .copied()
                .filter(|s| matches!(s, Segment::FromNode { .. })),
        );
        Some(Row {
            lane,
            color,
            segments,
            width,
        })
    }

    /// All rows in order (built on demand).
    pub fn rows(&self) -> impl Iterator<Item = Row> + '_ {
        (0..self.len()).filter_map(|r| self.row(r))
    }

    /// Spans with `start <= row < end`.
    fn spans_at(&self, row: usize) -> impl Iterator<Item = &Span> {
        let bucket = row / BUCKET;
        let base = (bucket * BUCKET) as u32;
        let row = row as u32;
        let from_checkpoint = self
            .checkpoints
            .get(bucket)
            .into_iter()
            .flatten()
            .filter_map(|&i| self.spans.get(i as usize));
        // Spans starting after the checkpoint row, up to `row`.
        let lo = self.spans.partition_point(|s| s.start <= base);
        let hi = self.spans.partition_point(|s| s.start <= row);
        from_checkpoint
            .chain(self.spans[lo..hi.max(lo)].iter())
            .filter(move |s| s.start <= row && row < s.end)
    }
}

/// Geometry of one row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Lane of the node.
    pub lane: u16,
    /// Color of the node.
    pub color: ColorId,
    /// Upper-half segments (`Through`, `IntoNode`) in lane order, then
    /// lower-half segments (`FromNode`) in parent order.
    pub segments: Vec<Segment>,
    /// Number of lanes this row touches (highest used lane + 1).
    pub width: u16,
}

/// A line inside one row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Segment {
    /// Vertical line over the full row height.
    Through {
        lane: u16,
        color: ColorId,
        dashed: bool,
    },
    /// From the top of lane `from` to the node.
    IntoNode {
        from: u16,
        color: ColorId,
        dashed: bool,
    },
    /// From the node to the bottom of lane `to`.
    FromNode {
        to: u16,
        color: ColorId,
        dashed: bool,
    },
}

impl Segment {
    /// The lane of this segment away from the node: its own lane for
    /// `Through`, the start lane for `IntoNode`, the end lane for `FromNode`.
    pub fn lane(self) -> u16 {
        match self {
            Self::Through { lane, .. } => lane,
            Self::IntoNode { from, .. } => from,
            Self::FromNode { to, .. } => to,
        }
    }
}

/// Id of the WIP row. Never a real commit: [`check_ids`] limits ids to `u32::MAX - 1`,
/// and no lane can wait for it because the WIP row comes first.
const WIP_ID: Id = Id(u32::MAX);

/// Computes the lane layout for `commits` shown in `order`.
///
/// `order` must contain every commit exactly once and should be topological
/// (as returned by [`crate::topo_order`]); edges to parents shown above their
/// child stay open to the bottom.
pub fn layout(commits: &[GraphCommit], order: &[Id], wip: Option<Wip>) -> Result<Layout, Error> {
    layout_with(
        commits,
        order,
        &LayoutOptions {
            wip,
            ..LayoutOptions::default()
        },
    )
}

/// Optional inputs of [`layout_with`].
#[derive(Debug, Clone, Default)]
pub struct LayoutOptions<'a> {
    /// Virtual WIP row above all commits.
    pub wip: Option<Wip>,
    /// Commits whose edges to their parents are drawn dashed (e.g. stashes).
    pub dashed: &'a [Id],
    /// Lane groups, e.g. for a Git flow layout.
    pub hints: Option<LaneHints<'a>>,
    /// Reorders the lanes inside each group so that fewer edges cross open
    /// lanes: lanes that stay open longer go further out, short branches
    /// take the inner lanes. The result never has more [`crossings`] than
    /// the default allocation; every lane keeps its column for its whole
    /// life, group ranges and colors stay the same.
    pub avoid_crossings: bool,
}

/// Lane group and color of one commit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LaneHint {
    /// Groups are placed from left to right in index order.
    pub group: u16,
    /// Color of lanes started for this commit.
    pub color: ColorId,
}

/// Assigns commits to ordered lane groups (e.g. Git flow: master, hotfix,
/// release, develop, feature). Every group reserves a lane range as wide as
/// it needs at most anywhere in the history, so groups keep their columns.
/// Commits without a hint form an implicit last group. Inside a group the
/// default allocation applies.
#[derive(Debug, Clone, Copy)]
pub struct LaneHints<'a> {
    /// Hint per commit, indexed by [`Id`]; missing entries mean no hint.
    pub commits: &'a [Option<LaneHint>],
}

/// Like [`layout`], with additional options.
pub fn layout_with(
    commits: &[GraphCommit],
    order: &[Id],
    options: &LayoutOptions<'_>,
) -> Result<Layout, Error> {
    check_ids(commits)?;
    if order.len() != commits.len() {
        return Err(Error::InvalidOrder);
    }
    let mut seen = vec![false; commits.len()];
    for id in order {
        match seen.get_mut(id.index()) {
            Some(seen) if !*seen => *seen = true,
            _ => return Err(Error::InvalidOrder),
        }
    }
    let rows = order.len() + usize::from(options.wip.is_some());
    if u32::try_from(rows).is_err() {
        return Err(Error::TooManyCommits(rows));
    }

    let hints = options.hints.map_or(&[][..], |h| h.commits);
    let groups = hints
        .iter()
        .flatten()
        .map(|h| usize::from(h.group) + 1)
        .max()
        .unwrap_or(0)
        + 1;
    let log = options.avoid_crossings;
    let mut draft = if groups == 1 {
        run(commits, order, options, hints, vec![0], log)?
    } else {
        // Allocation inside a group never depends on where the group starts:
        // the first pass grows the group ranges as needed, the second lays out
        // with the final ranges so every group keeps its columns.
        let first = run(commits, order, options, hints, vec![0; groups], false)?;
        run(commits, order, options, hints, first.starts, log)?
    };
    if let Some(chains) = draft.chains.take() {
        avoid_crossings(&mut draft, &chains)?;
    }
    Ok(finish(draft.out, draft.spans))
}

/// Moves the lanes of `draft` to the columns chosen by [`reorder`] if that
/// strictly reduces the [`crossings`]; the reordering is a heuristic, so the
/// default allocation stays otherwise.
fn avoid_crossings(draft: &mut Draft, chains: &Chains) -> Result<(), Error> {
    if chains.nodes.len() != draft.out.nodes.len()
        || chains.curves.len() != draft.out.curves.len()
        || chains.spans.len() != draft.spans.len()
    {
        return Ok(());
    }
    let plain: Vec<u16> = chains.chains.iter().map(|c| c.lane).collect();
    let mut by_end: Vec<u32> = (0..chains.chains.len() as u32).collect();
    by_end.sort_unstable_by_key(|&c| chains.chains[c as usize].end);
    let groups = chains.groups(&draft.starts);
    let sections = chains.sections(&groups, draft.starts.len());
    let before = chains.crossings(
        &draft.out,
        &plain,
        &by_end,
        &groups,
        &sections,
        &draft.starts,
    );
    if before.iter().all(|&c| c == 0) {
        return Ok(());
    }
    let Some(reordered) = reorder(chains, &groups, &draft.starts) else {
        return Ok(());
    };
    // Sections never share a row inside their group, so each keeps the new
    // lanes only where they have strictly fewer crossings (the crossings
    // over lanes of other groups do not depend on the order inside a group).
    let after = chains.crossings(
        &draft.out,
        &reordered,
        &by_end,
        &groups,
        &sections,
        &draft.starts,
    );
    let lanes: Vec<u16> = (0..plain.len())
        .map(|c| {
            let s = sections.ids[c] as usize;
            if after[s] < before[s] {
                reordered[c]
            } else {
                plain[c]
            }
        })
        .collect();
    if lanes == plain {
        return Ok(());
    }

    let lane = |chain: u32| lanes.get(chain as usize).copied().unwrap_or(0);
    for (node, &chain) in draft.out.nodes.iter_mut().zip(&chains.nodes) {
        node.0 = lane(chain);
    }
    for (segment, &chain) in draft.out.curves.iter_mut().zip(&chains.curves) {
        match segment {
            Segment::IntoNode { from, .. } => *from = lane(chain),
            Segment::FromNode { to, .. } => *to = lane(chain),
            Segment::Through { lane: own, .. } => *own = lane(chain),
        }
    }
    for (span, &chain) in draft.spans.iter_mut().zip(&chains.spans) {
        span.lane = lane(chain);
    }
    // Width: highest lane of the chains touching each row.
    let top = lanes.iter().copied().max().unwrap_or(0);
    let mut open = vec![0u32; usize::from(top) + 1];
    let mut highest = 0usize;
    let (mut next, mut done) = (0, 0);
    for (row, node) in draft.out.nodes.iter_mut().enumerate() {
        while let Some(&c) = by_end.get(done) {
            let chain = &chains.chains[c as usize];
            if (chain.end / 2) as usize >= row {
                break;
            }
            open[usize::from(lane(c))] -= 1;
            done += 1;
        }
        while let Some(chain) = chains.chains.get(next) {
            if (chain.start / 2) as usize > row {
                break;
            }
            let l = usize::from(lane(next as u32));
            open[l] += 1;
            highest = highest.max(l);
            next += 1;
        }
        while highest > 0 && open[highest] == 0 {
            highest -= 1;
        }
        node.2 = u16::try_from(highest + 1).map_err(|_| Error::TooManyLanes)?;
    }
    Ok(())
}

/// Result of one layout pass before the span index is built.
struct Draft {
    out: Layout,
    /// Finished `Through` runs in the order they were closed.
    spans: Vec<Span>,
    /// First lane of every group after the pass.
    starts: Vec<usize>,
    /// Lane lifetimes, if requested.
    chains: Option<Chains>,
}

/// One layout pass with groups starting at `starts`; also returns the group
/// starts after the pass (ranges grow when a group needs more lanes) and,
/// with `log`, the lifetime of every lane.
fn run(
    commits: &[GraphCommit],
    order: &[Id],
    options: &LayoutOptions<'_>,
    hints: &[Option<LaneHint>],
    starts: Vec<usize>,
    log: bool,
) -> Result<Draft, Error> {
    let wip = options.wip;
    let rows = order.len() + usize::from(wip.is_some());
    let mut lanes = Lanes {
        slots: Vec::new(),
        starts,
        hints,
        next_color: 0,
        spans: Vec::new(),
        chains: log.then(Chains::default),
    };
    let mut out = Layout {
        nodes: Vec::with_capacity(rows),
        curve_start: Vec::with_capacity(rows + 1),
        ..Layout::default()
    };
    out.curve_start.push(0);
    if let Some(wip) = wip {
        let head: Vec<Id> = wip.head.into_iter().collect();
        // The WIP row belongs to HEAD's group.
        let group = wip.head.unwrap_or(WIP_ID);
        lanes.row(&mut out, WIP_ID, group, &head, true)?;
    }
    let mut dashed = vec![false; commits.len()];
    for id in options.dashed {
        if let Some(flag) = dashed.get_mut(id.index()) {
            *flag = true;
        }
    }
    for id in order {
        lanes.row(
            &mut out,
            *id,
            *id,
            &commits[id.index()].parents,
            dashed[id.index()],
        )?;
    }
    // Lanes still open run to the bottom.
    let end = out.nodes.len() as u32;
    for (lane, slot) in lanes.slots.iter().enumerate() {
        if let Some(slot) = slot {
            lanes.spans.push(slot.span(lane_u16(lane)?, end));
            if let Some(chains) = &mut lanes.chains {
                chains.spans.push(slot.chain);
                chains.end(slot.chain, 2 * end);
            }
        }
    }
    Ok(Draft {
        out,
        spans: lanes.spans,
        starts: lanes.starts,
        chains: lanes.chains,
    })
}

/// Builds the span index of `out` from the finished `spans`.
fn finish(mut out: Layout, mut spans: Vec<Span>) -> Layout {
    let rows = out.nodes.len();
    spans.retain(|s| s.start < s.end);
    spans.sort_unstable_by_key(|s| (s.start, s.lane));
    out.checkpoints = vec![Vec::new(); rows.div_ceil(BUCKET)];
    for (i, span) in spans.iter().enumerate() {
        let first = (span.start as usize).div_ceil(BUCKET);
        let last = (span.end as usize - 1) / BUCKET;
        for bucket in first..=last {
            if let Some(list) = out.checkpoints.get_mut(bucket) {
                list.push(i as u32);
            }
        }
    }
    out.spans = spans;
    out.max_width = out.nodes.iter().map(|n| n.2).max().unwrap_or(0);
    out
}

/// Number of places where a curve into or out of a node crosses a lane that
/// passes through the row: every `IntoNode` or `FromNode` segment counts once
/// for every `Through` lane strictly between its two ends.
pub fn crossings(layout: &Layout) -> usize {
    let mut through = Fenwick::new(usize::from(layout.max_width));
    let mut ends: BinaryHeap<Reverse<(u32, u16)>> = BinaryHeap::new();
    let mut next = 0;
    let mut total = 0;
    for (row, &(node, _, _)) in layout.nodes.iter().enumerate() {
        let row = row as u32;
        while let Some(&Reverse((end, lane))) = ends.peek() {
            if end > row {
                break;
            }
            ends.pop();
            through.add(lane, -1);
        }
        while let Some(span) = layout.spans.get(next).filter(|s| s.start <= row) {
            if span.end > row {
                through.add(span.lane, 1);
                ends.push(Reverse((span.end, span.lane)));
            }
            next += 1;
        }
        let first = layout.curve_start[row as usize] as usize;
        let last = layout.curve_start[row as usize + 1] as usize;
        for segment in &layout.curves[first..last] {
            let lane = segment.lane();
            let (low, high) = (lane.min(node), lane.max(node));
            if high > low + 1 {
                total += through.sum(usize::from(low) + 1, usize::from(high));
            }
        }
    }
    total
}

/// Counts per lane with prefix sums (Fenwick tree).
struct Fenwick(Vec<i64>);

impl Fenwick {
    fn new(lanes: usize) -> Self {
        Self(vec![0; lanes + 1])
    }

    fn add(&mut self, lane: u16, delta: i64) {
        let mut i = usize::from(lane) + 1;
        while let Some(value) = self.0.get_mut(i) {
            *value += delta;
            i += i & i.wrapping_neg();
        }
    }

    /// Sum of lanes `0..lane`.
    fn prefix(&self, lane: usize) -> i64 {
        let mut i = lane.min(self.0.len() - 1);
        let mut sum = 0;
        while i > 0 {
            sum += self.0[i];
            i -= i & i.wrapping_neg();
        }
        sum
    }

    /// Sum of lanes `from..to`.
    fn sum(&self, from: usize, to: usize) -> usize {
        if to <= from {
            return 0;
        }
        usize::try_from(self.prefix(to) - self.prefix(from)).unwrap_or(0)
    }
}

/// Assigns new lanes to the chains so that fewer curves cross
/// open lanes, without changing which edges share a lane. Inside every
/// group, each chain is placed next to the chain it forks from (its
/// anchor); among the chains of one anchor, the ones that stay open shorter
/// take the inner lanes. Every chain takes the lowest lane of its group
/// that is free for its whole life. A group with a fixed range that would
/// need more lanes keeps the default allocation. Returns the lane of every
/// chain, or `None` if nothing changes.
fn reorder(chains: &Chains, group: &[usize], starts: &[usize]) -> Option<Vec<u16>> {
    let list = &chains.chains;
    let count = list.len();
    // Chain ids grow with the opening row, so anchors always come first.
    let anchor: Vec<Option<usize>> = list
        .iter()
        .enumerate()
        .map(|(i, c)| {
            [c.closed_by, c.opened_by]
                .into_iter()
                .flatten()
                .map(|a| a as usize)
                .find(|&a| a < i && group[a] == group[i])
        })
        .collect();
    // Last half row of every chain and everything anchored on it.
    let mut reach: Vec<u32> = list.iter().map(|c| c.end).collect();
    for i in (0..count).rev() {
        if let Some(a) = anchor[i] {
            reach[a] = reach[a].max(reach[i]);
        }
    }
    let extent = |i: usize| reach[i].saturating_sub(list[i].start);

    // Children per anchor (compressed rows), shortest first.
    let mut first_child = vec![0usize; count + 1];
    for a in anchor.iter().flatten() {
        first_child[a + 1] += 1;
    }
    for i in 0..count {
        first_child[i + 1] += first_child[i];
    }
    let mut children = vec![0usize; first_child[count]];
    let mut fill = first_child.clone();
    for (i, a) in anchor.iter().enumerate() {
        if let Some(a) = a {
            children[fill[*a]] = i;
            fill[*a] += 1;
        }
    }
    for a in 0..count {
        children[first_child[a]..first_child[a + 1]].sort_unstable_by_key(|&c| (extent(c), c));
    }

    // Roots per group: lanes without any edge to another lane first (the
    // trunk, in the default order), then the others shortest first.
    let mut roots: Vec<usize> = (0..count).filter(|&i| anchor[i].is_none()).collect();
    roots.sort_unstable_by_key(|&i| {
        let c = &list[i];
        let linked = c.opened_by.is_some() || c.closed_by.is_some();
        (group[i], linked, if linked { extent(i) } else { 0 }, i)
    });

    let mut lane_of: Vec<u16> = list.iter().map(|c| c.lane).collect();
    let mut occupied: Vec<BTreeMap<u32, u32>> = Vec::new();
    let mut stack = Vec::new();
    let mut placed = Vec::new();
    let mut changed = false;
    let mut root = 0;
    while root < roots.len() {
        let g = group[roots[root]];
        let low = starts[g];
        let high = starts.get(g + 1).copied().unwrap_or(usize::from(u16::MAX));
        let mut fits = true;
        placed.clear();
        while let Some(&r) = roots.get(root).filter(|&&r| group[r] == g) {
            root += 1;
            stack.push(r);
            // Depth first: a chain, then its children shortest first.
            while let Some(i) = stack.pop() {
                stack.extend(children[first_child[i]..first_child[i + 1]].iter().rev());
                if !fits {
                    continue;
                }
                let c = &list[i];
                let lane = (low..high).find(|&lane| {
                    occupied.get(lane).is_none_or(|taken| {
                        taken
                            .range(..=c.end)
                            .next_back()
                            .is_none_or(|(_, &end)| end < c.start)
                    })
                });
                let Some(lane) = lane else {
                    fits = false;
                    continue;
                };
                if lane >= occupied.len() {
                    occupied.resize_with(lane + 1, BTreeMap::new);
                }
                occupied[lane].insert(c.start, c.end);
                placed.push((i, lane as u16));
            }
        }
        if fits {
            for &(i, lane) in &placed {
                changed |= lane_of[i] != lane;
                lane_of[i] = lane;
            }
        }
    }
    changed.then_some(lane_of)
}

#[derive(Debug, Clone, Copy)]
struct Slot {
    waiting_for: Id,
    color: ColorId,
    dashed: bool,
    /// First row in which this lane is drawn as `Through`.
    since: u32,
    /// Index into [`Chains::chains`]; 0 when no chains are recorded.
    chain: u32,
}

impl Slot {
    fn span(&self, lane: u16, end: u32) -> Span {
        Span {
            start: self.since,
            end,
            lane,
            color: self.color,
            dashed: self.dashed,
        }
    }
}

/// Lifetime of one lane: from the row where it opens to the row where its
/// last edge ends, always in the same column (ADR-010).
#[derive(Debug, Clone, Copy)]
struct Chain {
    /// Lane in the default allocation.
    lane: u16,
    /// First and last occupied half row (`2 * row` upper, `2 * row + 1`
    /// lower half); a node occupies both halves of its row.
    start: u32,
    end: u32,
    /// Chain of the node the lane opens from (a merge), if any.
    opened_by: Option<u32>,
    /// Chain of the node the lane ends in (a fork point), if any.
    closed_by: Option<u32>,
}

/// Lane lifetimes of one pass and the chain of every recorded element.
#[derive(Debug, Default)]
struct Chains {
    chains: Vec<Chain>,
    /// Chain of the node, per row.
    nodes: Vec<u32>,
    /// Chain at the lane end of every curve (`from` or `to`).
    curves: Vec<u32>,
    /// Chain of every finished span, parallel to [`Lanes::spans`].
    spans: Vec<u32>,
    /// Lanes ending in the current node, collected per row.
    closing: Vec<(usize, u32)>,
}

impl Chains {
    fn open(&mut self, lane: usize, start: u32, opened_by: Option<u32>) -> u32 {
        let id = self.chains.len() as u32;
        self.chains.push(Chain {
            lane: u16::try_from(lane).unwrap_or(u16::MAX),
            start,
            end: start,
            opened_by,
            closed_by: None,
        });
        id
    }

    fn end(&mut self, chain: u32, end: u32) {
        if let Some(chain) = self.chains.get_mut(chain as usize) {
            chain.end = end;
        }
    }

    /// Group of every chain (by its lane in the default allocation).
    fn groups(&self, starts: &[usize]) -> Vec<usize> {
        self.chains
            .iter()
            .map(|c| {
                starts
                    .partition_point(|&s| s <= usize::from(c.lane))
                    .saturating_sub(1)
            })
            .collect()
    }

    /// Splits every group into sections: chains that overlap in time,
    /// directly or through other chains of the group. Sections of one
    /// group never share a half row.
    fn sections(&self, groups: &[usize], group_count: usize) -> Sections {
        let mut open: Vec<Option<(u32, u32)>> = vec![None; group_count];
        let mut ids = Vec::with_capacity(self.chains.len());
        let mut count = 0;
        // Chains come in the order they open.
        for (chain, &group) in self.chains.iter().zip(groups) {
            let id = match open.get(group).copied().flatten() {
                Some((end, id)) if chain.start <= end => {
                    open[group] = Some((end.max(chain.end), id));
                    id
                }
                _ => {
                    let id = count;
                    count += 1;
                    if let Some(slot) = open.get_mut(group) {
                        *slot = Some((chain.end, id));
                    }
                    id
                }
            };
            ids.push(id);
        }
        Sections { ids, count }
    }

    /// [`crossings`] of `out` with every chain in `lanes[chain]`, per
    /// section of the crossed lane; `by_end` lists the chains by their last
    /// half row. The sum is the layout's [`crossings`].
    fn crossings(
        &self,
        out: &Layout,
        lanes: &[u16],
        by_end: &[u32],
        groups: &[usize],
        sections: &Sections,
        starts: &[usize],
    ) -> Vec<usize> {
        let lane = |chain: u32| lanes.get(chain as usize).copied().unwrap_or(0);
        let top = lanes.iter().copied().max().unwrap_or(0);
        let mut through = Fenwick::new(usize::from(top) + 1);
        // All chains passing a row in one group belong to one section: the
        // one of the chain that started last.
        let mut active = vec![0u32; starts.len()];
        let mut counts = vec![0usize; sections.count as usize];
        let (mut next, mut done) = (0, 0);
        for (row, &node) in self.nodes.iter().enumerate() {
            // A chain passes through row r if it occupies both of its halves.
            let row = row as u32;
            while let Some(&c) = by_end.get(done) {
                let chain = &self.chains[c as usize];
                if chain.end.div_ceil(2) > row {
                    break;
                }
                if chain.start.div_ceil(2) < chain.end.div_ceil(2) {
                    through.add(lane(c), -1);
                }
                done += 1;
            }
            while let Some(chain) = self.chains.get(next) {
                if chain.start.div_ceil(2) > row {
                    break;
                }
                if chain.start.div_ceil(2) < chain.end.div_ceil(2) {
                    through.add(lane(next as u32), 1);
                    active[groups[next]] = sections.ids[next];
                }
                next += 1;
            }
            let node = usize::from(lane(node));
            let first = out.curve_start[row as usize] as usize;
            let last = out.curve_start[row as usize + 1] as usize;
            for &chain in &self.curves[first..last] {
                let other = usize::from(lane(chain));
                let (low, high) = (other.min(node), other.max(node));
                if high <= low + 1 {
                    continue;
                }
                // Lanes low + 1 ..= high - 1, group by group.
                let mut group = starts.partition_point(|&s| s <= low + 1).saturating_sub(1);
                while let Some(&start) = starts.get(group) {
                    if start >= high {
                        break;
                    }
                    let end = starts.get(group + 1).copied().unwrap_or(usize::MAX);
                    let crossed = through.sum(start.max(low + 1), end.min(high));
                    if let (true, Some(&section)) = (crossed > 0, active.get(group)) {
                        counts[section as usize] += crossed;
                    }
                    group += 1;
                }
            }
        }
        counts
    }
}

/// Section of every chain ([`Chains::sections`]).
struct Sections {
    ids: Vec<u32>,
    count: u32,
}

#[derive(Debug)]
struct Lanes<'a> {
    slots: Vec<Option<Slot>>,
    /// First lane of every group; groups lie side by side in index order,
    /// the last one is unbounded.
    starts: Vec<usize>,
    hints: &'a [Option<LaneHint>],
    next_color: u32,
    /// Finished `Through` runs.
    spans: Vec<Span>,
    /// Lane lifetimes, recorded only for [`LayoutOptions::avoid_crossings`].
    chains: Option<Chains>,
}

impl Lanes<'_> {
    /// Group and hinted color of commit `id`; unhinted commits use the last group.
    fn group_of(&self, id: Id) -> (usize, Option<ColorId>) {
        match self.hints.get(id.index()) {
            Some(Some(hint)) => (usize::from(hint.group), Some(hint.color)),
            _ => (self.starts.len() - 1, None),
        }
    }

    /// Lanes `start..end` of `group`.
    fn range(&self, group: usize) -> (usize, usize) {
        let end = self.starts.get(group + 1).copied().unwrap_or(usize::MAX);
        (self.starts[group], end)
    }

    /// Lays out the row of commit `id` into `out` and updates the lane state.
    /// `group_id` selects the lane group (HEAD for the WIP row); `dashed`
    /// marks the edges to `parents`.
    fn row(
        &mut self,
        out: &mut Layout,
        id: Id,
        group_id: Id,
        parents: &[Id],
        dashed: bool,
    ) -> Result<(), Error> {
        let row = out.nodes.len() as u32;
        let (group, hint_color) = self.group_of(group_id);
        let (start, end) = self.range(group);
        // Slots are trimmed after each row, so the last one is occupied.
        let mut highest = self.slots.len().checked_sub(1);

        // Upper half: lanes waiting for this commit end in the node; all
        // others pass by (recorded as spans). The node takes the first
        // waiting lane of its own group.
        let mut node = None;
        for (lane, slot) in self.slots.iter_mut().enumerate() {
            let Some(waiting) = slot else { continue };
            if waiting.waiting_for != id {
                continue;
            }
            if (start..end).contains(&lane) {
                node.get_or_insert((lane, waiting.color, waiting.chain));
            }
            out.curves.push(Segment::IntoNode {
                from: lane_u16(lane)?,
                color: waiting.color,
                dashed: waiting.dashed,
            });
            self.spans.push(waiting.span(lane_u16(lane)?, row));
            if let Some(chains) = &mut self.chains {
                chains.curves.push(waiting.chain);
                chains.spans.push(waiting.chain);
                chains.closing.push((lane, waiting.chain));
            }
            *slot = None;
        }

        // Branch tips start in the lowest free lane of their group with a new color.
        let (lane, color, chain) = match node {
            Some(node) => node,
            None => {
                let lane = self.free_lane(group);
                let color = hint_color.unwrap_or_else(|| self.new_color());
                let chain = self.open_chain(lane, 2 * row, None);
                (lane, color, chain)
            }
        };
        if let Some(chains) = &mut self.chains {
            chains.nodes.push(chain);
            for (from, closing) in std::mem::take(&mut chains.closing) {
                if from != lane {
                    chains.end(closing, 2 * row);
                    if let Some(closing) = chains.chains.get_mut(closing as usize) {
                        closing.closed_by = Some(chain);
                    }
                }
            }
        }

        // Lower half: the first parent continues in the node lane, the others
        // join a lane already waiting for them or open one in their group.
        let mut parents = parents.iter().copied();
        if let Some(first) = parents.next() {
            self.set(
                lane,
                Slot {
                    waiting_for: first,
                    color,
                    dashed,
                    since: row + 1,
                    chain,
                },
            );
            out.curves.push(Segment::FromNode {
                to: lane_u16(lane)?,
                color,
                dashed,
            });
            if let Some(chains) = &mut self.chains {
                chains.curves.push(chain);
            }
        } else if let Some(chains) = &mut self.chains {
            chains.end(chain, 2 * row + 1);
        }
        for parent in parents {
            let waiting = self
                .slots
                .iter_mut()
                .enumerate()
                .find_map(|(lane, slot)| match slot {
                    Some(slot) if slot.waiting_for == parent => Some((lane, slot)),
                    _ => None,
                });
            let (to, to_color, to_chain) = match waiting {
                Some((to, slot)) => {
                    // A solid edge sharing the lane makes it solid from the next row on.
                    if slot.dashed && !dashed && slot.since <= row {
                        self.spans.push(slot.span(lane_u16(to)?, row + 1));
                        if let Some(chains) = &mut self.chains {
                            chains.spans.push(slot.chain);
                        }
                        slot.since = row + 1;
                    }
                    slot.dashed &= dashed;
                    (to, slot.color, slot.chain)
                }
                None => {
                    let (parent_group, parent_color) = self.group_of(parent);
                    let to = self.free_lane(parent_group);
                    let to_color = parent_color.unwrap_or_else(|| self.new_color());
                    let to_chain = self.open_chain(to, 2 * row + 1, Some(chain));
                    self.set(
                        to,
                        Slot {
                            waiting_for: parent,
                            color: to_color,
                            dashed,
                            since: row + 1,
                            chain: to_chain,
                        },
                    );
                    (to, to_color, to_chain)
                }
            };
            highest = highest.max(Some(to));
            out.curves.push(Segment::FromNode {
                to: lane_u16(to)?,
                color: to_color,
                dashed,
            });
            if let Some(chains) = &mut self.chains {
                chains.curves.push(to_chain);
            }
        }

        while matches!(self.slots.last(), Some(None)) {
            self.slots.pop();
        }

        let width = highest.map_or(lane, |h| h.max(lane)) + 1;
        let width = u16::try_from(width).map_err(|_| Error::TooManyLanes)?;
        out.nodes.push((lane_u16(lane)?, color, width));
        out.curve_start.push(out.curves.len() as u32);
        Ok(())
    }

    /// Records a lane opening in `lane` at half row `start`.
    fn open_chain(&mut self, lane: usize, start: u32, opened_by: Option<u32>) -> u32 {
        self.chains
            .as_mut()
            .map_or(0, |chains| chains.open(lane, start, opened_by))
    }

    /// Lowest free lane of `group`. A full group grows by one lane at its
    /// end and shifts the following groups (first layout pass only).
    fn free_lane(&mut self, group: usize) -> usize {
        let (start, end) = self.range(group);
        let limit = end.min(self.slots.len());
        if let Some(free) = self
            .slots
            .get(start..limit)
            .and_then(|slots| slots.iter().position(Option::is_none))
        {
            return start + free;
        }
        let next = start.max(limit);
        if next < end {
            return next;
        }
        if end < self.slots.len() {
            self.slots.insert(end, None);
        }
        for later in &mut self.starts[group + 1..] {
            *later += 1;
        }
        end
    }

    /// Occupies `lane`, which may lie past the last slot.
    fn set(&mut self, lane: usize, slot: Slot) {
        if lane >= self.slots.len() {
            self.slots.resize(lane + 1, None);
        }
        self.slots[lane] = Some(slot);
    }

    fn new_color(&mut self) -> ColorId {
        let color = ColorId(self.next_color);
        self.next_color = self.next_color.wrapping_add(1);
        color
    }
}

fn lane_u16(lane: usize) -> Result<u16, Error> {
    u16::try_from(lane).map_err(|_| Error::TooManyLanes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{
        history, random_history, render, verify, verify_any_incoming, verify_hinted, Rng,
    };
    use crate::topo_order;

    /// Lays out `spec`, checks all invariants and renders the result.
    fn snapshot(spec: &[(&[u32], i64)], wip: Option<Wip>) -> String {
        let commits = history(spec);
        let order = topo_order(&commits).unwrap().order;
        let layout = layout(&commits, &order, wip).unwrap();
        verify(&commits, &order, wip, &layout);
        render(&layout, wip.is_some())
    }

    fn wip(head: u32) -> Option<Wip> {
        Some(Wip {
            head: Some(Id(head)),
        })
    }

    fn assert_snapshot(actual: String, expected: &[&str]) {
        assert_eq!(actual, expected.join("\n"));
    }

    #[test]
    fn empty() {
        assert_eq!(snapshot(&[], None), "");
    }

    #[test]
    fn linear() {
        assert_snapshot(
            snapshot(&[(&[1], 3), (&[2], 2), (&[], 1)], None),
            &["* c0 v0", "* c0 ^0 v0", "* c0 ^0"],
        );
    }

    #[test]
    fn fork() {
        assert_snapshot(
            snapshot(&[(&[], 1), (&[0], 2), (&[0], 3)], None),
            &["*   c0 v0", "| * c1 v1", "*   c0 ^0 ^1c1"],
        );
    }

    #[test]
    fn merge() {
        assert_snapshot(
            snapshot(&[(&[], 1), (&[0], 2), (&[0], 3), (&[1, 2], 4)], None),
            &[
                "*   c0 v0 v1c1",
                "| * c1 ^1 v1",
                "* | c0 ^0 v0",
                "*   c0 ^0 ^1c1",
            ],
        );
    }

    #[test]
    fn octopus_merge() {
        assert_snapshot(
            snapshot(
                &[(&[], 1), (&[0], 2), (&[0], 4), (&[0], 3), (&[1, 2, 3], 5)],
                None,
            ),
            &[
                "*     c0 v0 v1c1 v2c2",
                "| * | c1 ^1 v1",
                "| | * c2 ^2 v2",
                "* | | c0 ^0 v0",
                "*     c0 ^0 ^1c1 ^2c2",
            ],
        );
    }

    #[test]
    fn criss_cross_merge() {
        // The second parent of the second merge joins the lane already waiting for it.
        assert_snapshot(
            snapshot(
                &[(&[], 1), (&[0], 2), (&[0], 3), (&[1, 2], 4), (&[2, 1], 5)],
                None,
            ),
            &[
                "*     c0 v0 v1c1",
                "| | * c2 v2 v0c0",
                "* | | c0 ^0 v0",
                "| *   c1 ^1 ^2c2 v1",
                "*     c0 ^0 ^1c1",
            ],
        );
    }

    #[test]
    fn clock_skew_reuses_freed_lane() {
        assert_snapshot(
            snapshot(&[(&[], 100), (&[0], 50), (&[], 75)], None),
            &["* c0", "* c1 v0", "* c1 ^0"],
        );
    }

    #[test]
    fn multiple_roots_keep_lanes_stable() {
        assert_snapshot(
            snapshot(&[(&[], 1), (&[0], 3), (&[], 2), (&[2], 4)], None),
            &["*   c0 v0", "| * c1 v1", "* | c0 ^0", "  * c1 ^1"],
        );
    }

    #[test]
    fn missing_parents_stay_open() {
        assert_snapshot(
            snapshot(&[(&[5], 2), (&[0, 7], 3)], None),
            &["*   c0 v0 v1c1", "* | c0 ^0 v0"],
        );
    }

    #[test]
    fn tips_reuse_lowest_free_lane() {
        // Lane 1 is freed by a root while lane 2 is still open; the next tip takes lane 1.
        assert_snapshot(
            snapshot(
                &[
                    (&[], 1),
                    (&[0], 90),
                    (&[5], 85),
                    (&[0], 80),
                    (&[0], 70),
                    (&[], 75),
                ],
                None,
            ),
            &[
                "*     c0 v0",
                "| *   c1 v1",
                "| | * c2 v2",
                "| * | c1 ^1",
                "| * | c3 v1",
                "*     c0 ^0 ^1c3 ^2c2",
            ],
        );
    }

    #[test]
    fn wip_above_head() {
        assert_snapshot(
            snapshot(&[(&[1], 3), (&[2], 2), (&[], 1)], wip(0)),
            &["o c0 v0.", "* c0 ^0. v0", "* c0 ^0 v0", "* c0 ^0"],
        );
    }

    #[test]
    fn wip_edge_passes_newer_commits_dashed() {
        assert_snapshot(
            snapshot(&[(&[], 1), (&[0], 2), (&[0], 3)], wip(1)),
            &["o   c0 v0.", ": * c1 v1", "* | c0 ^0. v0", "*   c0 ^0 ^1c1"],
        );
    }

    #[test]
    fn wip_without_commits() {
        assert_snapshot(snapshot(&[], Some(Wip { head: None })), &["o c0"]);
    }

    #[test]
    fn wip_with_missing_head_stays_open() {
        assert_snapshot(snapshot(&[(&[], 1)], wip(9)), &["o   c0 v0.", ": * c1"]);
    }

    #[test]
    fn wip_on_head_with_children() {
        assert_snapshot(
            snapshot(&[(&[], 1), (&[0], 2)], wip(0)),
            &["o   c0 v0.", ": * c1 v1", "*   c0 ^0. ^1c1"],
        );
    }

    #[test]
    fn dashed_commits_draw_dashed_edges() {
        // 2 is a stash on top of 1 (newer than the main tip 3); 1 → 0.
        let commits = history(&[(&[], 1), (&[0], 2), (&[1], 4), (&[1], 3)]);
        let order = topo_order(&commits).unwrap().order;
        let options = LayoutOptions {
            wip: None,
            dashed: &[Id(2)],
            hints: None,
            avoid_crossings: false,
        };
        let layout = layout_with(&commits, &order, &options).unwrap();
        assert_eq!(
            render(&layout, false),
            ["*   c0 v0.", ": * c1 v1", "*   c0 ^0. ^1c1 v0", "*   c0 ^0"].join("\n")
        );
    }

    /// Lays out `spec` with `hints` given as `(group, color)` per commit.
    fn snapshot_hinted(spec: &[(&[u32], i64)], hints: &[Option<(u16, u32)>]) -> String {
        let commits = history(spec);
        let order = topo_order(&commits).unwrap().order;
        let hints: Vec<Option<LaneHint>> = hints
            .iter()
            .map(|h| {
                h.map(|(group, color)| LaneHint {
                    group,
                    color: ColorId(color),
                })
            })
            .collect();
        let options = LayoutOptions {
            hints: Some(LaneHints { commits: &hints }),
            ..LayoutOptions::default()
        };
        let layout = layout_with(&commits, &order, &options).unwrap();
        verify_hinted(&commits, &order, &layout);
        render(&layout, false)
    }

    #[test]
    fn two_groups_keep_their_columns() {
        // 0 main (group 0); 1 and 2 develop (group 1), develop tip newest.
        let spec: &[(&[u32], i64)] = &[(&[], 1), (&[0], 2), (&[1], 3)];
        assert_snapshot(snapshot(spec, None), &["* c0 v0", "* c0 ^0 v0", "* c0 ^0"]);
        assert_snapshot(
            snapshot_hinted(spec, &[Some((0, 10)), Some((1, 20)), Some((1, 20))]),
            &["  * c20 v1", "  * c20 ^1 v1", "*   c10 ^1c20"],
        );
    }

    #[test]
    fn four_groups_and_unhinted_commits() {
        // Git flow: master 0, release 1, develop 2, feature 3; 6 has no hint.
        let spec: &[(&[u32], i64)] = &[
            (&[], 1),     // 0 master root
            (&[0], 2),    // 1 develop
            (&[1], 3),    // 2 feature
            (&[1, 2], 4), // 3 develop: merge feature
            (&[3], 5),    // 4 release
            (&[0, 4], 6), // 5 master: merge release
            (&[3], 7),    // 6 unhinted
        ];
        let hints = [
            Some((0, 10)),
            Some((2, 12)),
            Some((3, 13)),
            Some((2, 12)),
            Some((1, 11)),
            Some((0, 10)),
            None,
        ];
        // Columns: master 0, release 1, develop 2, feature 3, unhinted 4.
        assert_snapshot(
            snapshot_hinted(spec, &hints),
            &[
                "        * c0 v4",
                "*       | c10 v0 v1c11",
                "| *     | c11 ^1 v1",
                "|   *     c12 ^1c11 ^4c0 v2 v3c13",
                "|   | *   c13 ^3 v3",
                "|   *     c12 ^2 ^3c13 v2",
                "*         c10 ^0 ^2c12",
            ],
        );
    }

    #[test]
    fn random_histories_with_hints_keep_every_edge() {
        let mut rng = Rng::new(0x41a7);
        for _ in 0..500 {
            let count = 1 + rng.below(60) as u32;
            let spread = 1 + rng.below(10);
            let commits = random_history(&mut rng, count, spread, true);
            let order = topo_order(&commits).unwrap().order;
            let groups = 1 + rng.below(4);
            let hints: Vec<Option<LaneHint>> = (0..count)
                .map(|_| {
                    let group = rng.below(groups + 1);
                    (group < groups).then(|| LaneHint {
                        group: group as u16,
                        color: ColorId(100 + group as u32),
                    })
                })
                .collect();
            let options = LayoutOptions {
                hints: Some(LaneHints { commits: &hints }),
                ..LayoutOptions::default()
            };
            for avoid_crossings in [false, true] {
                let options = LayoutOptions {
                    avoid_crossings,
                    ..options.clone()
                };
                let layout = layout_with(&commits, &order, &options).unwrap();
                verify_hinted(&commits, &order, &layout);
                assert_group_ranges(&order, &hints, groups as usize, &layout);
            }
        }
    }

    /// Hinted nodes sit inside their group's range, ranges in group order.
    fn assert_group_ranges(
        order: &[Id],
        hints: &[Option<LaneHint>],
        groups: usize,
        layout: &Layout,
    ) {
        let offset = layout.len() - order.len();
        let mut ranges = vec![(u16::MAX, 0u16); groups + 1];
        for (row, id) in order.iter().enumerate() {
            let group = hints[id.index()].map_or(groups, |h| usize::from(h.group));
            let lane = layout.node_lane(row + offset).unwrap();
            ranges[group].0 = ranges[group].0.min(lane);
            ranges[group].1 = ranges[group].1.max(lane);
        }
        let used: Vec<_> = ranges.iter().filter(|r| r.0 != u16::MAX).collect();
        assert!(used.windows(2).all(|w| w[0].1 < w[1].0), "{used:?}");
    }

    #[test]
    fn empty_hints_change_nothing() {
        let mut rng = Rng::new(7);
        let commits = random_history(&mut rng, 300, 8, true);
        let order = topo_order(&commits).unwrap().order;
        let plain = layout(&commits, &order, None).unwrap();
        let options = LayoutOptions {
            hints: Some(LaneHints { commits: &[] }),
            ..LayoutOptions::default()
        };
        assert_eq!(layout_with(&commits, &order, &options).unwrap(), plain);
    }

    #[test]
    fn rejects_invalid_order() {
        let commits = history(&[(&[], 1), (&[0], 2)]);
        for order in [vec![Id(1)], vec![Id(1), Id(1)], vec![Id(1), Id(2)]] {
            assert_eq!(layout(&commits, &order, None), Err(Error::InvalidOrder));
        }
    }

    #[test]
    fn rejects_id_not_matching_position() {
        let mut commits = history(&[(&[], 1)]);
        commits[0].id = Id(3);
        assert_eq!(
            layout(&commits, &[Id(0)], None),
            Err(Error::IdMismatch {
                position: 0,
                id: Id(3)
            })
        );
    }

    #[test]
    fn random_histories_keep_every_edge() {
        let mut rng = Rng::new(0x5eed);
        for round in 0..1000 {
            let count = 1 + rng.below(60) as u32;
            let spread = 1 + rng.below(12);
            let commits = random_history(&mut rng, count, spread, true);
            let order = topo_order(&commits).unwrap().order;
            let wip = match round % 4 {
                0 => None,
                1 => Some(Wip { head: None }),
                2 => Some(Wip {
                    head: Some(Id(count + 7)),
                }),
                _ => Some(Wip {
                    head: Some(Id(rng.below(u64::from(count)) as u32)),
                }),
            };
            let layout = layout(&commits, &order, wip).unwrap();
            verify(&commits, &order, wip, &layout);
        }
    }

    #[test]
    fn long_wide_histories_keep_every_edge() {
        // Spans the span index over many buckets and with dozens of open lanes.
        let mut rng = Rng::new(0xbead);
        for round in 0..12 {
            let count = 500 + rng.below(1500) as u32;
            let spread = 5 + rng.below(60);
            let commits = random_history(&mut rng, count, spread, round % 2 == 0);
            let order = topo_order(&commits).unwrap().order;
            let wip = Some(Wip {
                head: Some(order[rng.below(u64::from(count)) as usize]),
            });
            let layout = layout(&commits, &order, wip).unwrap();
            verify(&commits, &order, wip, &layout);
        }
    }

    /// Lays out `spec` with or without avoiding crossings, all commits in
    /// lane group 0 if `grouped`; returns the crossings and the rendering.
    fn crossing_case(spec: &[(&[u32], i64)], grouped: bool, avoid: bool) -> (usize, String) {
        let commits = history(spec);
        let order = topo_order(&commits).unwrap().order;
        let hints: Vec<Option<LaneHint>> = vec![
            Some(LaneHint {
                group: 0,
                color: ColorId(7),
            });
            commits.len()
        ];
        let options = LayoutOptions {
            hints: grouped.then_some(LaneHints { commits: &hints }),
            avoid_crossings: avoid,
            ..LayoutOptions::default()
        };
        let layout = layout_with(&commits, &order, &options).unwrap();
        verify_any_incoming(&commits, &order, None, &layout);
        (crossings(&layout), render(&layout, false))
    }

    /// Case A: main in lane 0, two long lanes and three short branches that
    /// fork from and merge back into main while the long lanes are open.
    const CASE_A: &[(&[u32], i64)] = &[
        (&[], 0),       // 0 main root
        (&[0], 1),      // 1 long lane A
        (&[0], 2),      // 2 long lane B
        (&[0], 3),      // 3 main
        (&[3], 4),      // 4 short 1
        (&[4], 5),      // 5 short 1
        (&[3, 5], 6),   // 6 main: merge short 1
        (&[6], 7),      // 7 short 2
        (&[7], 8),      // 8 short 2
        (&[6, 8], 9),   // 9 main: merge short 2
        (&[9], 10),     // 10 short 3
        (&[9, 10], 11), // 11 main: merge short 3
        (&[1], 12),     // 12 long lane A tip
        (&[2], 13),     // 13 long lane B tip
        (&[11], 14),    // 14 main tip
    ];

    /// Case B: long lane L opened first, branch R (4 commits) forks from
    /// main and merges back while L is open.
    const CASE_B: &[(&[u32], i64)] = &[
        (&[], 0),     // 0 main root
        (&[0], 1),    // 1 L
        (&[0], 2),    // 2 main: R forks here (row a)
        (&[2], 3),    // 3 R
        (&[3], 4),    // 4 R
        (&[4], 5),    // 5 R
        (&[5], 6),    // 6 R
        (&[2, 6], 7), // 7 main: merge R (row b)
        (&[1], 8),    // 8 L tip
        (&[7], 9),    // 9 main tip
    ];

    #[test]
    fn short_branches_take_the_inner_lanes() {
        for grouped in [false, true] {
            let (before, _) = crossing_case(CASE_A, grouped, false);
            let (after, rendered) = crossing_case(CASE_A, grouped, true);
            assert_eq!((before, after), (12, 0), "grouped {grouped}");
            // The short branches share lane 1, the long lanes move outside.
            assert_snapshot(
                shape(&rendered),
                &[
                    "*       v0",
                    "|     * v3",
                    "|   * | v2",
                    "*   | | ^0 v0 v1",
                    "| * | | ^1 v1",
                    "*   | | ^0 ^1 v0 v1",
                    "| * | | ^1 v1",
                    "| * | | ^1 v1",
                    "*   | | ^0 ^1 v0 v1",
                    "| * | | ^1 v1",
                    "| * | | ^1 v1",
                    "*   | | ^0 ^1 v0",
                    "|   | * ^3 v3",
                    "|   * | ^2 v2",
                    "*       ^0 ^2 ^3",
                ],
            );
        }
    }

    /// A rendering without colors, to compare hinted and default layouts.
    fn shape(rendered: &str) -> String {
        rendered
            .lines()
            .map(|line| {
                let cells = line.find('c').map_or(line, |i| &line[..i]);
                let curves: Vec<&str> = line[cells.len()..]
                    .split_whitespace()
                    .filter(|t| !t.starts_with('c'))
                    .map(|t| t.find('c').map_or(t, |i| &t[..i]))
                    .collect();
                format!("{cells}{}", curves.join(" ")).trim_end().to_owned()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn long_lanes_go_outside_short_branches() {
        for grouped in [false, true] {
            let (before, plain) = crossing_case(CASE_B, grouped, false);
            let (after, rendered) = crossing_case(CASE_B, grouped, true);
            assert_eq!((before, after), (2, 0), "grouped {grouped}");
            // R takes lane 1 inside, L lane 2 outside.
            assert!(
                plain.lines().nth(3).unwrap().starts_with("| | *"),
                "{plain}"
            );
            assert!(
                rendered.lines().nth(3).unwrap().starts_with("| * |"),
                "{rendered}"
            );
            assert!(
                rendered.lines().nth(1).unwrap().starts_with("|   *"),
                "{rendered}"
            );
        }
    }

    #[test]
    fn crossings_count_curves_over_open_lanes() {
        // Fork: no lane between the ends of any curve.
        let commits = history(&[(&[], 1), (&[0], 2), (&[0], 3)]);
        let order = topo_order(&commits).unwrap().order;
        assert_eq!(crossings(&layout(&commits, &order, None).unwrap()), 0);
        assert_eq!(crossings(&Layout::default()), 0);
    }

    #[test]
    fn chain_crossings_match_the_layout() {
        let mut rng = Rng::new(0x51de);
        for round in 0..300 {
            let count = 1 + rng.below(80) as u32;
            let spread = 1 + rng.below(12);
            let commits = random_history(&mut rng, count, spread, true);
            let order = topo_order(&commits).unwrap().order;
            let groups = rng.below(4);
            let hints: Vec<Option<LaneHint>> = (0..count)
                .map(|_| {
                    let group = rng.below(groups + 1);
                    (group < groups).then_some(LaneHint {
                        group: group as u16,
                        color: ColorId(0),
                    })
                })
                .collect();
            let options = LayoutOptions {
                wip: (round % 2 == 0).then_some(Wip {
                    head: Some(order[0]),
                }),
                ..LayoutOptions::default()
            };
            let hints = if groups > 0 { &hints[..] } else { &[] };
            let starts = vec![0; groups as usize + 1];
            let first = run(&commits, &order, &options, hints, starts, false).unwrap();
            let draft = run(&commits, &order, &options, hints, first.starts, true).unwrap();
            let chains = draft.chains.as_ref().unwrap();
            let lanes: Vec<u16> = chains.chains.iter().map(|c| c.lane).collect();
            let mut by_end: Vec<u32> = (0..lanes.len() as u32).collect();
            by_end.sort_unstable_by_key(|&c| chains.chains[c as usize].end);
            let groups = chains.groups(&draft.starts);
            let sections = chains.sections(&groups, draft.starts.len());
            let counted: usize = chains
                .crossings(
                    &draft.out,
                    &lanes,
                    &by_end,
                    &groups,
                    &sections,
                    &draft.starts,
                )
                .iter()
                .sum();
            let layout = finish(draft.out, draft.spans);
            assert_eq!(counted, crossings(&layout), "round {round}");
        }
    }

    /// The maintainer's screenshot (finding #66): in the feature group, the
    /// red branch opens below the orange one and both end in the same fork
    /// commit of develop. Newer commits on top form a part where the
    /// reordering alone is worse; each part keeps its own better order.
    #[test]
    fn each_section_keeps_its_better_order() {
        // Older part: develop (group 0) and two feature branches (group 1).
        let older: &[(&[u32], u16)] = &[
            (&[], 0),     // 0 develop: fork point
            (&[0], 1),    // 1 red
            (&[1], 1),    // 2 red
            (&[0], 1),    // 3 orange
            (&[3], 1),    // 4 orange
            (&[4], 1),    // 5 orange
            (&[2], 1),    // 6 red
            (&[0, 6], 0), // 7 develop: merge red
            (&[5], 1),    // 8 orange
            (&[7, 8], 0), // 9 develop: merge orange
        ];
        // Newer part, found by a search: the reordering alone has 9
        // crossings instead of 6 here. Its root continues develop.
        let newer: &[(&[u32], u16)] = &[
            (&[], 0),
            (&[0], 1),
            (&[0], 1),
            (&[0, 2], 1),
            (&[0], 1),
            (&[3], 1),
            (&[2], 0),
            (&[4, 3], 0),
            (&[6], 0),
            (&[6], 1),
            (&[6, 8], 0),
            (&[8], 1),
            (&[10], 0),
            (&[9], 0),
            (&[12, 10], 0),
        ];
        let lay = |parts: &[&[(&[u32], u16)]], avoid_crossings: bool| {
            let mut spec: Vec<(Vec<u32>, i64)> = Vec::new();
            let mut hints = Vec::new();
            for part in parts {
                let base = spec.len() as u32;
                for (parents, group) in part.iter() {
                    let mut parents: Vec<u32> = parents.iter().map(|p| p + base).collect();
                    if parents.is_empty() && base > 0 {
                        parents.push(base - 1);
                    }
                    spec.push((parents, spec.len() as i64));
                    hints.push(Some(LaneHint {
                        group: *group,
                        color: ColorId(u32::from(*group)),
                    }));
                }
            }
            let spec: Vec<(&[u32], i64)> = spec.iter().map(|(p, t)| (&p[..], *t)).collect();
            let commits = history(&spec);
            let order = topo_order(&commits).unwrap().order;
            let options = LayoutOptions {
                hints: Some(LaneHints { commits: &hints }),
                avoid_crossings,
                ..LayoutOptions::default()
            };
            let layout = layout_with(&commits, &order, &options).unwrap();
            verify_hinted(&commits, &order, &layout);
            (crossings(&layout), render(&layout, false))
        };
        // Alone, the screenshot part loses its only crossing.
        assert_eq!(lay(&[older], false).0, 1);
        let (alone, rendered) = lay(&[older], true);
        assert_eq!(alone, 0, "{rendered}");
        // Red inside (lane 1), orange outside (lane 2).
        assert!(
            rendered.lines().nth(3).unwrap().starts_with("| * |"),
            "{rendered}"
        );
        // Together with the newer part it still does.
        let (before, _) = lay(&[older, newer], false);
        let (after, rendered) = lay(&[older, newer], true);
        assert_eq!((before, after), (8, 7), "{rendered}");
    }

    #[test]
    fn avoid_crossings_off_changes_nothing() {
        let mut rng = Rng::new(0xc0ff);
        let commits = random_history(&mut rng, 400, 9, true);
        let order = topo_order(&commits).unwrap().order;
        let wip = Some(Wip {
            head: Some(order[3]),
        });
        let options = LayoutOptions {
            wip,
            ..LayoutOptions::default()
        };
        assert_eq!(
            layout_with(&commits, &order, &options).unwrap(),
            layout(&commits, &order, wip).unwrap()
        );
    }

    #[test]
    fn avoiding_crossings_never_adds_any_and_keeps_every_edge() {
        let mut rng = Rng::new(0xa701d);
        let mut totals = (0, 0, 0u32, 0u32);
        for round in 0..1500 {
            let count = 1 + rng.below(80) as u32;
            let spread = 1 + rng.below(12);
            let commits = random_history(&mut rng, count, spread, true);
            let order = topo_order(&commits).unwrap().order;
            let wip = (round % 3 == 0).then(|| Wip {
                head: Some(order[rng.below(u64::from(count)) as usize]),
            });
            let groups = rng.below(5);
            let hints: Vec<Option<LaneHint>> = (0..count)
                .map(|_| {
                    let group = rng.below(groups + 1);
                    (group < groups).then(|| LaneHint {
                        group: group as u16,
                        color: ColorId(100 + group as u32),
                    })
                })
                .collect();
            let mut options = LayoutOptions {
                wip,
                hints: (groups > 0).then_some(LaneHints { commits: &hints }),
                ..LayoutOptions::default()
            };
            let plain = layout_with(&commits, &order, &options).unwrap();
            options.avoid_crossings = true;
            let avoided = layout_with(&commits, &order, &options).unwrap();
            verify_any_incoming(&commits, &order, wip, &avoided);
            let (before, after) = (crossings(&plain), crossings(&avoided));
            assert!(after <= before, "round {round}: {before} -> {after}");
            if groups > 0 {
                assert_group_ranges(&order, &hints, groups as usize, &avoided);
            }
            totals.0 += before;
            totals.1 += after;
            totals.2 += u32::from(plain.max_width);
            totals.3 += u32::from(avoided.max_width);
        }
        eprintln!(
            "random histories: crossings {} -> {}, summed width {} -> {}",
            totals.0, totals.1, totals.2, totals.3
        );
        assert!(totals.1 < totals.0, "{totals:?}");
    }

    /// Quick timing check; the real benchmark follows in M1-15.
    /// Run with `cargo test -p git-graph --release -- --ignored --nocapture`.
    #[test]
    #[ignore = "timing check, run manually in release mode"]
    fn timing_100k_commits() {
        let commits = random_history(&mut Rng::new(42), 100_000, 30, false);
        let start = std::time::Instant::now();
        let order = topo_order(&commits).unwrap().order;
        let topo = start.elapsed();
        let layout = layout(
            &commits,
            &order,
            Some(Wip {
                head: Some(order[0]),
            }),
        )
        .unwrap();
        let total = start.elapsed();
        eprintln!(
            "100k commits: topo {topo:?}, topo + layout {total:?}, max width {}",
            layout.max_width
        );
        // Same history in four lane groups plus unhinted commits, with and
        // without avoiding crossings.
        let mut rng = Rng::new(0x41a7);
        let hints: Vec<Option<LaneHint>> = (0..commits.len())
            .map(|_| {
                let group = rng.below(5) as u16;
                (group < 4).then_some(LaneHint {
                    group,
                    color: ColorId(u32::from(group)),
                })
            })
            .collect();
        for hints in [None, Some(LaneHints { commits: &hints })] {
            for avoid_crossings in [false, true] {
                let options = LayoutOptions {
                    wip: Some(Wip {
                        head: Some(order[0]),
                    }),
                    hints,
                    avoid_crossings,
                    ..LayoutOptions::default()
                };
                let start = std::time::Instant::now();
                let layout = layout_with(&commits, &order, &options).unwrap();
                eprintln!(
                    "groups {}, avoid crossings {avoid_crossings}: {:?}, {} lanes, {} crossings",
                    hints.is_some(),
                    start.elapsed(),
                    layout.max_width,
                    crossings(&layout)
                );
            }
        }
    }
}
