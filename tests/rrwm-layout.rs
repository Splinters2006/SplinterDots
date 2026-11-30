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
