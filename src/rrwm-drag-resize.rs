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
        if !self.same_area(area) {
            return false;
        }
        let mut windows = std::collections::HashMap::new();
        collect_current_windows(tree, &mut windows);
        if windows.len() != self.root.len() || !self.root.has_windows(&windows) {
            // A window opened or closed during the drag. Keep the live tree.
            return false;
        }
        if let Some(target) = target {
            self.root.swap(dragged, target, area);
        }
        *tree = self.root.build(&mut windows, area);
        true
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
        self,
        windows: &mut std::collections::HashMap<ObjectId, WindowData>,
        area: Geometry,
    ) -> LayoutNode {
        match self {
            Self::Leaf(id) => LayoutNode::Window(windows.remove(&id).expect("validated tile")),
            Self::Split {
                kind,
                coordinate,
                first,
                second,
                ..
            } => {
                let (a, b) = partition(area, kind, coordinate);
                LayoutNode::Container {
                    split_type: kind,
                    ratio: ratio_at(area, kind, coordinate),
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
    let axis = match edge {
        DropEdge::Left | DropEdge::Right => SplitType::Vertical,
        DropEdge::Top | DropEdge::Bottom => SplitType::Horizontal,
    };
    if !layout.insert_at(target, window, axis, None) {
        return false;
    }
    if matches!(edge, DropEdge::Left | DropEdge::Top) {
        LayoutNode::swap_windows(&mut layout, dragged, target);
    }
    *tree = layout;
    true
}
