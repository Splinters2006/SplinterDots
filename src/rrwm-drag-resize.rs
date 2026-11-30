// Appended to rrwm's layout module by bin/build-rrwm-hover.
#[derive(Default)]
pub struct DragResize {
    horizontal: Option<(f32, f32)>,
    vertical: Option<(f32, f32)>,
    started: bool,
}

impl DragResize {
    pub fn apply(
        &mut self,
        tree: &mut LayoutNode,
        target: &ObjectId,
        area: Geometry,
        dx: i32,
        dy: i32,
    ) {
        if !self.started {
            self.horizontal = drag_split(tree, target, area, ResizeAxis::Horizontal)
                .map(|(ratio, span)| (*ratio, span));
            self.vertical = drag_split(tree, target, area, ResizeAxis::Vertical)
                .map(|(ratio, span)| (*ratio, span));
            self.started = true;
        }

        for (axis, baseline, delta) in [
            (ResizeAxis::Horizontal, self.horizontal, dx),
            (ResizeAxis::Vertical, self.vertical, dy),
        ] {
            if let Some((initial, span)) = baseline {
                if let Some((ratio, _)) = drag_split(tree, target, area, axis) {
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
    drag_split(child, target, child_area, axis)
        .or_else(|| (matches_axis && span > 0).then_some((ratio, span as f32)))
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
