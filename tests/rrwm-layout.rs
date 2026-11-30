// Build on its own with rustc --test. These mirror rrwm's layout data types.
type ObjectId = u32;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geometry {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}

#[derive(Clone, Copy, PartialEq)]
pub enum SplitType {
    Horizontal,
    Vertical,
}

#[derive(Clone)]
pub struct WindowData {
    id: ObjectId,
}

pub enum LayoutNode {
    Window(WindowData),
    Container {
        split_type: SplitType,
        ratio: f32,
        left_child: Box<Self>,
        right_child: Box<Self>,
    },
}

impl LayoutNode {
    fn remove_at(node: Self, target: &ObjectId) -> Option<Self> {
        match node {
            Self::Window(window) if window.id == *target => None,
            Self::Window(_) => Some(node),
            Self::Container {
                split_type,
                ratio,
                left_child,
                right_child,
            } => {
                match (
                    Self::remove_at(*left_child, target),
                    Self::remove_at(*right_child, target),
                ) {
                    (Some(left), Some(right)) => Some(Self::Container {
                        split_type,
                        ratio,
                        left_child: Box::new(left),
                        right_child: Box::new(right),
                    }),
                    (left, right) => left.or(right),
                }
            }
        }
    }

    fn insert_at(
        &mut self,
        target: &ObjectId,
        window: WindowData,
        axis: SplitType,
        ratio: Option<f32>,
    ) -> bool {
        match self {
            Self::Window(current) if current.id == *target => {
                *self = Self::Container {
                    split_type: axis,
                    ratio: ratio.unwrap_or(0.5),
                    left_child: Box::new(Self::Window(current.clone())),
                    right_child: Box::new(Self::Window(window)),
                };
                true
            }
            Self::Container {
                left_child,
                right_child,
                ..
            } => {
                left_child.insert_at(target, window.clone(), axis, ratio)
                    || right_child.insert_at(target, window, axis, ratio)
            }
            _ => false,
        }
    }

    fn swap_windows(tree: &mut Self, first: &ObjectId, second: &ObjectId) {
        match tree {
            Self::Window(window) if &window.id == first => window.id = *second,
            Self::Window(window) if &window.id == second => window.id = *first,
            Self::Container {
                left_child,
                right_child,
                ..
            } => {
                Self::swap_windows(left_child, first, second);
                Self::swap_windows(right_child, first, second);
            }
            _ => {}
        }
    }
}

include!("../src/rrwm-drag-resize.rs");

const OUTPUT: Geometry = Geometry {
    x: 0,
    y: 34,
    w: 1920,
    h: 1160,
};

fn window(id: u32) -> LayoutNode {
    LayoutNode::Window(WindowData { id })
}

fn split(width: i32, cut: i32, left: LayoutNode, right: LayoutNode) -> LayoutNode {
    LayoutNode::Container {
        split_type: SplitType::Vertical,
        ratio: (cut as f32 + 0.25) / width as f32,
        left_child: Box::new(left),
        right_child: Box::new(right),
    }
}

fn row(tree: &LayoutNode, width: i32) -> Vec<(u32, i32)> {
    match tree {
        LayoutNode::Window(data) => vec![(data.id, width)],
        LayoutNode::Container {
            ratio,
            left_child,
            right_child,
            ..
        } => {
            let cut = (width as f32 * ratio) as i32;
            [row(left_child, cut), row(right_child, width - cut)].concat()
        }
    }
}

#[test]
fn dragging_the_shared_divider_leaves_the_third_window_unchanged() {
    let cases = [
        split(
            1920,
            1510,
            split(1510, 450, window(1), window(2)),
            window(3),
        ),
        split(
            1920,
            450,
            window(1),
            split(1470, 1060, window(2), window(3)),
        ),
    ];
    for template in cases {
        let saved = TileArrangement::capture(&template, OUTPUT);
        for (target, edges) in [(2, RESIZE_RIGHT), (3, RESIZE_LEFT)] {
            let mut windows = std::collections::HashMap::new();
            collect_current_windows(&template, &mut windows);
            let mut tree = TileSnapshot::capture(&template, OUTPUT).build(&mut windows, OUTPUT);
            let mut resize = DragResize::new(edges);
            resize.apply(&mut tree, &target, OUTPUT, 80, 0);
            assert_eq!(row(&tree, OUTPUT.w), [(1, 450), (2, 1140), (3, 330)]);
            resize.apply(&mut tree, &target, OUTPUT, -80, 0);
            assert_eq!(row(&tree, OUTPUT.w), [(1, 450), (2, 980), (3, 490)]);
            resize.apply(&mut tree, &target, OUTPUT, 0, 0);
            assert_eq!(row(&tree, OUTPUT.w), [(1, 450), (2, 1060), (3, 410)]);
        }
        assert!(saved.root.matches(&template));
    }
}

#[test]
fn swapping_windows_in_a_row_keeps_their_widths() {
    let original = || {
        split(
            1920,
            690,
            split(690, 290, window(1), window(2)),
            split(1230, 710, window(3), window(4)),
        )
    };
    for (other, wanted) in [
        (2, vec![(2, 400), (1, 290), (3, 710), (4, 520)]),
        (4, vec![(4, 520), (2, 400), (3, 710), (1, 290)]),
    ] {
        let before = original();
        let saved = TileArrangement::capture(&before, OUTPUT);
        // Simulate the live tree after the drag temporarily floated and re-tiled window 1.
        let mut after = split(
            1920,
            700,
            window(2),
            split(1220, 300, window(4), split(920, 460, window(3), window(1))),
        );
        assert!(saved.restore(&mut after, OUTPUT, &1, Some(&other)));
        assert_eq!(row(&after, OUTPUT.w), wanted);
    }
}

#[test]
fn restoring_a_drag_keeps_windows_opened_during_the_drag() {
    let saved = TileArrangement::capture(&split(1920, 960, window(1), window(2)), OUTPUT);
    let mut live = split(1920, 960, window(1), split(960, 480, window(2), window(3)));
    let before = row(&live, OUTPUT.w);
    assert!(!saved.restore(&mut live, OUTPUT, &1, Some(&2)));
    assert_eq!(row(&live, OUTPUT.w), before);
}

#[test]
fn edge_drops_split_in_the_requested_direction() {
    let tile = Geometry {
        x: 100,
        y: 50,
        w: 600,
        h: 400,
    };
    assert_eq!(drop_edge((400, 250), tile), None);
    assert_eq!(drop_edge((99, 250), tile), None);
    for (point, edge, axis, expected_first) in [
        ((115, 250), DropEdge::Left, SplitType::Vertical, 1),
        ((680, 250), DropEdge::Right, SplitType::Vertical, 2),
        ((400, 65), DropEdge::Top, SplitType::Horizontal, 1),
        ((400, 430), DropEdge::Bottom, SplitType::Horizontal, 2),
    ] {
        assert_eq!(drop_edge(point, tile), Some(edge));
        let mut tree = split(1920, 960, window(1), window(2));
        assert!(split_on_drop(&mut tree, OUTPUT, &1, &2, edge));
        let LayoutNode::Container {
            split_type,
            left_child,
            ..
        } = tree
        else {
            panic!("missing split");
        };
        assert!(split_type == axis);
        assert!(matches!(*left_child, LayoutNode::Window(data) if data.id == expected_first));
    }
}

#[test]
fn sibling_edge_drops_rotate_the_pair_without_moving_the_neighbor() {
    let mut tree = split(
        1920,
        1200,
        split(1200, 480, window(1), window(2)),
        window(3),
    );
    for (point, edge, first, second) in [
        ((800, 55), DropEdge::Top, (1, (1, 40)), (2, (1, 500))),
        ((300, 1180), DropEdge::Bottom, (2, (1, 40)), (1, (1, 800))),
        ((20, 300), DropEdge::Left, (1, (1, 40)), (2, (500, 40))),
        ((1180, 300), DropEdge::Right, (2, (1, 40)), (1, (800, 40))),
    ] {
        let mut saved = TileArrangement::capture(&tree, OUTPUT);
        assert_eq!(saved.drop_target(point, &1), Some((2, Some(edge))));
        assert!(saved.orient_pair(&mut tree, OUTPUT, &1, &2, edge));
        let layout = TileArrangement::capture(&tree, OUTPUT);
        let (first_id, first_point) = first;
        let (second_id, second_point) = second;
        assert_eq!(
            layout.root.tile_at(OUTPUT, first_point).unwrap().0,
            &first_id
        );
        assert_eq!(
            layout.root.tile_at(OUTPUT, second_point).unwrap().0,
            &second_id
        );
        let (neighbor, area) = layout.root.tile_at(OUTPUT, (1600, 300)).unwrap();
        assert_eq!((*neighbor, area.x, area.w), (3, 1200, 720));
    }
}

#[test]
fn output_drops_rearrange_all_three_tiles() {
    let output = Geometry {
        y: 0,
        h: 1194,
        ..OUTPUT
    };
    for (dragged, point, expected) in [
        (
            2,
            (1300, 0),
            [
                (2, 0, 34, 1920, 386),
                (1, 0, 420, 1920, 387),
                (3, 0, 807, 1920, 387),
            ],
        ),
        (
            1,
            (600, 1193),
            [
                (2, 0, 34, 1920, 386),
                (3, 0, 420, 1920, 387),
                (1, 0, 807, 1920, 387),
            ],
        ),
        (
            3,
            (0, 900),
            [
                (3, 0, 34, 640, 1160),
                (1, 640, 34, 640, 1160),
                (2, 1280, 34, 640, 1160),
            ],
        ),
        (
            3,
            (1919, 900),
            [
                (1, 0, 34, 640, 1160),
                (2, 640, 34, 640, 1160),
                (3, 1280, 34, 640, 1160),
            ],
        ),
        (
            3,
            (1919, 1193),
            [
                (1, 0, 34, 960, 1160),
                (2, 960, 34, 960, 580),
                (3, 960, 614, 960, 580),
            ],
        ),
    ] {
        let mut tree = make_split(
            SplitType::Horizontal,
            0.5,
            split(1920, 960, window(1), window(2)),
            window(3),
        );
        let saved = TileArrangement::capture(&tree, OUTPUT);
        assert!(!saved.drop_on_output(&mut tree, OUTPUT, output, &dragged, (960, 900)));
        assert!(!saved.drop_on_output(&mut tree, OUTPUT, output, &dragged, (1925, 900)));
        assert!(saved.drop_on_output(&mut tree, OUTPUT, output, &dragged, point));
        let result = TileArrangement::capture(&tree, OUTPUT);
        let mut tiles = Vec::new();
        result.root.collect_positions(OUTPUT, &mut tiles);
        let actual: Vec<_> = tiles
            .iter()
            .map(|(id, tile)| (**id, tile.x, tile.y, tile.w, tile.h))
            .collect();
        assert_eq!(actual, expected, "drop at {point:?}");
    }
}

#[test]
fn window_focus_cycles_left_to_right_then_top_to_bottom() {
    let mut windows = [
        (3, Geometry { y: 614, ..OUTPUT }),
        (2, Geometry { x: 960, ..OUTPUT }),
        (1, OUTPUT),
    ];
    for (current, next) in [(None, 1), (Some(1), 2), (Some(2), 3), (Some(3), 1)] {
        assert_eq!(
            next_window_in_screen_order(&mut windows, current.as_ref()),
            Some(next)
        );
    }
    assert_eq!(next_window_in_screen_order(&mut [], None), None);
}

#[test]
fn perpendicular_screen_edge_pulls_one_window_out_of_a_straight_stack() {
    for (count, axis, point, moved_first) in [
        (3, SplitType::Horizontal, (1919, 500), false),
        (4, SplitType::Horizontal, (0, 500), true),
        (3, SplitType::Vertical, (800, 34), true),
        (4, SplitType::Vertical, (800, 1193), false),
    ] {
        let mut tree = (2..=count).fold(window(1), |stack, id| {
            make_split(axis, 0.5, stack, window(id))
        });
        let saved = TileArrangement::capture(&tree, OUTPUT);
        assert!(saved.drop_on_output(&mut tree, OUTPUT, OUTPUT, &2, point));
        let LayoutNode::Container {
            split_type,
            ratio,
            left_child,
            right_child,
        } = tree
        else {
            panic!("missing half-screen split");
        };
        assert!(split_type != axis);
        assert_eq!(ratio, 0.5);
        let (moved, stack) = if moved_first {
            (left_child, right_child)
        } else {
            (right_child, left_child)
        };
        assert!(matches!(*moved, LayoutNode::Window(data) if data.id == 2));
        let stack = TileArrangement::capture(&stack, OUTPUT);
        assert!(stack.root.is_linear(axis));
        let mut tiles = Vec::new();
        stack.root.collect_positions(OUTPUT, &mut tiles);
        let actual: Vec<_> = tiles.iter().map(|(id, _)| **id).collect();
        let expected: Vec<_> = (1..=count).filter(|id| *id != 2).collect();
        assert_eq!(actual, expected);
    }
}

#[test]
fn corner_drop_zone_extends_beyond_the_straight_edge_strips() {
    assert_eq!(
        output_drop_edges((1870, 1143), OUTPUT, OUTPUT, true),
        (Some(DropEdge::Right), Some(DropEdge::Bottom))
    );
    assert_eq!(
        output_drop_edges((50, 84), OUTPUT, OUTPUT, true),
        (Some(DropEdge::Left), Some(DropEdge::Top))
    );
    assert_eq!(
        output_drop_edges((1870, 500), OUTPUT, OUTPUT, true),
        (None, None)
    );
    assert_eq!(
        output_drop_edges((1890, 500), OUTPUT, OUTPUT, true),
        (Some(DropEdge::Right), None)
    );
}

#[test]
fn screen_edge_drop_splits_the_full_span_edge_tile_and_keeps_the_opposite_group() {
    for (edge, point) in [
        (DropEdge::Top, (800, 35)),
        (DropEdge::Bottom, (800, 1193)),
        (DropEdge::Left, (0, 550)),
        (DropEdge::Right, (1919, 550)),
    ] {
        let axis = edge.axis();
        let group_axis = edge.perpendicular_axis();
        let group = make_split(
            group_axis,
            0.5,
            make_split(group_axis, 0.5, window(2), window(3)),
            make_split(group_axis, 0.5, window(4), window(5)),
        );
        let (first, second) = if edge.leading() {
            (window(1), group)
        } else {
            (group, window(1))
        };
        let mut tree = make_split(axis, 0.5, first, second);
        let saved = TileArrangement::capture(&tree, OUTPUT);
        assert!(saved.drop_on_output(&mut tree, OUTPUT, OUTPUT, &3, point));

        let result = TileArrangement::capture(&tree, OUTPUT);
        let mut tiles = Vec::new();
        result.root.collect_positions(OUTPUT, &mut tiles);
        let ids: Vec<_> = tiles.iter().map(|(id, _)| **id).collect();
        let expected = if edge.leading() {
            [3, 1, 2, 4, 5]
        } else {
            [2, 4, 5, 1, 3]
        };
        assert_eq!(ids, expected, "{edge:?}");
        for (id, area) in tiles {
            let (start, span) = along(OUTPUT, axis);
            let (tile_start, tile_span) = along(area, axis);
            if *id == 1 || *id == 3 {
                assert_eq!(along(area, group_axis), along(OUTPUT, group_axis));
                assert_eq!(tile_span, span / 4);
            } else {
                assert_eq!(
                    tile_start,
                    if edge.leading() {
                        start + span / 2
                    } else {
                        start
                    }
                );
                assert_eq!(tile_span, span / 2);
            }
        }
    }
}
