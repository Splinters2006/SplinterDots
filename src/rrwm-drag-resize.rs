// Appended to rrwm's layout module by bin/build-rrwm-hover.
// river_window_v1.edges bit values.
const RESIZE_TOP: u32 = 1;
const RESIZE_BOTTOM: u32 = 2;
const RESIZE_LEFT: u32 = 4;
const RESIZE_RIGHT: u32 = 8;

pub fn pointer_resize_edges(pointer: Option<(i32, i32)>, window: Option<Geometry>) -> u32 {
    let (Some((x, y)), Some(area)) = (pointer, window) else {
        return RESIZE_RIGHT | RESIZE_BOTTOM;
    };
    let horizontal = if x < area.x + area.w / 2 {
        RESIZE_LEFT
    } else {
        RESIZE_RIGHT
    };
    let vertical = if y < area.y + area.h / 2 {
        RESIZE_TOP
    } else {
        RESIZE_BOTTOM
    };
    horizontal | vertical
}

pub struct DragResize {
    edges: u32,
    arrangement: Option<TileArrangement>,
}

impl DragResize {
    pub fn new(edges: u32) -> Self {
        Self {
            edges,
            arrangement: None,
        }
    }

    pub fn apply(
        &mut self,
        tree: &mut LayoutNode,
        target: &ObjectId,
        area: Geometry,
        dx: i32,
        dy: i32,
    ) {
        let arrangement = self.arrangement.get_or_insert_with(|| {
            let mut arrangement = TileArrangement::capture(tree, area);
            let mut selected = 0;
            arrangement
                .root
                .select_dividers(target, area, self.edges, &mut selected);
            arrangement
        });
        if arrangement.same_area(area) && arrangement.root.matches(tree) {
            arrangement.root.resize(tree, area, dx, dy);
        }
    }
}

pub struct TileArrangement {
    area: Geometry,
    root: TileSnapshot,
}

impl TileArrangement {
    pub fn capture(tree: &LayoutNode, area: Geometry) -> Self {
        Self {
            area,
            root: TileSnapshot::capture(tree, area),
        }
    }

    fn same_area(&self, area: Geometry) -> bool {
        self.area.x == area.x
            && self.area.y == area.y
            && self.area.w == area.w
            && self.area.h == area.h
    }

    pub fn restore(
        mut self,
        tree: &mut LayoutNode,
        area: Geometry,
        dragged: &ObjectId,
        target: Option<&ObjectId>,
    ) -> bool {
        let Some(mut windows) = self.current_windows(tree, area) else {
            return false;
        };
        if let Some(target) = target {
            self.root.swap(dragged, target, area);
        }
        *tree = self.root.build(&mut windows, area);
        true
    }

    pub fn orient_pair(
        &mut self,
        tree: &mut LayoutNode,
        area: Geometry,
        dragged: &ObjectId,
        target: &ObjectId,
        edge: DropEdge,
    ) -> bool {
        let Some(mut windows) = self.current_windows(tree, area) else {
            return false;
        };
        if !self.root.orient_pair(dragged, target, area, edge) {
            return false;
        }
        *tree = self.root.build(&mut windows, area);
        true
    }

    pub fn drop_on_output(
        &self,
        tree: &mut LayoutNode,
        area: Geometry,
        output: Geometry,
        dragged: &ObjectId,
        point: (i32, i32),
    ) -> bool {
        let count = self.root.len();
        if count < 3 || !self.root.contains(dragged) {
            return false;
        }
        let (horizontal, vertical) = output_drop_edges(point, area, output, count == 3);
        let Some(edge) = horizontal.or(vertical) else {
            return false;
        };
        let corner = horizontal.is_some() && vertical.is_some();
        let pull_out = !corner && self.root.is_linear(edge.perpendicular_axis());
        let edge_tile = if count > 3 && !corner && !pull_out && !self.root.is_linear(edge.axis()) {
            self.full_span_edge_tile(area, edge)
                .filter(|target| *target != dragged)
        } else {
            None
        };
        if count != 3 && !pull_out && edge_tile.is_none() {
            return false;
        }
        let Some(mut windows) = self.current_windows(tree, area) else {
            return false;
        };
        if pull_out || edge_tile.is_some() {
            let moved = windows[dragged].clone();
            let original = self.root.build(&mut windows, area);
            let Some(mut stack) = LayoutNode::remove_at(original, dragged) else {
                return false;
            };
            if let Some(target) = edge_tile {
                if !insert_at_edge(&mut stack, target, dragged, moved, edge) {
                    return false;
                }
                *tree = stack;
                return true;
            }
            let moved = LayoutNode::Window(moved);
            let (first, second) = if edge.leading() {
                (moved, stack)
            } else {
                (stack, moved)
            };
            *tree = make_split(edge.axis(), 0.5, first, second);
            return true;
        }
        let mut tiles = Vec::with_capacity(3);
        self.root.collect_positions(area, &mut tiles);
        tiles.retain(|(id, _)| *id != dragged);

        let dragged = LayoutNode::Window(windows.remove(dragged).expect("validated tile"));
        if let (Some(side), Some(end)) = (horizontal, vertical) {
            // Keep the tile farthest from the drop side as the full-height column.
            tiles.sort_by_key(|(_, tile)| {
                let center = i64::from(tile.x) * 2 + i64::from(tile.w);
                (if side.leading() { -center } else { center }, tile.y)
            });
            let far = LayoutNode::Window(windows.remove(tiles[0].0).expect("validated tile"));
            let near = LayoutNode::Window(windows.remove(tiles[1].0).expect("validated tile"));
            let (top, bottom) = if end.leading() {
                (dragged, near)
            } else {
                (near, dragged)
            };
            let pair = make_split(SplitType::Horizontal, 0.5, top, bottom);
            let (left, right) = if side.leading() {
                (pair, far)
            } else {
                (far, pair)
            };
            *tree = make_split(SplitType::Vertical, 0.5, left, right);
        } else {
            let axis = edge.axis();
            tiles.sort_by_key(|(_, tile)| match axis {
                SplitType::Horizontal => (tile.y, tile.x),
                SplitType::Vertical => (tile.x, tile.y),
            });
            let first = LayoutNode::Window(windows.remove(tiles[0].0).expect("validated tile"));
            let second = LayoutNode::Window(windows.remove(tiles[1].0).expect("validated tile"));
            let (first, second, third) = if edge.leading() {
                (dragged, first, second)
            } else {
                (first, second, dragged)
            };
            *tree = make_split(axis, 1.0 / 3.0, first, make_split(axis, 0.5, second, third));
        }
        true
    }

    fn full_span_edge_tile(&self, area: Geometry, edge: DropEdge) -> Option<&ObjectId> {
        let midpoint = (area.x + area.w / 2, area.y + area.h / 2);
        let point = match edge {
            DropEdge::Left => (area.x, midpoint.1),
            DropEdge::Right => (area.x + area.w - 1, midpoint.1),
            DropEdge::Top => (midpoint.0, area.y),
            DropEdge::Bottom => (midpoint.0, area.y + area.h - 1),
        };
        let (id, tile) = self.root.tile_at(area, point)?;
        (along(tile, edge.perpendicular_axis()) == along(area, edge.perpendicular_axis()))
            .then_some(id)
    }

    fn current_windows(
        &self,
        tree: &LayoutNode,
        area: Geometry,
    ) -> Option<std::collections::HashMap<ObjectId, WindowData>> {
        if !self.same_area(area) {
            return None;
        }
        let mut windows = std::collections::HashMap::new();
        collect_current_windows(tree, &mut windows);
        (windows.len() == self.root.len() && self.root.has_windows(&windows)).then_some(windows)
    }

    pub fn drop_target(
        &self,
        point: (i32, i32),
        dragged: &ObjectId,
    ) -> Option<(ObjectId, Option<DropEdge>)> {
        let (target, tile) = self.root.tile_at(self.area, point)?;
        (target != dragged).then(|| (target.clone(), drop_edge(point, tile)))
    }
}

enum TileSnapshot {
    Leaf(ObjectId),
    Split {
        kind: SplitType,
        coordinate: i32,
        limits: Option<(i32, i32)>,
        first: Box<Self>,
        second: Box<Self>,
    },
}

fn along(area: Geometry, kind: SplitType) -> (i32, i32) {
    match kind {
        SplitType::Vertical => (area.x, area.w),
        SplitType::Horizontal => (area.y, area.h),
    }
}

fn partition(area: Geometry, kind: SplitType, coordinate: i32) -> (Geometry, Geometry) {
    let (start, span) = along(area, kind);
    let cut = (coordinate - start).clamp(0, span.max(0));
    match kind {
        SplitType::Vertical => (
            Geometry { w: cut, ..area },
            Geometry {
                x: area.x + cut,
                w: span - cut,
                ..area
            },
        ),
        SplitType::Horizontal => (
            Geometry { h: cut, ..area },
            Geometry {
                y: area.y + cut,
                h: span - cut,
                ..area
            },
        ),
    }
}

fn ratio_at(area: Geometry, kind: SplitType, coordinate: i32) -> f32 {
    let (start, span) = along(area, kind);
    if span <= 0 {
        return 0.5;
    }
    // rrwm truncates the pixel result. A quarter pixel absorbs floating-point error.
    (((coordinate - start) as f32 + 0.25) / span as f32).clamp(0.0, 1.0)
}

impl TileSnapshot {
    fn capture(tree: &LayoutNode, area: Geometry) -> Self {
        match tree {
            LayoutNode::Window(window) => Self::Leaf(window.id.clone()),
            LayoutNode::Container {
                split_type,
                ratio,
                left_child,
                right_child,
            } => {
                let (start, span) = along(area, *split_type);
                let coordinate = start + (span as f32 * ratio) as i32;
                let (first, second) = partition(area, *split_type, coordinate);
                Self::Split {
                    kind: *split_type,
                    coordinate,
                    limits: None,
                    first: Box::new(Self::capture(left_child, first)),
                    second: Box::new(Self::capture(right_child, second)),
                }
            }
        }
    }

    fn matches(&self, tree: &LayoutNode) -> bool {
        match (self, tree) {
            (Self::Leaf(id), LayoutNode::Window(window)) => *id == window.id,
            (
                Self::Split {
                    kind,
                    first,
                    second,
                    ..
                },
                LayoutNode::Container {
                    split_type,
                    left_child,
                    right_child,
                    ..
                },
            ) => kind == split_type && first.matches(left_child) && second.matches(right_child),
            _ => false,
        }
    }

    fn select_dividers(
        &mut self,
        id: &ObjectId,
        area: Geometry,
        edges: u32,
        selected: &mut u32,
    ) -> bool {
        let Self::Split {
            kind,
            coordinate,
            limits,
            first,
            second,
        } = self
        else {
            return matches!(self, Self::Leaf(leaf) if leaf == id);
        };
        let (a, b) = partition(area, *kind, *coordinate);
        let in_first = first.select_dividers(id, a, edges, selected);
        let in_second = !in_first && second.select_dividers(id, b, edges, selected);
        if !in_first && !in_second {
            return false;
        }
        let edge = match (*kind, in_first) {
            (SplitType::Vertical, true) => RESIZE_RIGHT,
            (SplitType::Vertical, false) => RESIZE_LEFT,
            (SplitType::Horizontal, true) => RESIZE_BOTTOM,
            (SplitType::Horizontal, false) => RESIZE_TOP,
        };
        if edges & edge != 0 && *selected & edge == 0 {
            let (start, span) = along(area, *kind);
            // Bound the drag by the fixed dividers, leaving usable space for the
            // tiles between them. Never enlarge an already small tile on press.
            let lower = first.extreme(*kind, true).unwrap_or(start);
            let upper = second.extreme(*kind, false).unwrap_or(start + span);
            *limits = Some(((lower + 48).min(*coordinate), (upper - 48).max(*coordinate)));
            *selected |= edge;
        }
        true
    }

    fn extreme(&self, axis: SplitType, highest: bool) -> Option<i32> {
        let Self::Split {
            kind,
            coordinate,
            first,
            second,
            ..
        } = self
        else {
            return None;
        };
        [
            (*kind == axis).then_some(*coordinate),
            first.extreme(axis, highest),
            second.extreme(axis, highest),
        ]
        .into_iter()
        .flatten()
        .reduce(|a, b| if highest { a.max(b) } else { a.min(b) })
    }

    fn resize(&self, tree: &mut LayoutNode, area: Geometry, dx: i32, dy: i32) {
        let Self::Split {
            kind,
            coordinate,
            limits,
            first,
            second,
        } = self
        else {
            return;
        };
        let LayoutNode::Container {
            ratio,
            left_child,
            right_child,
            ..
        } = tree
        else {
            return;
        };
        let delta = if *kind == SplitType::Vertical { dx } else { dy };
        let coordinate = limits.map_or(*coordinate, |(min, max)| {
            coordinate.saturating_add(delta).clamp(min, max)
        });
        // Every other divider keeps its original screen coordinate as the parent changes size.
        *ratio = ratio_at(area, *kind, coordinate);
        let (a, b) = partition(area, *kind, coordinate);
        first.resize(left_child, a, dx, dy);
        second.resize(right_child, b, dx, dy);
    }

    fn contains(&self, id: &ObjectId) -> bool {
        match self {
            Self::Leaf(leaf) => leaf == id,
            Self::Split { first, second, .. } => first.contains(id) || second.contains(id),
        }
    }

    fn collect_positions<'a>(&'a self, area: Geometry, tiles: &mut Vec<(&'a ObjectId, Geometry)>) {
        match self {
            Self::Leaf(id) => tiles.push((id, area)),
            Self::Split {
                kind,
                coordinate,
                first,
                second,
                ..
            } => {
                let (a, b) = partition(area, *kind, *coordinate);
                first.collect_positions(a, tiles);
                second.collect_positions(b, tiles);
            }
        }
    }

    fn tile_at(&self, area: Geometry, point: (i32, i32)) -> Option<(&ObjectId, Geometry)> {
        if point.0 < area.x
            || point.0 >= area.x + area.w
            || point.1 < area.y
            || point.1 >= area.y + area.h
        {
            return None;
        }
        match self {
            Self::Leaf(id) => Some((id, area)),
            Self::Split {
                kind,
                coordinate,
                first,
                second,
                ..
            } => {
                let (a, b) = partition(area, *kind, *coordinate);
                first.tile_at(a, point).or_else(|| second.tile_at(b, point))
            }
        }
    }

    fn orient_pair(
        &mut self,
        dragged: &ObjectId,
        target: &ObjectId,
        area: Geometry,
        edge: DropEdge,
    ) -> bool {
        let Self::Split {
            kind,
            coordinate,
            first,
            second,
            ..
        } = self
        else {
            return false;
        };
        let (a, b) = partition(area, *kind, *coordinate);
        if first.contains(dragged) && first.contains(target) {
            return first.orient_pair(dragged, target, a, edge);
        }
        if second.contains(dragged) && second.contains(target) {
            return second.orient_pair(dragged, target, b, edge);
        }
        let (Self::Leaf(left), Self::Leaf(right)) = (&**first, &**second) else {
            return false;
        };
        let dragged_first = left == dragged && right == target;
        if !dragged_first && !(right == dragged && left == target) {
            return false;
        }

        let new_kind = edge.axis();
        let (old_start, old_span) = along(area, *kind);
        let (start, span) = along(area, new_kind);
        if old_span < 2 || span < 2 {
            return false;
        }
        let mut share = f64::from(*coordinate - old_start) / f64::from(old_span);
        if dragged_first != edge.leading() {
            std::mem::swap(first, second);
            share = 1.0 - share;
        }
        *kind = new_kind;
        *coordinate = start + ((share * f64::from(span)).round() as i32).clamp(1, span - 1);
        true
    }

    fn swap(&mut self, one: &ObjectId, two: &ObjectId, area: Geometry) {
        let Self::Split {
            kind,
            coordinate,
            first,
            second,
            ..
        } = self
        else {
            return;
        };
        let axis = *kind;
        let (a, b) = partition(area, axis, *coordinate);
        if first.contains(one) && first.contains(two) {
            first.swap(one, two, a);
        } else if second.contains(one) && second.contains(two) {
            second.swap(one, two, b);
        } else {
            let mut sizes = std::collections::HashMap::new();
            let linear = self.record_spans(axis, area, &mut sizes);
            self.exchange(one, two);
            if linear {
                let (start, _) = along(area, axis);
                self.layout_spans(start, &sizes);
            }
        }
    }

    fn record_spans(
        &self,
        axis: SplitType,
        area: Geometry,
        sizes: &mut std::collections::HashMap<ObjectId, i32>,
    ) -> bool {
        match self {
            Self::Leaf(id) => {
                sizes.insert(id.clone(), along(area, axis).1);
                true
            }
            Self::Split {
                kind,
                coordinate,
                first,
                second,
                ..
            } if *kind == axis => {
                let (a, b) = partition(area, axis, *coordinate);
                first.record_spans(axis, a, sizes) && second.record_spans(axis, b, sizes)
            }
            _ => false,
        }
    }

    fn exchange(&mut self, one: &ObjectId, two: &ObjectId) {
        match self {
            Self::Leaf(id) if id == one => *id = two.clone(),
            Self::Leaf(id) if id == two => *id = one.clone(),
            Self::Leaf(_) => {}
            Self::Split { first, second, .. } => {
                first.exchange(one, two);
                second.exchange(one, two);
            }
        }
    }

    fn layout_spans(
        &mut self,
        start: i32,
        sizes: &std::collections::HashMap<ObjectId, i32>,
    ) -> i32 {
        match self {
            Self::Leaf(id) => start + sizes[id],
            Self::Split {
                coordinate,
                first,
                second,
                ..
            } => {
                *coordinate = first.layout_spans(start, sizes);
                second.layout_spans(*coordinate, sizes)
            }
        }
    }

    fn is_linear(&self, axis: SplitType) -> bool {
        match self {
            Self::Leaf(_) => true,
            Self::Split {
                kind,
                first,
                second,
                ..
            } => *kind == axis && first.is_linear(axis) && second.is_linear(axis),
        }
    }

    fn len(&self) -> usize {
        match self {
            Self::Leaf(_) => 1,
            Self::Split { first, second, .. } => first.len() + second.len(),
        }
    }

    fn has_windows(&self, windows: &std::collections::HashMap<ObjectId, WindowData>) -> bool {
        match self {
            Self::Leaf(id) => windows.contains_key(id),
            Self::Split { first, second, .. } => {
                first.has_windows(windows) && second.has_windows(windows)
            }
        }
    }

    fn build(
        &self,
        windows: &mut std::collections::HashMap<ObjectId, WindowData>,
        area: Geometry,
    ) -> LayoutNode {
        match self {
            Self::Leaf(id) => LayoutNode::Window(windows.remove(id).expect("validated tile")),
            Self::Split {
                kind,
                coordinate,
                first,
                second,
                ..
            } => {
                let (a, b) = partition(area, *kind, *coordinate);
                LayoutNode::Container {
                    split_type: *kind,
                    ratio: ratio_at(area, *kind, *coordinate),
                    left_child: Box::new(first.build(windows, a)),
                    right_child: Box::new(second.build(windows, b)),
                }
            }
        }
    }
}

fn collect_current_windows(
    tree: &LayoutNode,
    windows: &mut std::collections::HashMap<ObjectId, WindowData>,
) {
    match tree {
        LayoutNode::Window(window) => {
            windows.insert(window.id.clone(), window.clone());
        }
        LayoutNode::Container {
            left_child,
            right_child,
            ..
        } => {
            collect_current_windows(left_child, windows);
            collect_current_windows(right_child, windows);
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DropEdge {
    Left,
    Right,
    Top,
    Bottom,
}

impl DropEdge {
    fn axis(self) -> SplitType {
        match self {
            Self::Left | Self::Right => SplitType::Vertical,
            Self::Top | Self::Bottom => SplitType::Horizontal,
        }
    }

    fn perpendicular_axis(self) -> SplitType {
        match self.axis() {
            SplitType::Vertical => SplitType::Horizontal,
            SplitType::Horizontal => SplitType::Vertical,
        }
    }

    fn leading(self) -> bool {
        matches!(self, Self::Left | Self::Top)
    }
}

fn make_split(kind: SplitType, ratio: f32, first: LayoutNode, second: LayoutNode) -> LayoutNode {
    LayoutNode::Container {
        split_type: kind,
        ratio,
        left_child: Box::new(first),
        right_child: Box::new(second),
    }
}

fn output_drop_edges(
    (x, y): (i32, i32),
    area: Geometry,
    output: Geometry,
    corner_snap: bool,
) -> (Option<DropEdge>, Option<DropEdge>) {
    if x < output.x || x >= output.x + output.w || y < output.y || y >= output.y + output.h {
        return (None, None);
    }
    // Measure from the tiling area so reserved space such as the bar counts.
    let left = x - area.x;
    let right = area.x + area.w - 1 - x;
    let top = y - area.y;
    let bottom = area.y + area.h - 1 - y;
    let (side_distance, side) = if left <= right {
        (left, DropEdge::Left)
    } else {
        (right, DropEdge::Right)
    };
    let (end_distance, end) = if top <= bottom {
        (top, DropEdge::Top)
    } else {
        (bottom, DropEdge::Bottom)
    };
    if corner_snap && side_distance < 64.min(area.w / 4) && end_distance < 64.min(area.h / 4) {
        return (Some(side), Some(end));
    }
    (
        (side_distance < 32.min(area.w / 4)).then_some(side),
        (end_distance < 32.min(area.h / 4)).then_some(end),
    )
}

pub fn drop_edge(point: (i32, i32), tile: Geometry) -> Option<DropEdge> {
    if tile.w <= 0 || tile.h <= 0 {
        return None;
    }
    let x = (point.0 - tile.x) as f32 / tile.w as f32;
    let y = (point.1 - tile.y) as f32 / tile.h as f32;
    if !(0.0..1.0).contains(&x) || !(0.0..1.0).contains(&y) {
        return None;
    }
    [
        (x, DropEdge::Left),
        (1.0 - x, DropEdge::Right),
        (y, DropEdge::Top),
        (1.0 - y, DropEdge::Bottom),
    ]
    .into_iter()
    .filter(|(distance, _)| *distance < 0.25)
    .min_by(|a, b| a.0.total_cmp(&b.0))
    .map(|(_, edge)| edge)
}

pub fn split_on_drop(
    tree: &mut LayoutNode,
    area: Geometry,
    dragged: &ObjectId,
    target: &ObjectId,
    edge: DropEdge,
) -> bool {
    if dragged == target {
        return false;
    }
    let mut windows = std::collections::HashMap::new();
    collect_current_windows(tree, &mut windows);
    let Some(window) = windows.get(dragged).cloned() else {
        return false;
    };
    if !windows.contains_key(target) {
        return false;
    }
    let saved = TileSnapshot::capture(tree, area).build(&mut windows, area);
    let Some(mut layout) = LayoutNode::remove_at(saved, dragged) else {
        return false;
    };
    if !insert_at_edge(&mut layout, target, dragged, window, edge) {
        return false;
    }
    *tree = layout;
    true
}

fn insert_at_edge(
    tree: &mut LayoutNode,
    target: &ObjectId,
    dragged: &ObjectId,
    window: WindowData,
    edge: DropEdge,
) -> bool {
    if !tree.insert_at(target, window, edge.axis(), Some(0.5)) {
        return false;
    }
    if edge.leading() {
        LayoutNode::swap_windows(tree, dragged, target);
    }
    true
}

pub fn next_window_in_screen_order(
    windows: &mut [(ObjectId, Geometry)],
    current: Option<&ObjectId>,
) -> Option<ObjectId> {
    if windows.is_empty() {
        return None;
    }
    windows.sort_by_key(|(_, geometry)| (geometry.y, geometry.x));
    let index = current
        .and_then(|id| windows.iter().position(|(candidate, _)| candidate == id))
        .map_or(0, |index| (index + 1) % windows.len());
    Some(windows[index].0.clone())
}
