//! Assemble directed SWF edges for each fill, then stroke the outlines.
use swf::{ColorTransform, FillStyle, Shape, ShapeRecord, ShapeStyles};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

type Point = swf::Point<swf::Twips>;
#[derive(Clone, Copy)]
struct Edge {
    from: Point,
    control: Option<Point>,
    to: Point,
}

pub(super) struct Layer {
    path: Path,
    style: FillStyle,
    width: Option<f32>,
}

impl Layer {
    pub fn draw(&self, dst: &mut Pixmap, matrix: Transform, tint: ColorTransform) {
        self.render(dst, matrix, tint, None)
    }

    pub fn bitmap_id(&self) -> Option<u16> {
        if let FillStyle::Bitmap { id, .. } = self.style {
            Some(id)
        } else {
            None
        }
    }

    pub fn render(
        &self,
        dst: &mut Pixmap,
        matrix: Transform,
        tint: ColorTransform,
        image: Option<&Pixmap>,
    ) {
        let mut paint = Paint::default();

        let color = |c: swf::Color| {
            let c = &tint * c;
            tiny_skia::Color::from_rgba8(c.r, c.g, c.b, c.a)
        };
        match &self.style {
            FillStyle::Color(c) => paint.set_color(color(*c)),
            FillStyle::Bitmap {
                matrix: m,
                is_repeating,
                ..
            } => {
                let Some(image) = image else { return };
                let tr = Transform::from_row(
                    m.a.to_f32() / 20.,
                    m.b.to_f32() / 20.,
                    m.c.to_f32() / 20.,
                    m.d.to_f32() / 20.,
                    m.tx.to_pixels() as f32,
                    m.ty.to_pixels() as f32,
                );
                let mode = if *is_repeating {
                    tiny_skia::SpreadMode::Repeat
                } else {
                    tiny_skia::SpreadMode::Pad
                };
                paint.shader = tiny_skia::Pattern::new(
                    image.as_ref(),
                    mode,
                    tiny_skia::FilterQuality::Bilinear,
                    tint.a_multiply.to_f32().clamp(0., 1.),
                    tr,
                );
            }
            FillStyle::LinearGradient(g)
            | FillStyle::RadialGradient(g)
            | FillStyle::FocalGradient { gradient: g, .. } => {
                use tiny_skia::{GradientStop, LinearGradient, Point, RadialGradient, SpreadMode};
                let stops = g
                    .records
                    .iter()
                    .map(|r| GradientStop::new(f32::from(r.ratio) / 255., color(r.color)))
                    .collect();
                let m = g.matrix;
                let tr = Transform::from_row(
                    m.a.to_f32(),
                    m.b.to_f32(),
                    m.c.to_f32(),
                    m.d.to_f32(),
                    m.tx.to_pixels() as f32,
                    m.ty.to_pixels() as f32,
                );
                // SWF gradient coordinates extend 16384 twips from the origin.
                let r = 16384. / 20.;
                let shader = if matches!(self.style, FillStyle::LinearGradient(_)) {
                    LinearGradient::new(
                        Point::from_xy(-r, 0.),
                        Point::from_xy(r, 0.),
                        stops,
                        SpreadMode::Pad,
                        tr,
                    )
                } else {
                    let f = if let FillStyle::FocalGradient { focal_point, .. } = &self.style {
                        focal_point.to_f32()
                    } else {
                        0.
                    };
                    RadialGradient::new(
                        Point::from_xy(r * f, 0.),
                        Point::from_xy(0., 0.),
                        r,
                        stops,
                        SpreadMode::Pad,
                        tr,
                    )
                };
                let Some(shader) = shader else { return };
                paint.shader = shader;
            }
        }
        if let Some(width) = self.width {
            let stroke = Stroke {
                width,
                line_cap: LineCap::Round,
                line_join: LineJoin::Round,
                ..Default::default()
            };
            dst.stroke_path(&self.path, &paint, &stroke, matrix, None);
        } else {
            dst.fill_path(&self.path, &paint, FillRule::EvenOdd, matrix, None);
        }
    }
}

fn path(mut edges: Vec<Edge>, fill: bool) -> Option<Path> {
    let mut b = PathBuilder::new();
    while let Some(mut edge) = edges.pop() {
        let start = edge.from;
        b.move_to(start.x.to_pixels() as f32, start.y.to_pixels() as f32);
        loop {
            let x = edge.to.x.to_pixels() as f32;
            let y = edge.to.y.to_pixels() as f32;
            if let Some(c) = edge.control {
                b.quad_to(c.x.to_pixels() as f32, c.y.to_pixels() as f32, x, y);
            } else {
                b.line_to(x, y);
            }
            if edge.to == start {
                b.close();
                break;
            }
            let Some(i) = edges.iter().position(|e| e.from == edge.to) else {
                if fill {
                    b.close();
                }
                break;
            };
            edge = edges.swap_remove(i);
        }
    }
    b.finish()
}

fn flush(styles: &ShapeStyles, groups: &mut [Vec<Edge>], layers: &mut Vec<Layer>) {
    let fills = styles.fill_styles.iter().map(|c| (c, None));
    let lines = styles
        .line_styles
        .iter()
        .map(|l| (l.fill_style(), Some(l.width().to_pixels() as f32)));
    for ((style, width), edges) in fills.chain(lines).zip(groups) {
        if let Some(path) = path(std::mem::take(edges), width.is_none()) {
            layers.push(Layer {
                path,
                style: style.clone(),
                width,
            });
        }
    }
}

pub(super) fn compile(shape: &Shape) -> Vec<Layer> {
    let mut layers = Vec::new();
    let mut styles = &shape.styles;
    let mut groups = vec![Vec::new(); styles.fill_styles.len() + styles.line_styles.len()];
    let mut pos = Point::default();
    let mut active = [0; 3];
    for record in &shape.shape {
        let from = pos;
        let control = match record {
            ShapeRecord::StyleChange(s) => {
                if let Some(p) = s.move_to {
                    pos = p;
                }
                if let Some(next) = &s.new_styles {
                    flush(styles, &mut groups, &mut layers);
                    styles = next;
                    groups = vec![Vec::new(); styles.fill_styles.len() + styles.line_styles.len()];
                    active = [0; 3];
                }
                for (id, change) in
                    active
                        .iter_mut()
                        .zip([s.fill_style_0, s.fill_style_1, s.line_style])
                {
                    if let Some(v) = change {
                        *id = v as usize;
                    }
                }
                continue;
            }
            ShapeRecord::StraightEdge { delta } => {
                pos += *delta;
                None
            }
            ShapeRecord::CurvedEdge {
                control_delta,
                anchor_delta,
            } => {
                let c = pos + *control_delta;
                pos = c + *anchor_delta;
                Some(c)
            }
        };
        for (i, id) in active.into_iter().enumerate() {
            if id == 0 {
                continue;
            }
            let offset = if i == 2 { styles.fill_styles.len() } else { 0 };
            if let Some(group) = groups.get_mut(offset + id - 1) {
                group.push(if i == 0 {
                    Edge {
                        from: pos,
                        control,
                        to: from,
                    }
                } else {
                    Edge {
                        from,
                        control,
                        to: pos,
                    }
                });
            }
        }
    }
    flush(styles, &mut groups, &mut layers);
    layers
}
