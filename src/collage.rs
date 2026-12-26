use image::{imageops, Rgba, RgbaImage};
use std::sync::OnceLock;

#[derive(Clone, Debug)]
pub struct CollageTemplate {
    pub count: u8,
    pub cells: Vec<Vec<(f32, f32)>>,
}

#[derive(Clone, Copy, Debug)]
pub struct CollageSlotTransform {
    pub pan_x: f32,
    pub pan_y: f32,
    pub zoom: f32,
}

impl Default for CollageSlotTransform {
    fn default() -> Self {
        Self {
            pan_x: 0.0,
            pan_y: 0.0,
            zoom: 1.0,
        }
    }
}

pub const COLLAGE_COUNTS: &[u8] = &[2, 3, 4, 5, 6, 7, 8, 9, 10];

pub fn all_templates() -> &'static [CollageTemplate] {
    static TEMPLATES: OnceLock<Vec<CollageTemplate>> = OnceLock::new();
    TEMPLATES.get_or_init(build_all_templates)
}

pub fn templates_for_count(count: u8) -> Vec<usize> {
    all_templates()
        .iter()
        .enumerate()
        .filter_map(|(idx, t)| {
            if count == 10 {
                (t.count >= 10).then_some(idx)
            } else {
                (t.count == count).then_some(idx)
            }
        })
        .collect()
}

pub fn template_by_index(idx: usize) -> &'static CollageTemplate {
    let all = all_templates();
    all.get(idx).unwrap_or(&all[0])
}

pub fn transform_point(x: f32, y: f32, rot: u8, flip_h: bool, flip_v: bool) -> (f32, f32) {
    let (mut px, mut py) = (x, y);
    if flip_h {
        px = 1.0 - px;
    }
    if flip_v {
        py = 1.0 - py;
    }
    match rot % 4 {
        1 => (1.0 - py, px),
        2 => (1.0 - px, 1.0 - py),
        3 => (py, 1.0 - px),
        _ => (px, py),
    }
}

pub fn cell_polygon_px_transformed(
    cell: &[(f32, f32)],
    canvas_w: f32,
    canvas_h: f32,
    margin_px: f32,
    rot: u8,
    flip_h: bool,
    flip_v: bool,
) -> Vec<(f32, f32)> {
    let iw = (canvas_w - margin_px * 2.0).max(1.0);
    let ih = (canvas_h - margin_px * 2.0).max(1.0);
    cell.iter()
        .map(|&(nx, ny)| {
            let (tx, ty) = transform_point(nx, ny, rot, flip_h, flip_v);
            (margin_px + tx * iw, margin_px + ty * ih)
        })
        .collect()
}

fn r(x0: f32, y0: f32, x1: f32, y1: f32) -> Vec<(f32, f32)> {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

fn grid_cells(cols: usize, rows: usize) -> Vec<Vec<(f32, f32)>> {
    let mut out = Vec::with_capacity(cols * rows);
    for ry in 0..rows {
        let y0 = ry as f32 / rows as f32;
        let y1 = (ry + 1) as f32 / rows as f32;
        for cx in 0..cols {
            let x0 = cx as f32 / cols as f32;
            let x1 = (cx + 1) as f32 / cols as f32;
            out.push(r(x0, y0, x1, y1));
        }
    }
    out
}

fn tilted_grid(cols: usize, rows: usize, skew_x: f32, skew_y: f32) -> Vec<Vec<(f32, f32)>> {
    let pt = |c: usize, rw: usize| -> (f32, f32) {
        let u = c as f32 / cols as f32;
        let v = rw as f32 / rows as f32;
        let x = if c == 0 || c == cols {
            u
        } else {
            (u + (v - 0.5) * skew_x).clamp(0.04, 0.96)
        };
        let y = if rw == 0 || rw == rows {
            v
        } else {
            (v + (u - 0.5) * skew_y).clamp(0.04, 0.96)
        };
        (x, y)
    };
    let mut out = Vec::with_capacity(cols * rows);
    for rw in 0..rows {
        for c in 0..cols {
            out.push(vec![
                pt(c, rw),
                pt(c + 1, rw),
                pt(c + 1, rw + 1),
                pt(c, rw + 1),
            ]);
        }
    }
    out
}

fn row_strips(row_counts: &[usize]) -> Vec<Vec<(f32, f32)>> {
    let rows = row_counts.len();
    let mut out = Vec::new();
    for (ri, &cnt) in row_counts.iter().enumerate() {
        let y0 = ri as f32 / rows as f32;
        let y1 = (ri + 1) as f32 / rows as f32;
        for ci in 0..cnt {
            let x0 = ci as f32 / cnt as f32;
            let x1 = (ci + 1) as f32 / cnt as f32;
            out.push(r(x0, y0, x1, y1));
        }
    }
    out
}

fn col_strips(col_counts: &[usize]) -> Vec<Vec<(f32, f32)>> {
    let cols = col_counts.len();
    let mut out = Vec::new();
    for (ci, &cnt) in col_counts.iter().enumerate() {
        let x0 = ci as f32 / cols as f32;
        let x1 = (ci + 1) as f32 / cols as f32;
        for ri in 0..cnt {
            let y0 = ri as f32 / cnt as f32;
            let y1 = (ri + 1) as f32 / cnt as f32;
            out.push(r(x0, y0, x1, y1));
        }
    }
    out
}

fn hero_rows(hero_h: f32, cols_below: usize, extra_rows: usize) -> Vec<Vec<(f32, f32)>> {
    let mut out = Vec::new();
    out.push(r(0.0, 0.0, 1.0, hero_h));
    let rem_h = 1.0 - hero_h;
    let total_r = extra_rows.max(1);
    for ri in 0..total_r {
        let y0 = hero_h + rem_h * ri as f32 / total_r as f32;
        let y1 = hero_h + rem_h * (ri + 1) as f32 / total_r as f32;
        for ci in 0..cols_below {
            let x0 = ci as f32 / cols_below as f32;
            let x1 = (ci + 1) as f32 / cols_below as f32;
            out.push(r(x0, y0, x1, y1));
        }
    }
    out
}

fn corner_quad_subgrid(
    sub_cols: usize,
    sub_rows: usize,
    qx: usize,
    qy: usize,
) -> Vec<Vec<(f32, f32)>> {
    let mut out = Vec::new();
    for y in 0..2 {
        for x in 0..2 {
            let bx0 = x as f32 * 0.5;
            let by0 = y as f32 * 0.5;
            let bx1 = bx0 + 0.5;
            let by1 = by0 + 0.5;
            if x == qx && y == qy {
                for sy in 0..sub_rows {
                    for sx in 0..sub_cols {
                        let sx0 = bx0 + 0.5 * sx as f32 / sub_cols as f32;
                        let sx1 = bx0 + 0.5 * (sx + 1) as f32 / sub_cols as f32;
                        let sy0 = by0 + 0.5 * sy as f32 / sub_rows as f32;
                        let sy1 = by0 + 0.5 * (sy + 1) as f32 / sub_rows as f32;
                        out.push(r(sx0, sy0, sx1, sy1));
                    }
                }
            } else {
                out.push(r(bx0, by0, bx1, by1));
            }
        }
    }
    out
}

fn quad_x_split(qx: usize, qy: usize) -> Vec<Vec<(f32, f32)>> {
    let mut out = Vec::new();
    for y in 0..2 {
        for x in 0..2 {
            let x0 = x as f32 * 0.5;
            let y0 = y as f32 * 0.5;
            let x1 = x0 + 0.5;
            let y1 = y0 + 0.5;
            let cx = x0 + 0.25;
            let cy = y0 + 0.25;
            if x == qx && y == qy {
                out.push(vec![(x0, y0), (x1, y0), (cx, cy)]);
                out.push(vec![(x1, y0), (x1, y1), (cx, cy)]);
                out.push(vec![(x1, y1), (x0, y1), (cx, cy)]);
                out.push(vec![(x0, y1), (x0, y0), (cx, cy)]);
            } else {
                out.push(r(x0, y0, x1, y1));
            }
        }
    }
    out
}

fn diamond_frame_8() -> Vec<Vec<(f32, f32)>> {
    vec![
        vec![(0.0, 0.0), (0.5, 0.0), (0.0, 0.5)],
        vec![(0.5, 0.0), (1.0, 0.0), (1.0, 0.5)],
        vec![(1.0, 0.5), (1.0, 1.0), (0.5, 1.0)],
        vec![(0.0, 0.5), (0.5, 1.0), (0.0, 1.0)],
        vec![(0.5, 0.0), (0.75, 0.25), (0.5, 0.5), (0.25, 0.25)],
        vec![(0.75, 0.25), (1.0, 0.5), (0.75, 0.75), (0.5, 0.5)],
        vec![(0.5, 0.5), (0.75, 0.75), (0.5, 1.0), (0.25, 0.75)],
        vec![(0.25, 0.25), (0.5, 0.5), (0.25, 0.75), (0.0, 0.5)],
    ]
}

fn starburst_8() -> Vec<Vec<(f32, f32)>> {
    let c = (0.5, 0.5);
    let ring = [
        (0.0, 0.0),
        (0.5, 0.0),
        (1.0, 0.0),
        (1.0, 0.5),
        (1.0, 1.0),
        (0.5, 1.0),
        (0.0, 1.0),
        (0.0, 0.5),
    ];
    (0..8)
        .map(|i| vec![c, ring[i], ring[(i + 1) % 8]])
        .collect()
}

fn triangle_lattice(cols: usize, rows: usize) -> Vec<Vec<(f32, f32)>> {
    let mut out = Vec::new();
    for ry in 0..rows {
        let y0 = ry as f32 / rows as f32;
        let y1 = (ry + 1) as f32 / rows as f32;
        for cx in 0..cols {
            let x0 = cx as f32 / cols as f32;
            let x1 = (cx + 1) as f32 / cols as f32;
            let mx = (x0 + x1) * 0.5;
            if ry % 2 == 0 {
                out.push(vec![(x0, y1), (mx, y0), (x1, y1)]);
                if cx == 0 {
                    out.push(vec![(0.0, y0), (mx, y0), (x0, y1)]);
                }
                if cx + 1 < cols {
                    out.push(vec![(mx, y0), (x1 + 0.5 / cols as f32, y0), (x1, y1)]);
                } else {
                    out.push(vec![(mx, y0), (1.0, y0), (x1, y1)]);
                }
            } else {
                out.push(vec![(x0, y0), (x1, y0), (mx, y1)]);
                if cx == 0 {
                    out.push(vec![(0.0, y0), (mx, y1), (0.0, y1)]);
                }
                if cx + 1 < cols {
                    out.push(vec![(mx, y1), (x1, y0), (x1 + 0.5 / cols as f32, y1)]);
                } else {
                    out.push(vec![(mx, y1), (1.0, y0), (1.0, y1)]);
                }
            }
        }
    }
    out
}

fn quad_diag_2x2(slash: bool) -> Vec<Vec<(f32, f32)>> {
    let mut out = Vec::new();
    for y in 0..2 {
        for x in 0..2 {
            let x0 = x as f32 * 0.5;
            let y0 = y as f32 * 0.5;
            let x1 = x0 + 0.5;
            let y1 = y0 + 0.5;
            if slash {
                out.push(vec![(x0, y0), (x1, y0), (x0, y1)]);
                out.push(vec![(x1, y0), (x1, y1), (x0, y1)]);
            } else {
                out.push(vec![(x0, y0), (x1, y0), (x1, y1)]);
                out.push(vec![(x0, y0), (x1, y1), (x0, y1)]);
            }
        }
    }
    out
}

fn push(out: &mut Vec<CollageTemplate>, count: u8, cells: Vec<Vec<(f32, f32)>>) {
    out.push(CollageTemplate { count, cells });
}

fn push_static(out: &mut Vec<CollageTemplate>, count: u8, cells: &[&[(f32, f32)]]) {
    out.push(CollageTemplate {
        count,
        cells: cells.iter().map(|c| c.to_vec()).collect(),
    });
}

fn build_all_templates() -> Vec<CollageTemplate> {
    let mut out = Vec::new();

    // =========================================================================
    // 2 photos (18 templates)
    // =========================================================================
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.5), (0.0, 0.5)],
            &[(0.0, 0.5), (1.0, 0.5), (1.0, 1.0), (0.0, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.45), (0.0, 0.55)],
            &[(0.0, 0.55), (1.0, 0.45), (1.0, 1.0), (0.0, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.62), (0.0, 0.72)],
            &[(0.0, 0.72), (1.0, 0.62), (1.0, 1.0), (0.0, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (0.5, 0.0), (0.5, 1.0), (0.0, 1.0)],
            &[(0.5, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (0.46, 0.0), (0.54, 1.0), (0.0, 1.0)],
            &[(0.46, 0.0), (1.0, 0.0), (1.0, 1.0), (0.54, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (0.68, 0.0), (0.60, 1.0), (0.0, 1.0)],
            &[(0.68, 0.0), (1.0, 0.0), (1.0, 1.0), (0.60, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.30), (0.0, 0.70)],
            &[(0.0, 0.70), (1.0, 0.30), (1.0, 1.0), (0.0, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (0.72, 0.0), (0.28, 1.0), (0.0, 1.0)],
            &[(0.72, 0.0), (1.0, 0.0), (1.0, 1.0), (0.28, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (0.48, 1.0), (0.0, 1.0)],
            &[(1.0, 0.0), (1.0, 1.0), (0.48, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)],
            &[(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0, 0.48),
                (0.66, 0.48),
                (0.50, 0.60),
                (0.34, 0.48),
                (0.0, 0.48),
            ],
            &[
                (0.0, 0.48),
                (0.34, 0.48),
                (0.50, 0.60),
                (0.66, 0.48),
                (1.0, 0.48),
                (1.0, 1.0),
                (0.0, 1.0),
            ],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[
                (0.0, 0.0),
                (0.46, 0.0),
                (0.55, 0.25),
                (0.45, 0.50),
                (0.55, 0.75),
                (0.46, 1.0),
                (0.0, 1.0),
            ],
            &[
                (0.46, 0.0),
                (1.0, 0.0),
                (1.0, 1.0),
                (0.46, 1.0),
                (0.55, 0.75),
                (0.45, 0.50),
                (0.55, 0.25),
            ],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0, 0.46),
                (0.75, 0.56),
                (0.50, 0.44),
                (0.25, 0.56),
                (0.0, 0.46),
            ],
            &[
                (0.0, 0.46),
                (0.25, 0.56),
                (0.50, 0.44),
                (0.75, 0.56),
                (1.0, 0.46),
                (1.0, 1.0),
                (0.0, 1.0),
            ],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0, 0.60),
                (0.60, 0.60),
                (0.60, 1.0),
                (0.0, 1.0),
            ],
            &[(0.60, 0.60), (1.0, 0.60), (1.0, 1.0), (0.60, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0, 1.0),
                (0.40, 1.0),
                (0.40, 0.60),
                (0.0, 0.60),
            ],
            &[(0.0, 0.60), (0.40, 0.60), (0.40, 1.0), (0.0, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.34), (0.0, 0.34)],
            &[(0.0, 0.34), (1.0, 0.34), (1.0, 1.0), (0.0, 1.0)],
        ],
    );
    push_static(
        &mut out,
        2,
        &[
            &[(0.0, 0.0), (0.34, 0.0), (0.34, 1.0), (0.0, 1.0)],
            &[(0.34, 0.0), (1.0, 0.0), (1.0, 1.0), (0.34, 1.0)],
        ],
    );

    // =========================================================================
    // 3 photos (15 templates)
    // =========================================================================
    push(&mut out, 3, grid_cells(1, 3));
    push_static(
        &mut out,
        3,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.30), (0.0, 0.37)],
            &[(0.0, 0.37), (1.0, 0.30), (1.0, 0.63), (0.0, 0.70)],
            &[(0.0, 0.70), (1.0, 0.63), (1.0, 1.0), (0.0, 1.0)],
        ],
    );
    push_static(
        &mut out,
        3,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.40), (0.0, 0.25)],
            &[(0.0, 0.25), (1.0, 0.40), (1.0, 0.60), (0.0, 0.75)],
            &[(0.0, 0.75), (1.0, 0.60), (1.0, 1.0), (0.0, 1.0)],
        ],
    );
    push(&mut out, 3, grid_cells(3, 1));
    push_static(
        &mut out,
        3,
        &[
            &[(0.0, 0.0), (0.30, 0.0), (0.37, 1.0), (0.0, 1.0)],
            &[(0.30, 0.0), (0.63, 0.0), (0.70, 1.0), (0.37, 1.0)],
            &[(0.63, 0.0), (1.0, 0.0), (1.0, 1.0), (0.70, 1.0)],
        ],
    );
    push(&mut out, 3, row_strips(&[1, 2]));
    push(&mut out, 3, hero_rows(0.60, 2, 1));
    push_static(
        &mut out,
        3,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.55), (0.0, 0.45)],
            &[(0.0, 0.45), (0.50, 0.50), (0.50, 1.0), (0.0, 1.0)],
            &[(0.50, 0.50), (1.0, 0.55), (1.0, 1.0), (0.50, 1.0)],
        ],
    );
    push(&mut out, 3, col_strips(&[1, 2]));
    push_static(
        &mut out,
        3,
        &[
            &[(0.0, 0.0), (0.60, 0.0), (0.60, 1.0), (0.0, 1.0)],
            &[(0.60, 0.0), (1.0, 0.0), (1.0, 0.50), (0.60, 0.50)],
            &[(0.60, 0.50), (1.0, 0.50), (1.0, 1.0), (0.60, 1.0)],
        ],
    );
    push(&mut out, 3, col_strips(&[2, 1]));
    push_static(
        &mut out,
        3,
        &[
            &[(0.0, 0.0), (0.72, 0.0), (0.0, 0.72)],
            &[
                (0.72, 0.0),
                (1.0, 0.0),
                (1.0, 0.28),
                (0.28, 1.0),
                (0.0, 1.0),
                (0.0, 0.72),
            ],
            &[(1.0, 0.28), (1.0, 1.0), (0.28, 1.0)],
        ],
    );
    push_static(
        &mut out,
        3,
        &[
            &[(0.0, 0.0), (0.50, 0.0), (0.14, 1.0), (0.0, 1.0)],
            &[(0.50, 0.0), (0.86, 0.0), (0.50, 1.0), (0.14, 1.0)],
            &[(0.86, 0.0), (1.0, 0.0), (1.0, 1.0), (0.50, 1.0)],
        ],
    );
    push_static(
        &mut out,
        3,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (0.50, 0.50)],
            &[(0.0, 0.0), (0.50, 0.50), (0.0, 1.0)],
            &[(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.50, 0.50)],
        ],
    );
    push_static(
        &mut out,
        3,
        &[
            &[(0.62, 0.0), (1.0, 0.0), (1.0, 0.36), (0.62, 0.36)],
            &[(0.0, 0.64), (0.38, 0.64), (0.38, 1.0), (0.0, 1.0)],
            &[
                (0.0, 0.0),
                (0.62, 0.0),
                (0.62, 0.36),
                (1.0, 0.36),
                (1.0, 1.0),
                (0.38, 1.0),
                (0.38, 0.64),
                (0.0, 0.64),
            ],
        ],
    );

    // =========================================================================
    // 4 photos (15 templates)
    // =========================================================================
    push(&mut out, 4, grid_cells(1, 4));
    push(&mut out, 4, tilted_grid(1, 4, 0.0, -0.07));
    push(&mut out, 4, grid_cells(4, 1));
    push(&mut out, 4, tilted_grid(4, 1, -0.07, 0.0));
    push(&mut out, 4, grid_cells(2, 2));
    push(&mut out, 4, tilted_grid(2, 2, -0.08, 0.08));
    push(&mut out, 4, row_strips(&[1, 1, 2]));
    push(&mut out, 4, col_strips(&[1, 1, 2]));
    push(&mut out, 4, row_strips(&[1, 2, 1]));
    push(&mut out, 4, col_strips(&[1, 2, 1]));
    push_static(
        &mut out,
        4,
        &[
            &[(0.0, 0.0), (0.50, 0.0), (0.50, 0.38), (0.0, 0.38)],
            &[(0.0, 0.38), (0.50, 0.38), (0.50, 1.0), (0.0, 1.0)],
            &[(0.50, 0.0), (1.0, 0.0), (1.0, 0.62), (0.50, 0.62)],
            &[(0.50, 0.62), (1.0, 0.62), (1.0, 1.0), (0.50, 1.0)],
        ],
    );
    push(&mut out, 4, hero_rows(0.62, 3, 1));
    push_static(
        &mut out,
        4,
        &[
            &[(0.0, 0.0), (0.62, 0.0), (0.62, 1.0), (0.0, 1.0)],
            &[(0.62, 0.0), (1.0, 0.0), (1.0, 0.333), (0.62, 0.333)],
            &[(0.62, 0.333), (1.0, 0.333), (1.0, 0.667), (0.62, 0.667)],
            &[(0.62, 0.667), (1.0, 0.667), (1.0, 1.0), (0.62, 1.0)],
        ],
    );
    push_static(
        &mut out,
        4,
        &[
            &[(0.0, 0.0), (0.50, 0.0), (0.0, 0.50)],
            &[(0.50, 0.0), (1.0, 0.0), (0.0, 1.0), (0.0, 0.50)],
            &[(1.0, 0.0), (1.0, 0.50), (0.50, 1.0), (0.0, 1.0)],
            &[(1.0, 0.50), (1.0, 1.0), (0.50, 1.0)],
        ],
    );
    push_static(
        &mut out,
        4,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (0.50, 0.50)],
            &[(1.0, 0.0), (1.0, 1.0), (0.50, 0.50)],
            &[(1.0, 1.0), (0.0, 1.0), (0.50, 0.50)],
            &[(0.0, 1.0), (0.0, 0.0), (0.50, 0.50)],
        ],
    );

    // =========================================================================
    // 5 photos (12 templates)
    // =========================================================================
    push(&mut out, 5, grid_cells(1, 5));
    push(&mut out, 5, tilted_grid(1, 5, 0.0, -0.06));
    push(&mut out, 5, grid_cells(5, 1));
    push(&mut out, 5, tilted_grid(5, 1, -0.06, 0.0));
    push(&mut out, 5, col_strips(&[1, 1, 3]));
    push(&mut out, 5, row_strips(&[1, 1, 3]));
    push(&mut out, 5, row_strips(&[1, 3, 1]));
    push(&mut out, 5, row_strips(&[2, 1, 2]));
    push(&mut out, 5, col_strips(&[2, 1, 2]));
    push_static(
        &mut out,
        5,
        &[
            &[(0.0, 0.0), (0.56, 0.0), (0.48, 0.33), (0.0, 0.38)],
            &[(0.56, 0.0), (1.0, 0.0), (1.0, 0.28), (0.48, 0.33)],
            &[(0.0, 0.38), (1.0, 0.28), (1.0, 0.62), (0.0, 0.72)],
            &[(0.0, 0.72), (0.52, 0.67), (0.44, 1.0), (0.0, 1.0)],
            &[(0.52, 0.67), (1.0, 0.62), (1.0, 1.0), (0.44, 1.0)],
        ],
    );
    push(
        &mut out,
        5,
        vec![
            r(0.0, 0.0, 0.52, 1.0),
            r(0.52, 0.0, 0.76, 0.5),
            r(0.76, 0.0, 1.0, 0.5),
            r(0.52, 0.5, 0.76, 1.0),
            r(0.76, 0.5, 1.0, 1.0),
        ],
    );
    push_static(
        &mut out,
        5,
        &[
            &[(0.0, 0.0), (0.50, 0.0), (0.20, 0.50), (0.0, 0.50)],
            &[(0.50, 0.0), (1.0, 0.0), (1.0, 0.50), (0.80, 0.50)],
            &[(0.50, 0.14), (0.86, 0.50), (0.50, 0.86), (0.14, 0.50)],
            &[(0.0, 0.50), (0.20, 0.50), (0.50, 1.0), (0.0, 1.0)],
            &[(0.80, 0.50), (1.0, 0.50), (1.0, 1.0), (0.50, 1.0)],
        ],
    );

    // =========================================================================
    // 6 photos (15 templates) — PhotoScape X tab "6"
    // =========================================================================
    push(&mut out, 6, grid_cells(3, 2));
    push(&mut out, 6, tilted_grid(3, 2, -0.07, 0.06));
    push(&mut out, 6, grid_cells(2, 3));
    push(&mut out, 6, tilted_grid(2, 3, -0.06, -0.07));
    push(
        &mut out,
        6,
        vec![
            r(0.0, 0.0, 0.667, 0.667),
            r(0.667, 0.0, 1.0, 0.333),
            r(0.667, 0.333, 1.0, 0.667),
            r(0.0, 0.667, 0.333, 1.0),
            r(0.333, 0.667, 0.667, 1.0),
            r(0.667, 0.667, 1.0, 1.0),
        ],
    );
    push(&mut out, 6, row_strips(&[2, 1, 3]));
    push(&mut out, 6, col_strips(&[2, 1, 3]));
    push(&mut out, 6, row_strips(&[3, 1, 2]));
    push(&mut out, 6, col_strips(&[3, 1, 2]));
    push(&mut out, 6, row_strips(&[1, 3, 2]));
    push(&mut out, 6, row_strips(&[2, 2, 2]));
    push(&mut out, 6, hero_rows(0.55, 5, 1));
    push(
        &mut out,
        6,
        vec![
            vec![(0.0, 0.0), (0.5, 0.0), (0.5, 0.5), (0.0, 0.5)],
            vec![(0.5, 0.0), (1.0, 0.0), (0.5, 0.5)],
            vec![(1.0, 0.0), (1.0, 0.5), (0.5, 0.5)],
            vec![(0.0, 0.5), (0.5, 0.5), (0.5, 1.0), (0.0, 1.0)],
            vec![(0.5, 0.5), (1.0, 0.5), (0.5, 1.0)],
            vec![(1.0, 0.5), (1.0, 1.0), (0.5, 1.0)],
        ],
    );
    push_static(
        &mut out,
        6,
        &[
            &[(0.0, 0.0), (1.0, 0.0), (0.5, 0.5)],
            &[(0.0, 0.0), (0.5, 0.5), (0.0, 0.5)],
            &[(1.0, 0.0), (1.0, 0.5), (0.5, 0.5)],
            &[(0.0, 0.5), (0.5, 0.5), (0.0, 1.0)],
            &[(1.0, 0.5), (1.0, 1.0), (0.5, 0.5)],
            &[(0.0, 1.0), (0.5, 0.5), (1.0, 1.0)],
        ],
    );
    push(
        &mut out,
        6,
        vec![
            r(0.0, 0.0, 0.5, 0.667),
            r(0.5, 0.0, 1.0, 0.667),
            r(0.0, 0.667, 0.25, 1.0),
            r(0.25, 0.667, 0.5, 1.0),
            r(0.5, 0.667, 0.75, 1.0),
            r(0.75, 0.667, 1.0, 1.0),
        ],
    );

    // =========================================================================
    // 7 photos (12 templates) — PhotoScape X tab "7"
    // =========================================================================
    push(&mut out, 7, row_strips(&[3, 4]));
    push(
        &mut out,
        7,
        tilted_grid(3, 2, -0.06, 0.05)
            .into_iter()
            .take(3)
            .chain(tilted_grid(4, 2, -0.06, 0.05).into_iter().skip(4))
            .collect(),
    );
    push(&mut out, 7, row_strips(&[4, 3]));
    push(&mut out, 7, col_strips(&[3, 4]));
    push(&mut out, 7, corner_quad_subgrid(2, 2, 1, 1));
    push(&mut out, 7, corner_quad_subgrid(2, 2, 0, 0));
    push(&mut out, 7, row_strips(&[2, 3, 2]));
    push(&mut out, 7, col_strips(&[2, 3, 2]));
    push(&mut out, 7, row_strips(&[3, 1, 3]));
    push(&mut out, 7, row_strips(&[1, 3, 3]));
    push(&mut out, 7, hero_rows(0.50, 3, 2));
    push(&mut out, 7, quad_x_split(0, 1));

    // =========================================================================
    // 8 photos (12 templates) — PhotoScape X tab "8"
    // =========================================================================
    push(&mut out, 8, grid_cells(4, 2));
    push(&mut out, 8, tilted_grid(4, 2, -0.07, 0.06));
    push(&mut out, 8, grid_cells(2, 4));
    push(&mut out, 8, tilted_grid(2, 4, -0.06, -0.06));
    push(&mut out, 8, row_strips(&[2, 3, 3]));
    push(&mut out, 8, col_strips(&[2, 3, 3]));
    push(&mut out, 8, row_strips(&[3, 2, 3]));
    push(&mut out, 8, row_strips(&[1, 3, 4]));
    push(&mut out, 8, diamond_frame_8());
    push(&mut out, 8, starburst_8());
    push(&mut out, 8, quad_diag_2x2(true));
    push(&mut out, 8, quad_diag_2x2(false));

    // =========================================================================
    // 9 photos (10 templates) — PhotoScape X tab "9"
    // =========================================================================
    push(&mut out, 9, grid_cells(3, 3));
    push(&mut out, 9, tilted_grid(3, 3, -0.06, 0.06));
    push(&mut out, 9, tilted_grid(3, 3, 0.06, -0.06));
    push(
        &mut out,
        9,
        vec![
            r(0.0, 0.0, 0.25, 0.25),
            r(0.25, 0.0, 0.50, 0.25),
            r(0.50, 0.0, 0.75, 0.25),
            r(0.75, 0.0, 1.0, 0.25),
            r(0.0, 0.25, 1.0, 0.75),
            r(0.0, 0.75, 0.25, 1.0),
            r(0.25, 0.75, 0.50, 1.0),
            r(0.50, 0.75, 0.75, 1.0),
            r(0.75, 0.75, 1.0, 1.0),
        ],
    );
    push(&mut out, 9, hero_rows(0.50, 4, 2));
    push(&mut out, 9, row_strips(&[2, 4, 3]));
    push(&mut out, 9, col_strips(&[2, 4, 3]));
    push(&mut out, 9, row_strips(&[1, 4, 4]));
    push(&mut out, 9, row_strips(&[4, 1, 4]));
    push(
        &mut out,
        9,
        vec![
            r(0.0, 0.0, 0.5, 0.333),
            r(0.5, 0.0, 1.0, 0.333),
            r(0.0, 0.333, 0.25, 0.667),
            r(0.25, 0.333, 0.5, 0.667),
            r(0.5, 0.333, 0.75, 0.667),
            r(0.75, 0.333, 1.0, 0.667),
            r(0.0, 0.667, 0.333, 1.0),
            r(0.333, 0.667, 0.667, 1.0),
            r(0.667, 0.667, 1.0, 1.0),
        ],
    );

    // =========================================================================
    // 10+ photos (10, 12, 13, 14, 15, 16, 18, 20, 21, 25) — PhotoScape X tab "0"
    // =========================================================================
    // 10
    push(&mut out, 10, {
        let mut c = Vec::new();
        c.push(r(0.0, 0.0, 0.5, 0.5));
        for sy in 0..2 {
            for sx in 0..2 {
                c.push(r(
                    0.5 + sx as f32 * 0.25,
                    sy as f32 * 0.25,
                    0.75 + sx as f32 * 0.25,
                    0.25 + sy as f32 * 0.25,
                ));
            }
        }
        for sy in 0..2 {
            for sx in 0..2 {
                c.push(r(
                    sx as f32 * 0.25,
                    0.5 + sy as f32 * 0.25,
                    0.25 + sx as f32 * 0.25,
                    0.75 + sy as f32 * 0.25,
                ));
            }
        }
        c.push(r(0.5, 0.5, 1.0, 1.0));
        c
    });
    push(&mut out, 10, row_strips(&[2, 3, 5]));
    push(&mut out, 10, row_strips(&[5, 5]));
    push(&mut out, 10, col_strips(&[5, 5]));
    push(&mut out, 10, {
        let mut c = Vec::new();
        c.push(r(0.0, 0.0, 0.5, 0.5));
        c.push(r(0.5, 0.5, 1.0, 1.0));
        for &(bx, by) in &[(0.5, 0.0), (0.0, 0.5)] {
            let cx = bx + 0.25;
            let cy = by + 0.25;
            c.push(vec![(bx, by), (bx + 0.5, by), (cx, cy)]);
            c.push(vec![(bx + 0.5, by), (bx + 0.5, by + 0.5), (cx, cy)]);
            c.push(vec![(bx + 0.5, by + 0.5), (bx, by + 0.5), (cx, cy)]);
            c.push(vec![(bx, by + 0.5), (bx, by), (cx, cy)]);
        }
        c
    });
    push(&mut out, 10, triangle_lattice(2, 2));
    // 12
    push(&mut out, 12, grid_cells(4, 3));
    push(&mut out, 12, tilted_grid(4, 3, -0.05, 0.05));
    push(&mut out, 12, grid_cells(3, 4));
    // 13
    push(
        &mut out,
        13,
        corner_quad_subgrid(2, 2, 0, 1)
            .into_iter()
            .chain(std::iter::empty())
            .collect(),
    );
    // Replace 13 with clean 3+4+3+3 brick
    out.pop();
    push(&mut out, 13, row_strips(&[3, 4, 3, 3]));
    // 14
    push(&mut out, 14, row_strips(&[3, 4, 4, 3]));
    // 15
    push(&mut out, 15, grid_cells(5, 3));
    // 16
    push(&mut out, 16, grid_cells(4, 4));
    push(&mut out, 16, tilted_grid(4, 4, -0.04, 0.04));
    // 18
    push(&mut out, 18, grid_cells(6, 3));
    // 20
    push(&mut out, 20, grid_cells(5, 4));
    // 21
    push(&mut out, 21, row_strips(&[5, 6, 5, 5]));
    // 25
    push(&mut out, 25, grid_cells(5, 5));

    out
}

pub fn point_in_polygon(px: f32, py: f32, poly: &[(f32, f32)]) -> bool {
    let mut inside = false;
    let n = poly.len();
    if n < 3 {
        return false;
    }
    let mut j = n - 1;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[j];
        let intersect =
            ((yi > py) != (yj > py)) && (px < (xj - xi) * (py - yi) / ((yj - yi) + 1e-9) + xi);
        if intersect {
            inside = !inside;
        }
        j = i;
    }
    inside
}

fn dist_to_segment(px: f32, py: f32, ax: f32, ay: f32, bx: f32, by: f32) -> f32 {
    let dx = bx - ax;
    let dy = by - ay;
    let len2 = dx * dx + dy * dy;
    if len2 < 1e-8 {
        return ((px - ax).powi(2) + (py - ay).powi(2)).sqrt();
    }
    let t = (((px - ax) * dx + (py - ay) * dy) / len2).clamp(0.0, 1.0);
    let qx = ax + t * dx;
    let qy = ay + t * dy;
    ((px - qx).powi(2) + (py - qy).powi(2)).sqrt()
}

fn min_edge_distance(px: f32, py: f32, poly: &[(f32, f32)]) -> f32 {
    let n = poly.len();
    let mut d = f32::MAX;
    for i in 0..n {
        let (ax, ay) = poly[i];
        let (bx, by) = poly[(i + 1) % n];
        d = d.min(dist_to_segment(px, py, ax, ay, bx, by));
    }
    d
}

fn is_axis_aligned_rect(poly: &[(f32, f32)]) -> Option<(f32, f32, f32, f32)> {
    if poly.len() != 4 {
        return None;
    }
    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    let mut min_y = f32::MAX;
    let mut max_y = f32::MIN;
    for &(x, y) in poly {
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_y = min_y.min(y);
        max_y = max_y.max(y);
    }
    for &(x, y) in poly {
        let on_x = (x - min_x).abs() < 0.25 || (x - max_x).abs() < 0.25;
        let on_y = (y - min_y).abs() < 0.25 || (y - max_y).abs() < 0.25;
        if !(on_x && on_y) {
            return None;
        }
    }
    Some((min_x, min_y, max_x, max_y))
}

fn rounded_rect_alpha(
    px: f32,
    py: f32,
    min_x: f32,
    min_y: f32,
    max_x: f32,
    max_y: f32,
    radius: f32,
) -> f32 {
    let w = (max_x - min_x).max(0.0);
    let h = (max_y - min_y).max(0.0);
    let r = radius.clamp(0.0, w.min(h) * 0.5);
    let cx = (min_x + max_x) * 0.5;
    let cy = (min_y + max_y) * 0.5;
    let qx = (px - cx).abs() - (w * 0.5 - r);
    let qy = (py - cy).abs() - (h * 0.5 - r);
    let ox = qx.max(0.0);
    let oy = qy.max(0.0);
    let dist = (ox * ox + oy * oy).sqrt() + qx.max(qy).min(0.0) - r;
    (0.5 - dist).clamp(0.0, 1.0)
}

#[allow(clippy::too_many_arguments)]
pub fn compose_collage(
    template: &CollageTemplate,
    out_w: u32,
    out_h: u32,
    margin_px: f32,
    spacing_px: f32,
    round_px: f32,
    rot: u8,
    flip_h: bool,
    flip_v: bool,
    bg_color: [u8; 4],
    bg_opacity: f32,
    bg_pattern: crate::FillPattern,
    bg_pattern_color: [u8; 4],
    bg_pattern_scale: f32,
    images: &[Option<RgbaImage>],
    transforms: &[CollageSlotTransform],
    draw_empty_placeholders: bool,
) -> RgbaImage {
    let w = out_w.max(64);
    let h = out_h.max(64);
    let bg_a = ((bg_color[3] as f32 / 255.0) * bg_opacity.clamp(0.0, 1.0) * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    let bg = Rgba([bg_color[0], bg_color[1], bg_color[2], bg_a]);
    let mut canvas = RgbaImage::from_pixel(w, h, bg);
    if bg_pattern != crate::FillPattern::Solid {
        crate::fill_rgba_canvas_pattern(
            &mut canvas,
            bg_pattern,
            bg_color,
            bg_pattern_color,
            bg_opacity,
            bg_pattern_scale,
        );
    }

    let wf = w as f32;
    let hf = h as f32;
    let half_gap = (spacing_px * 0.5).max(0.0);

    for (idx, cell) in template.cells.iter().enumerate() {
        let poly = cell_polygon_px_transformed(cell, wf, hf, margin_px, rot, flip_h, flip_v);
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (wf, hf, 0.0f32, 0.0f32);
        for &(x, y) in &poly {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }

        let rect_opt = is_axis_aligned_rect(&poly);
        let x0 = min_x.floor().max(0.0) as u32;
        let y0 = min_y.floor().max(0.0) as u32;
        let x1 = max_x.ceil().min(wf) as u32;
        let y1 = max_y.ceil().min(hf) as u32;
        let bw = (max_x - min_x).max(1.0);
        let bh = (max_y - min_y).max(1.0);

        let src_opt = images.get(idx).and_then(|o| o.as_ref());
        let tf = transforms.get(idx).copied().unwrap_or_default();
        let zoom = tf.zoom.clamp(1.0, 4.0);

        let scaled = src_opt.map(|src| {
            let sw = src.width().max(1) as f32;
            let sh = src.height().max(1) as f32;
            let scale = (bw / sw).max(bh / sh) * zoom;
            let nw = (sw * scale).round().max(1.0) as u32;
            let nh = (sh * scale).round().max(1.0) as u32;
            imageops::resize(src, nw, nh, imageops::FilterType::Triangle)
        });

        let fill_color = if draw_empty_placeholders {
            if idx % 2 == 0 {
                Rgba([54, 60, 74, 210])
            } else {
                Rgba([46, 52, 66, 210])
            }
        } else {
            Rgba([0, 0, 0, 0])
        };

        for py in y0..y1 {
            let pyf = py as f32 + 0.5;
            for px in x0..x1 {
                let pxf = px as f32 + 0.5;

                let alpha = if let Some((rx0, ry0, rx1, ry1)) = rect_opt {
                    rounded_rect_alpha(
                        pxf,
                        pyf,
                        rx0 + half_gap,
                        ry0 + half_gap,
                        rx1 - half_gap,
                        ry1 - half_gap,
                        round_px,
                    )
                } else {
                    if !point_in_polygon(pxf, pyf, &poly) {
                        continue;
                    }
                    let d = min_edge_distance(pxf, pyf, &poly) - half_gap;
                    if d <= -0.5 {
                        continue;
                    }
                    (d + 0.5).clamp(0.0, 1.0)
                };

                if alpha <= 0.004 {
                    continue;
                }

                let src_px = if let Some(ref sc) = scaled {
                    let max_ox = ((sc.width() as f32 - bw) * 0.5).max(0.0);
                    let max_oy = ((sc.height() as f32 - bh) * 0.5).max(0.0);
                    let sx_f = (pxf - min_x) + max_ox - tf.pan_x * max_ox;
                    let sy_f = (pyf - min_y) + max_oy - tf.pan_y * max_oy;
                    let sx = (sx_f.round() as i32).clamp(0, sc.width() as i32 - 1) as u32;
                    let sy = (sy_f.round() as i32).clamp(0, sc.height() as i32 - 1) as u32;
                    *sc.get_pixel(sx, sy)
                } else {
                    if !draw_empty_placeholders {
                        continue;
                    }
                    fill_color
                };

                let sa = (src_px[3] as f32 / 255.0) * alpha;
                if sa <= 0.004 {
                    continue;
                }
                let dst = canvas.get_pixel_mut(px, py);
                let da = dst[3] as f32 / 255.0;
                let out_a = sa + da * (1.0 - sa);
                if out_a > 0.001 {
                    for c in 0..3 {
                        let s_c = src_px[c] as f32 / 255.0;
                        let d_c = dst[c] as f32 / 255.0;
                        let blended = (s_c * sa + d_c * da * (1.0 - sa)) / out_a;
                        dst[c] = (blended * 255.0).round().clamp(0.0, 255.0) as u8;
                    }
                    dst[3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                }
            }
        }
    }

    canvas
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_templates_have_matching_cell_counts_and_valid_coords() {
        for &count in COLLAGE_COUNTS {
            let list = templates_for_count(count);
            assert!(
                list.len() >= 10,
                "expected at least 10 templates for count {count}, got {}",
                list.len()
            );
            for idx in list {
                let t = template_by_index(idx);
                if count == 10 {
                    assert!(t.count >= 10);
                } else {
                    assert_eq!(t.count, count);
                }
                assert_eq!(
                    t.cells.len(),
                    t.count as usize,
                    "template idx {idx} expected {} cells, got {}",
                    t.count,
                    t.cells.len()
                );
                for cell in &t.cells {
                    assert!(cell.len() >= 3);
                    for &(x, y) in cell {
                        assert!((0.0..=1.0).contains(&x), "x={x} out of bounds in idx {idx}");
                        assert!((0.0..=1.0).contains(&y), "y={y} out of bounds in idx {idx}");
                    }
                }
            }
        }
    }

    #[test]
    fn compose_collage_renders_non_empty_canvas_with_transforms() {
        let t = template_by_index(templates_for_count(6)[0]);
        let img_a = RgbaImage::from_pixel(60, 40, Rgba([220, 40, 40, 255]));
        let imgs = vec![Some(img_a), None, None, None, None, None];
        let tfs = vec![CollageSlotTransform::default(); 6];
        let out = compose_collage(
            t,
            240,
            240,
            8.0,
            6.0,
            10.0,
            0,
            false,
            false,
            [255, 255, 255, 255],
            1.0,
            crate::FillPattern::Solid,
            [59, 130, 246, 255],
            36.0,
            &imgs,
            &tfs,
            true,
        );
        assert_eq!(out.width(), 240);
        assert_eq!(out.height(), 240);
        assert_eq!(out.get_pixel(40, 40)[0], 220);

        let flipped = compose_collage(
            t,
            240,
            240,
            8.0,
            6.0,
            10.0,
            0,
            true,
            false,
            [255, 255, 255, 255],
            1.0,
            crate::FillPattern::Solid,
            [59, 130, 246, 255],
            36.0,
            &imgs,
            &tfs,
            true,
        );
        assert_eq!(flipped.get_pixel(200, 40)[0], 220);
    }
}
