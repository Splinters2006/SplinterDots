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
    horizontal: Option<(f32, f32)>,
    vertical: Option<(f32, f32)>,
    started: bool,
}

impl DragResize {
    pub fn new(edges: u32) -> Self {
        Self {
            edges,
            horizontal: None,
            vertical: None,
            started: false,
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
        if !self.started {
            self.horizontal = drag_split(
                tree,
                target,
                area,
                ResizeAxis::Horizontal,
                self.edges & RESIZE_LEFT != 0,
            )
            .map(|(ratio, span)| (*ratio, span));
            self.vertical = drag_split(
                tree,
                target,
                area,
                ResizeAxis::Vertical,
                self.edges & RESIZE_TOP != 0,
            )
            .map(|(ratio, span)| (*ratio, span));
            self.started = true;
        }

        for (axis, baseline, delta, leading) in [
            (
                ResizeAxis::Horizontal,
                self.horizontal,
                dx,
                self.edges & RESIZE_LEFT != 0,
            ),
            (
                ResizeAxis::Vertical,
                self.vertical,
                dy,
                self.edges & RESIZE_TOP != 0,
            ),
        ] {
            if let Some((initial, span)) = baseline {
                if let Some((ratio, _)) = drag_split(tree, target, area, axis, leading) {
                    // A positive pointer delta always moves the divider right or down.
                    *ratio = (initial + delta as f32 / span).clamp(0.05, 0.95);
                }
            }
        }
    }
}

fn drag_split<'a>(
    node: &'a mut LayoutNode,
    target: &ObjectId,
    area: Geometry,
    axis: ResizeAxis,
    leading: bool,
) -> Option<(&'a mut f32, f32)> {
    let LayoutNode::Container {
        split_type,
        ratio,
        left_child,
        right_child,
        ..
    } = node
    else {
        return None;
    };
    let left = drag_contains(left_child, target);
    let child = if left {
        left_child
    } else if drag_contains(right_child, target) {
        right_child
    } else {
        return None;
    };

    let mut child_area = area;
    let horizontal = *split_type == SplitType::Vertical;
    let span = if horizontal {
        let split = (area.w as f32 * *ratio) as i32;
        child_area.w = if left { split } else { area.w - split };
        area.w
    } else {
        let split = (area.h as f32 * *ratio) as i32;
        child_area.h = if left { split } else { area.h - split };
        area.h
    };
    let matches_axis = matches!(
        (horizontal, &axis),
        (true, ResizeAxis::Horizontal) | (false, ResizeAxis::Vertical)
    );
    // A tile in the first child touches the divider on its trailing edge.
    drag_split(child, target, child_area, axis, leading)
        .or_else(|| (matches_axis && left != leading && span > 0).then_some((ratio, span as f32)))
}

fn drag_contains(node: &LayoutNode, target: &ObjectId) -> bool {
    match node {
        LayoutNode::Window(window) => &window.id == target,
        LayoutNode::Container {
            left_child,
            right_child,
            ..
        } => drag_contains(left_child, target) || drag_contains(right_child, target),
    }
}
