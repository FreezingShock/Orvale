//! Drawing the map: the tile meshes, clipped to any convex frame and turned with the player, the markers, the
//! fullscreen map and the minimap. Colours and type come in as a `Style`, so this file names no game.
use super::{Key, MapView};
use crate::menu::widgets::{self, Tone};
use egui::epaint::{Mesh, Vertex};
use egui::{Align2, Color32, Context, FontId, Id, Order, Pos2, Rect, Sense, Shape, Stroke, Vec2};
use terrane_core::map::{LEVELS, PX, TILE};
use terrane_ui::motion;

/// The map's colours and type.
#[derive(Clone, Debug)]
pub struct Style {
    /// Behind the map, and the plates.
    pub night: Color32,
    pub panel: Color32,
    pub shade: Color32,
    /// Thin outlines and inner rules.
    pub stroke: Color32,
    pub rule: Color32,
    /// The accent (the rim, north, the player).
    pub ember: Color32,
    pub cream: Color32,
    pub muted: Color32,
    /// Flat cloud, drawn where no tile has arrived yet.
    pub cloud: Color32,
    pub title: fn(f32) -> FontId,
    pub body: fn(f32) -> FontId,
}

/// What a map marker shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkerKind {
    /// The player: an arrow pointing where they face.
    Player,
    /// Another person (a townsperson, later another player): a small ringed dot.
    Person,
    /// A creature: a small dot.
    Creature,
    /// A place (a landmark, later a waypoint): a diamond.
    Place,
}

/// Something drawn over the map at a world position. The game fills the list; the map only draws it.
#[derive(Clone, Copy, Debug)]
pub struct Marker {
    pub x: f32,
    pub z: f32,
    /// Facing, in radians, 0 north and turning clockwise (east is a quarter turn). Players only.
    pub heading: f32,
    pub kind: MarkerKind,
    pub color: Color32,
}

/// Where the map is looked at from: the screen point the world centre sits on, the world column (x, z) there, points
/// per block, and the turn (radians; the map turns by `-heading` so the player's facing points up).
#[derive(Clone, Copy, Debug)]
pub struct Camera {
    pub origin: Pos2,
    pub center: [f32; 2],
    pub zoom: f32,
    pub turn: f32,
}

impl Camera {
    pub fn to_screen(&self, x: f32, z: f32) -> Pos2 {
        let (dx, dz) = (
            (x - self.center[0]) * self.zoom,
            (z - self.center[1]) * self.zoom,
        );
        let (s, c) = self.turn.sin_cos();
        self.origin + Vec2::new(dx * c - dz * s, dx * s + dz * c)
    }

    pub fn to_world(&self, p: Pos2) -> [f32; 2] {
        let d = p - self.origin;
        let (s, c) = (-self.turn).sin_cos();
        let (dx, dz) = (d.x * c - d.y * s, d.x * s + d.y * c);
        [
            self.center[0] + dx / self.zoom,
            self.center[1] + dz / self.zoom,
        ]
    }

    /// The map level whose texels are at least as fine as the screen's pixels at this zoom.
    pub fn level(&self, pixels_per_point: f32) -> u8 {
        let texels = PX as f32 / (self.zoom * pixels_per_point).max(1e-3);
        (texels.log2().floor().max(0.0) as u8).min(LEVELS - 1)
    }
}

/// The frame shapes of the minimap. All are convex, so the map is clipped to them exactly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame {
    /// A square with its corners cut, like the HUD buttons.
    Plate,
    Circle,
    Rounded,
    Hexagon,
    Octagon,
    Diamond,
}

impl Frame {
    pub const ALL: [Frame; 6] = [
        Frame::Plate,
        Frame::Circle,
        Frame::Rounded,
        Frame::Hexagon,
        Frame::Octagon,
        Frame::Diamond,
    ];

    pub fn from_index(i: u8) -> Frame {
        Self::ALL[(i as usize).min(Self::ALL.len() - 1)]
    }

    pub fn label(self) -> &'static str {
        match self {
            Frame::Plate => "Plate",
            Frame::Circle => "Circle",
            Frame::Rounded => "Rounded",
            Frame::Hexagon => "Hexagon",
            Frame::Octagon => "Octagon",
            Frame::Diamond => "Diamond",
        }
    }

    /// The outline in `rect`, clockwise on screen (y down), grown by `grow` points.
    pub fn outline(self, rect: Rect, grow: f32) -> Vec<Pos2> {
        let c = rect.center();
        let r = rect.width().min(rect.height()) / 2.0 + grow;
        let ring = |n: usize, phase: f32, rad: f32| -> Vec<Pos2> {
            (0..n)
                .map(|i| {
                    let a = phase + i as f32 / n as f32 * std::f32::consts::TAU;
                    c + Vec2::new(a.cos(), a.sin()) * rad
                })
                .collect()
        };
        match self {
            Frame::Circle => ring(64, 0.0, r),
            // Flat top and bottom, points left and right; sized so its flats touch the square's edges.
            Frame::Hexagon => ring(6, 0.0, r / (std::f32::consts::PI / 6.0).cos()),
            Frame::Octagon => ring(
                8,
                std::f32::consts::PI / 8.0,
                r / (std::f32::consts::PI / 8.0).cos(),
            ),
            Frame::Diamond => ring(4, -std::f32::consts::FRAC_PI_2, r * 1.2),
            Frame::Plate => {
                let k = r * 0.2 + grow * 0.4;
                let (l, t, rr, b) = (c.x - r, c.y - r, c.x + r, c.y + r);
                vec![
                    Pos2::new(l + k, t),
                    Pos2::new(rr - k, t),
                    Pos2::new(rr, t + k),
                    Pos2::new(rr, b - k),
                    Pos2::new(rr - k, b),
                    Pos2::new(l + k, b),
                    Pos2::new(l, b - k),
                    Pos2::new(l, t + k),
                ]
            }
            Frame::Rounded => {
                let rad = r * 0.28;
                let mut pts = Vec::new();
                for (cx, cy, a0) in [
                    (c.x + r - rad, c.y - r + rad, -90.0f32),
                    (c.x + r - rad, c.y + r - rad, 0.0),
                    (c.x - r + rad, c.y + r - rad, 90.0),
                    (c.x - r + rad, c.y - r + rad, 180.0),
                ] {
                    for k in 0..=6 {
                        let a = (a0 + k as f32 * 15.0).to_radians();
                        pts.push(Pos2::new(cx + rad * a.cos(), cy + rad * a.sin()));
                    }
                }
                pts
            }
        }
    }

    /// Where the compass letter for a direction sits on the frame's edge: `dir` is a unit screen vector from the
    /// centre. Found by walking out to the outline.
    pub fn edge(self, rect: Rect, dir: Vec2) -> Pos2 {
        let poly = self.outline(rect, 0.0);
        let c = rect.center();
        let mut best = c + dir * rect.width() / 2.0;
        let mut best_t = f32::MAX;
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if let Some(t) = ray_hit(c, dir, a, b) {
                if t < best_t {
                    best_t = t;
                    best = c + dir * t;
                }
            }
        }
        best
    }
}

fn ray_hit(o: Pos2, d: Vec2, a: Pos2, b: Pos2) -> Option<f32> {
    let e = b - a;
    let den = d.x * e.y - d.y * e.x;
    if den.abs() < 1e-6 {
        return None;
    }
    let w = a - o;
    let t = (w.x * e.y - w.y * e.x) / den;
    let u = (w.x * d.y - w.y * d.x) / den;
    (t > 0.0 && (0.0..=1.0).contains(&u)).then_some(t)
}

/// `subject` clipped to the convex polygon `clip` (Sutherland-Hodgman). Both in screen points; any winding.
pub fn clip_convex(subject: &[Pos2], clip: &[Pos2]) -> Vec<Pos2> {
    let area: f32 = (0..clip.len())
        .map(|i| {
            let (a, b) = (clip[i], clip[(i + 1) % clip.len()]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    let sign = area.signum();
    let inside =
        |p: Pos2, a: Pos2, b: Pos2| ((b - a).x * (p - a).y - (b - a).y * (p - a).x) * sign >= 0.0;
    let mut out: Vec<Pos2> = subject.to_vec();
    for i in 0..clip.len() {
        if out.is_empty() {
            break;
        }
        let (a, b) = (clip[i], clip[(i + 1) % clip.len()]);
        let input = std::mem::take(&mut out);
        for j in 0..input.len() {
            let (p, q) = (input[j], input[(j + 1) % input.len()]);
            let (pin, qin) = (inside(p, a, b), inside(q, a, b));
            if pin {
                out.push(p);
            }
            if pin != qin {
                // Where pq crosses the line ab.
                let (d, e) = (q - p, b - a);
                let den = d.x * e.y - d.y * e.x;
                if den.abs() > 1e-9 {
                    let t = ((a - p).x * e.y - (a - p).y * e.x) / den;
                    out.push(p + d * t);
                }
            }
        }
    }
    out
}

/// Draws the map tiles that `cam` sees, clipped to `clip`, multiplied by `tint`. `slot` names the view to the map
/// thread (0 minimap, 1 fullscreen). Where a tile has not arrived, a coarser one stands in, or flat cloud.
pub fn paint_tiles(
    painter: &egui::Painter,
    view: &mut MapView,
    cam: &Camera,
    clip: &[Pos2],
    tint: Color32,
    cloud: Color32,
    slot: usize,
) {
    let ppp = painter.ctx().pixels_per_point();
    let level = cam.level(ppp);
    let span = (TILE << level) as f32;
    // The world box under the clip polygon.
    let (mut lo, mut hi) = ([f32::MAX; 2], [f32::MIN; 2]);
    for p in clip {
        let w = cam.to_world(*p);
        for k in 0..2 {
            lo[k] = lo[k].min(w[k]);
            hi[k] = hi[k].max(w[k]);
        }
    }
    let (t0x, t1x) = ((lo[0] / span).floor() as i32, (hi[0] / span).floor() as i32);
    let (t0z, t1z) = ((lo[1] / span).floor() as i32, (hi[1] / span).floor() as i32);
    let mut keys: Vec<Key> = Vec::new();
    for tz in t0z..=t1z {
        for tx in t0x..=t1x {
            keys.push((level, tx, tz));
        }
    }
    // Nearest the centre first, so the map fills from where the player looks.
    let mid = [(lo[0] + hi[0]) / 2.0 / span, (lo[1] + hi[1]) / 2.0 / span];
    keys.sort_by(|a, b| {
        let d = |k: &Key| (k.1 as f32 + 0.5 - mid[0]).powi(2) + (k.2 as f32 + 0.5 - mid[1]).powi(2);
        d(a).total_cmp(&d(b))
    });
    // The view also asks for the tiles one level coarser over the same ground. They are the fallback while this level's
    // tiles render (a zoom step would otherwise show bare cloud for a moment), and they are cheap: a quarter as many.
    let mut asked = keys.clone();
    if level + 1 < LEVELS {
        let mut parents: Vec<Key> = keys
            .iter()
            .map(|k| (level + 1, k.1.div_euclid(2), k.2.div_euclid(2)))
            .collect();
        parents.sort_unstable();
        parents.dedup();
        asked.extend(parents);
    }
    view.show(slot, asked);
    let mut flat: Vec<Vec<Pos2>> = Vec::new();
    let reveal = Some(painter.ctx().input(|i| i.time));
    for key in keys {
        let (x0, z0) = (key.1 as f32 * span, key.2 as f32 * span);
        let quad = [
            cam.to_screen(x0, z0),
            cam.to_screen(x0 + span, z0),
            cam.to_screen(x0 + span, z0 + span),
            cam.to_screen(x0, z0 + span),
        ];
        let poly = clip_convex(&quad, clip);
        if poly.len() < 3 {
            continue;
        }
        match view.texture(key) {
            Some((src, id)) => {
                let s = (TILE << src.0) as f32;
                let (sx, sz) = (src.1 as f32 * s, src.2 as f32 * s);
                // A tile just explored fades in over its cloud: the cloud thins as the ground comes through.
                let mut color = tint;
                if let Some(t) = reveal.and_then(|now| view.reveal(key, now)) {
                    if src == key {
                        let under = multiply(cloud, tint).gamma_multiply(1.0 - t);
                        painter.add(Shape::convex_polygon(poly.clone(), under, Stroke::NONE));
                        color = tint.gamma_multiply(t);
                    }
                }
                let mut mesh = Mesh::with_texture(id);
                for p in &poly {
                    let w = cam.to_world(*p);
                    mesh.vertices.push(Vertex {
                        pos: *p,
                        uv: Pos2::new((w[0] - sx) / s, (w[1] - sz) / s),
                        color,
                    });
                }
                for i in 1..poly.len() as u32 - 1 {
                    mesh.indices.extend_from_slice(&[0, i, i + 1]);
                }
                painter.add(Shape::mesh(mesh));
            }
            None => flat.push(poly),
        }
    }
    let cloud = multiply(cloud, tint);
    for poly in flat {
        painter.add(Shape::convex_polygon(poly, cloud, Stroke::NONE));
    }
    if view.revealing() {
        painter.ctx().request_repaint();
    }
}

/// `a` times `b`, channel by channel.
pub fn multiply(a: Color32, b: Color32) -> Color32 {
    let m = |x: u8, y: u8| ((x as u16 * y as u16 + 127) / 255) as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), a.a())
}

/// The daylight multiply as a colour (see `terrane_core::map::daylight`).
pub fn tint(light: [f32; 3]) -> Color32 {
    let c = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgb(c(light[0]), c(light[1]), c(light[2]))
}

/// Draws the markers that fall inside `clip`. The player is drawn last, on top.
pub fn paint_markers(
    painter: &egui::Painter,
    cam: &Camera,
    clip: &[Pos2],
    markers: &[Marker],
    style: &Style,
    size: f32,
) {
    let inside = |p: Pos2| {
        clip_convex(
            &[p, p + Vec2::new(0.01, 0.0), p + Vec2::new(0.0, 0.01)],
            clip,
        )
        .len()
            >= 3
    };
    let mut order: Vec<&Marker> = markers.iter().collect();
    order.sort_by_key(|m| m.kind == MarkerKind::Player);
    for m in order {
        let at = cam.to_screen(m.x, m.z);
        if !inside(at) {
            continue;
        }
        match m.kind {
            MarkerKind::Player => arrow(painter, at, m.heading + cam.turn, size, m.color, style),
            MarkerKind::Person => {
                painter.circle_filled(at + Vec2::new(0.0, 1.5), size * 0.42, style.shade);
                painter.circle(at, size * 0.36, m.color, Stroke::new(1.5_f32, style.cream));
            }
            MarkerKind::Creature => {
                painter.circle_filled(at, size * 0.26, m.color);
            }
            MarkerKind::Place => {
                let r = size * 0.45;
                let pts = vec![
                    at + Vec2::new(0.0, -r),
                    at + Vec2::new(r, 0.0),
                    at + Vec2::new(0.0, r),
                    at + Vec2::new(-r, 0.0),
                ];
                painter.add(Shape::convex_polygon(
                    pts,
                    m.color,
                    Stroke::new(1.5_f32, style.night),
                ));
            }
        }
    }
}

/// A named point on the map, such as a waypoint: a shape in its colour and, when asked, its name. The game fills the
/// list (`app/waypoints.rs`); the map only draws it, so this file names no game.
#[derive(Clone, Debug)]
pub struct Pin {
    pub x: f32,
    pub z: f32,
    pub color: Color32,
    pub shape: PinShape,
    pub label: String,
}

/// The shapes a pin can take. Each is drawn in code, with a dark outline so it reads on any tile.
impl PinShape {
    /// Every shape, in index order: `from_index` reads the same order.
    pub const ALL: [PinShape; 6] = [
        PinShape::Diamond,
        PinShape::Square,
        PinShape::Triangle,
        PinShape::Star,
        PinShape::Flag,
        PinShape::Ring,
    ];

    /// The shape at this index, wrapping past the end so any index gives a shape.
    pub fn from_index(i: u8) -> PinShape {
        Self::ALL[i as usize % Self::ALL.len()]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinShape {
    Diamond,
    Square,
    Triangle,
    Star,
    Flag,
    Ring,
}

/// Draws pins over a map. A pin outside the clip is skipped. Its name, when `labels` is set and the name's
/// anchor is inside the clip, sits to its right on a small dark plate.
pub fn paint_pins(
    painter: &egui::Painter,
    cam: &Camera,
    clip: &[Pos2],
    pins: &[Pin],
    style: &Style,
    size: f32,
    labels: bool,
) {
    let inside = |p: Pos2| {
        clip_convex(
            &[p, p + Vec2::new(0.01, 0.0), p + Vec2::new(0.0, 0.01)],
            clip,
        )
        .len()
            >= 3
    };
    let outline = Stroke::new(1.2_f32, style.night);
    let r = size * 0.5;
    for pin in pins {
        let at = cam.to_screen(pin.x, pin.z);
        if !inside(at) {
            continue;
        }
        match pin.shape {
            PinShape::Diamond => {
                let pts = vec![
                    at + Vec2::new(0.0, -r),
                    at + Vec2::new(r, 0.0),
                    at + Vec2::new(0.0, r),
                    at + Vec2::new(-r, 0.0),
                ];
                painter.add(Shape::convex_polygon(pts, pin.color, outline));
            }
            PinShape::Square => {
                let rect = Rect::from_center_size(at, Vec2::splat(r * 1.7));
                painter.rect(rect, 0.0, pin.color, outline, egui::StrokeKind::Outside);
            }
            PinShape::Triangle => {
                let pts = vec![
                    at + Vec2::new(0.0, -r),
                    at + Vec2::new(r, r * 0.8),
                    at + Vec2::new(-r, r * 0.8),
                ];
                painter.add(Shape::convex_polygon(pts, pin.color, outline));
            }
            PinShape::Star => {
                let pts: Vec<Pos2> = (0..10)
                    .map(|i| {
                        let a =
                            -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                        let k = if i % 2 == 0 { r } else { r * 0.45 };
                        at + Vec2::new(a.cos(), a.sin()) * k
                    })
                    .collect();
                painter.add(Shape::convex_polygon(pts, pin.color, outline));
            }
            PinShape::Flag => {
                let pole = [at + Vec2::new(-r * 0.5, r), at + Vec2::new(-r * 0.5, -r)];
                painter.line_segment(pole, Stroke::new(1.6_f32, style.cream));
                let pts = vec![
                    at + Vec2::new(-r * 0.5, -r),
                    at + Vec2::new(r, -r * 0.45),
                    at + Vec2::new(-r * 0.5, 0.05 * r),
                ];
                painter.add(Shape::convex_polygon(pts, pin.color, outline));
            }
            PinShape::Ring => {
                painter.circle(at, r * 0.8, style.night, Stroke::new(2.2_f32, pin.color));
            }
        }
        if labels && !pin.label.is_empty() {
            let anchor = at + Vec2::new(r + 5.0, 0.0);
            if !inside(anchor) {
                continue;
            }
            let galley = painter.layout_no_wrap(pin.label.clone(), (style.body)(12.0), style.cream);
            let size = galley.size();
            let top_left = anchor - Vec2::new(0.0, size.y * 0.5);
            let plate =
                Rect::from_min_size(top_left - Vec2::new(4.0, 2.0), size + Vec2::new(8.0, 4.0));
            painter.rect(
                plate,
                0.0,
                style.night.gamma_multiply(0.82),
                Stroke::new(1.0_f32, pin.color.gamma_multiply(0.8)),
                egui::StrokeKind::Outside,
            );
            painter.galley(top_left, galley, style.cream);
        }
    }
}

/// The player's arrow: an arrowhead with a notched tail, outlined in cream, with a shade under it.
pub fn arrow(
    painter: &egui::Painter,
    at: Pos2,
    heading: f32,
    size: f32,
    fill: Color32,
    style: &Style,
) {
    let (s, c) = heading.sin_cos();
    let pt = |x: f32, y: f32| at + Vec2::new(x * c - y * s, x * s + y * c) * size;
    let pts = [
        pt(0.0, -1.0),
        pt(0.62, 0.72),
        pt(0.0, 0.38),
        pt(-0.62, 0.72),
    ];
    // The shade and the fill go as two triangles each: the arrow's outline is not convex.
    let off = Vec2::new(1.5, 2.5);
    for (tri, col) in [
        ([pts[0] + off, pts[1] + off, pts[2] + off], style.shade),
        ([pts[0] + off, pts[2] + off, pts[3] + off], style.shade),
        ([pts[0], pts[1], pts[2]], fill),
        ([pts[0], pts[2], pts[3]], fill),
    ] {
        painter.add(Shape::convex_polygon(tri.to_vec(), col, Stroke::NONE));
    }
    painter.add(Shape::closed_line(
        pts.to_vec(),
        Stroke::new(1.5_f32, style.cream),
    ));
}

/// A heading from a look direction (x east, z south): 0 north, clockwise.
pub fn heading(forward_x: f32, forward_z: f32) -> f32 {
    forward_x.atan2(-forward_z)
}

/// The fullscreen map's state, kept between frames.
#[derive(Clone, Debug)]
pub struct Full {
    pub open: bool,
    /// The world column at the centre of the screen.
    pub center: [f32; 2],
    /// Points per block.
    pub zoom: f32,
    /// Keep the player in the middle. Dragging turns it off; recentring turns it back on.
    pub follow: bool,
    /// Wheel notches waiting to zoom (up is in). The app's wheel handler adds them, so the map reads one source.
    pub wheel: f32,
    /// How far the open animation has got, 0 (closed) to 1 (open). It runs back to 0 after `open` is cleared, so
    /// the map shrinks back to the middle of the screen before it is gone.
    pub anim: f32,
    /// The world (x, z) under the last right click: the spot the context menu acts on.
    pub menu_at: Option<[f32; 2]>,
    /// Where the menu opened on screen, while it is open.
    pub menu_px: Option<Pos2>,
    /// The menu's rectangle on screen last frame, for the press-outside check.
    pub menu_rect: Option<Rect>,
}

impl Default for Full {
    fn default() -> Self {
        Self {
            open: false,
            center: [0.0; 2],
            zoom: 2.0,
            follow: true,
            wheel: 0.0,
            anim: 0.0,
            menu_at: None,
            menu_px: None,
            menu_rect: None,
        }
    }
}

/// Width of the right-click menu, in points, and the height of its header.
const MENU_WIDTH: f32 = 200.0;
const MENU_HEAD: f32 = 30.0;
/// What the right-click menu asked for this frame.
enum MenuAction {
    Pick(MapPick),
    Centre,
}

/// The right-click menu, in the plate style (the chat and command box look): a bevelled panel, a gold coordinate
/// header, and rows with a gold bar on the hovered one. Returns the action picked and the panel's rectangle.
fn menu_body(ui: &mut egui::Ui, at: [f32; 2]) -> (Option<MenuAction>, Rect) {
    use crate::menu::look::{body_font, display_font};
    use crate::menu::plate;
    use crate::menu::plate::palette as theme;
    let items: [(&str, MenuAction); 3] = [
        ("Teleport here", MenuAction::Pick(MapPick::Teleport(at))),
        ("Set home here", MenuAction::Pick(MapPick::SetHome(at))),
        ("Centre map here", MenuAction::Centre),
    ];
    let (rect, _) = ui.allocate_exact_size(
        Vec2::new(
            MENU_WIDTH,
            MENU_HEAD + plate::ROW * items.len() as f32 + 8.0,
        ),
        Sense::hover(),
    );
    let p = ui.painter_at(rect);
    plate::panel(&p, rect, 1.0);
    p.text(
        Pos2::new(rect.left() + plate::INSET, rect.top() + MENU_HEAD * 0.5),
        Align2::LEFT_CENTER,
        format!("{}, {}", at[0].floor() as i32, at[1].floor() as i32),
        display_font(17.0),
        plate::col(theme::EMBER, 1.0),
    );
    p.line_segment(
        [
            Pos2::new(rect.left() + 12.0, rect.top() + MENU_HEAD),
            Pos2::new(rect.right() - 12.0, rect.top() + MENU_HEAD),
        ],
        egui::Stroke::new(1.0, plate::col(theme::RULE, 1.0)),
    );
    let mut action = None;
    let mut picked = None;
    for (i, (label, act)) in items.into_iter().enumerate() {
        let row = Rect::from_min_size(
            Pos2::new(
                rect.left() + 6.0,
                rect.top() + MENU_HEAD + 4.0 + i as f32 * plate::ROW,
            ),
            Vec2::new(rect.width() - 12.0, plate::ROW - 4.0),
        );
        let resp = ui.interact(row, ui.id().with(("map_menu_row", i)), Sense::click());
        let hot = resp.hovered();
        if hot {
            p.rect_filled(row, 0.0, plate::col(theme::HAZE, 1.0));
            p.rect_filled(
                Rect::from_min_size(row.min, Vec2::new(plate::BAR, row.height())),
                0.0,
                plate::col(theme::EMBER, 1.0),
            );
        }
        let color = if hot { theme::CREAM } else { theme::MUTED };
        p.text(
            Pos2::new(row.left() + plate::INSET, row.center().y),
            Align2::LEFT_CENTER,
            label,
            body_font(18.0),
            plate::col(color, 1.0),
        );
        if resp.clicked() {
            picked = Some(act);
        }
    }
    if let Some(a) = picked {
        action = Some(a);
    }
    (action, rect)
}

/// What the fullscreen map's right-click menu asked for. The app acts on it (teleport and home are game rules).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MapPick {
    /// Move the player to this world (x, z) column, standing on its surface.
    Teleport([f32; 2]),
    /// Make this world (x, z) column the home point.
    SetHome([f32; 2]),
}

/// What the fullscreen map reports back each frame.
#[derive(Default)]
pub struct FullOut {
    /// The player clicked Close.
    pub close: bool,
    /// The player picked a menu item.
    pub pick: Option<MapPick>,
}

/// Zoom limits of the fullscreen map, in points per block.
pub const FULL_ZOOM: (f32, f32) = (0.1, 12.0);

/// What the fullscreen map's numbers say: the top line and the footer.
pub struct FullInfo<'a> {
    pub player: [f32; 3],
    pub biome: &'a str,
    /// Chunk columns explored, shown in the top line.
    pub explored: usize,
    /// The map key's label, for the footer.
    pub key: &'a str,
    pub light: [f32; 3],
    /// The named points to draw (waypoints on the map), with their names.
    pub pins: &'a [Pin],
}

/// Draws the fullscreen map over the whole screen and handles its drag, scroll, keys and right-click menu. Returns what the player
/// asked for: Close, or a menu pick.
pub fn fullscreen(
    ctx: &Context,
    view: &mut MapView,
    style: &Style,
    info: &FullInfo,
    markers: &[Marker],
) -> FullOut {
    let screen = ctx.content_rect();
    let mut out = FullOut::default();
    // The map unravels out of the middle of the screen when it opens and folds back into it when it closes. Input
    // works only once it has fully opened, so a closing map ignores keys and drags.
    let dt = ctx.input(|i| i.stable_dt).min(0.1);
    view.full.anim = if view.full.open {
        (view.full.anim + dt / motion::BASE).min(1.0)
    } else {
        (view.full.anim - dt / motion::CLOSE).max(0.0)
    };
    if view.full.anim <= 0.0 {
        return out;
    }
    let grow = motion::out_cubic(view.full.anim);
    let shown = Rect::from_center_size(screen.center(), screen.size() * (0.3 + 0.7 * grow));
    // Input works as soon as the map is opening, so a click or a key is never dropped. A close during the open
    // reverses from wherever the animation has got to.
    let live = view.full.open;
    egui::Area::new(Id::new("world_map_full"))
        .fixed_pos(screen.min)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            let resp = ui.allocate_rect(screen, Sense::click_and_drag());
            let painter = ui.painter_at(screen);
            painter.rect_filled(shown, 0.0, style.night);
            painter.rect_stroke(
                shown,
                0.0,
                Stroke::new(2.0, style.shade.gamma_multiply(0.8)),
                egui::StrokeKind::Inside,
            );
            if view.full.follow {
                view.full.center = [info.player[0], info.player[2]];
            }
            // Drag pans; the wheel zooms about the pointer; Space comes back to the player; + and - zoom too.
            if live && resp.dragged() {
                let d = resp.drag_delta() / view.full.zoom;
                view.full.center[0] -= d.x;
                view.full.center[1] -= d.y;
                view.full.follow = false;
            }
            // The world border: the view stops panning at its edge.
            view.full.center = clamp_center(view.full.center);
            let scroll = std::mem::take(&mut view.full.wheel);
            let scroll = if live { scroll } else { 0.0 };
            let (plus, minus, space) = ui.input(|i| {
                (
                    i.key_pressed(egui::Key::Plus) || i.key_pressed(egui::Key::Equals),
                    i.key_pressed(egui::Key::Minus),
                    i.key_pressed(egui::Key::Space),
                )
            });
            let (plus, minus, space) = (live && plus, live && minus, live && space);
            let mut factor = (scroll * 0.15).exp();
            if plus {
                factor *= 1.5;
            }
            if minus {
                factor /= 1.5;
            }
            if factor != 1.0 {
                let pivot = ui
                    .input(|i| i.pointer.hover_pos())
                    .filter(|_| scroll != 0.0)
                    .unwrap_or(screen.center());
                let cam = Camera {
                    origin: screen.center(),
                    center: view.full.center,
                    zoom: view.full.zoom,
                    turn: 0.0,
                };
                let before = cam.to_world(pivot);
                view.full.zoom = (view.full.zoom * factor).clamp(FULL_ZOOM.0, FULL_ZOOM.1);
                let after = Camera {
                    zoom: view.full.zoom,
                    ..cam
                }
                .to_world(pivot);
                if scroll != 0.0 {
                    view.full.center[0] += before[0] - after[0];
                    view.full.center[1] += before[1] - after[1];
                    view.full.follow = false;
                }
            }
            if space {
                view.full.follow = true;
                view.full.center = [info.player[0], info.player[2]];
            }
            let cam = Camera {
                origin: screen.center(),
                center: view.full.center,
                zoom: view.full.zoom,
                turn: 0.0,
            };
            let frame = vec![
                shown.left_top(),
                shown.right_top(),
                shown.right_bottom(),
                shown.left_bottom(),
            ];
            let t = tint(info.light);
            paint_tiles(&painter, view, &cam, &frame, t, style.cloud, 1);
            paint_markers(&painter, &cam, &frame, markers, style, 16.0);
            paint_border(&painter, &cam, style);
            paint_pins(&painter, &cam, &frame, info.pins, style, 15.0, true);
            if view.full.anim >= 1.0 {
                out.close = bars(&painter, ui, screen, style, info, &cam);
            }
            // The right-click menu acts on the column under the click, so remember it when the click happens.
            let was_open = view.full.menu_px.is_some();
            if resp.secondary_clicked() {
                if let Some(p) = resp.interact_pointer_pos() {
                    view.full.menu_at = Some(cam.to_world(p));
                    view.full.menu_px = Some(p);
                }
            }
            if let (Some(px), Some(at)) = (view.full.menu_px, view.full.menu_at) {
                let (action, rect) = egui::Area::new(Id::new("world_map_menu"))
                    .fixed_pos(px)
                    .order(Order::Tooltip)
                    .show(ctx, |ui| menu_body(ui, at))
                    .inner;
                view.full.menu_rect = Some(rect);
                match action {
                    Some(MenuAction::Pick(pick_now)) => {
                        out.pick = Some(pick_now);
                        view.full.menu_px = None;
                    }
                    Some(MenuAction::Centre) => {
                        view.full.center = at;
                        view.full.follow = false;
                        view.full.menu_px = None;
                    }
                    None => {}
                }
                // Escape, or a press outside the menu, closes it. The press that opened it does not count.
                let (esc, pressed, pos) = ui.input(|i| {
                    (
                        i.key_pressed(egui::Key::Escape),
                        i.pointer.any_pressed(),
                        i.pointer.interact_pos(),
                    )
                });
                let inside = view
                    .full
                    .menu_rect
                    .zip(pos)
                    .is_some_and(|(r, p)| r.contains(p));
                if esc || (was_open && pressed && !inside) {
                    view.full.menu_px = None;
                }
            }
        });
    out
}

/// The top bar and the hint footer of the fullscreen map, in the plate style. Returns true on a click on Close.
fn bars(
    painter: &egui::Painter,
    ui: &mut egui::Ui,
    screen: Rect,
    style: &Style,
    info: &FullInfo,
    cam: &Camera,
) -> bool {
    let h = 40.0;
    let top = Rect::from_min_size(screen.min, Vec2::new(screen.width(), h));
    let bottom = Rect::from_min_max(Pos2::new(screen.left(), screen.bottom() - 34.0), screen.max);
    for r in [top, bottom] {
        painter.rect_filled(r, 0.0, style.night.gamma_multiply(0.92));
    }
    painter.line_segment(
        [top.left_bottom(), top.right_bottom()],
        Stroke::new(1.0_f32, style.rule),
    );
    painter.line_segment(
        [bottom.left_top(), bottom.right_top()],
        Stroke::new(1.0_f32, style.rule),
    );
    // A thin ember rule inside the top bar's edge: the plate style's lined border.
    painter.line_segment(
        [
            top.left_bottom() + Vec2::new(0.0, -3.0),
            top.right_bottom() + Vec2::new(0.0, -3.0),
        ],
        Stroke::new(1.0_f32, style.ember.gamma_multiply(0.35)),
    );
    let title = (style.title)(20.0);
    let body = (style.body)(16.0);
    let mut x = top.left() + 20.0;
    let y = top.center().y;
    let g = painter.text(
        Pos2::new(x, y),
        Align2::LEFT_CENTER,
        "World Map",
        title,
        style.ember,
    );
    x = g.right() + 22.0;
    let p = info.player;
    let line = format!(
        "{}   ·   {:.0}, {:.0}, {:.0}   ·   {} chunks explored",
        info.biome, p[0], p[1], p[2], info.explored
    );
    painter.text(
        Pos2::new(x, y),
        Align2::LEFT_CENTER,
        line,
        body.clone(),
        style.cream,
    );
    // The pointer's world column, on the right of the top bar.
    let pointer = ui.input(|i| i.pointer.hover_pos());
    let close_rect =
        Rect::from_center_size(Pos2::new(top.right() - 60.0, y), Vec2::new(92.0, 28.0));
    if let Some(at) = pointer.filter(|p| !top.contains(*p) && !bottom.contains(*p)) {
        let w = cam.to_world(at);
        painter.text(
            Pos2::new(close_rect.left() - 18.0, y),
            Align2::RIGHT_CENTER,
            format!("{:.0}, {:.0}", w[0].floor(), w[1].floor()),
            body.clone(),
            style.muted,
        );
    }
    let resp = ui.interact(close_rect, Id::new("world_map_close"), Sense::click());
    let hot = resp.hovered();
    let k = 6.0;
    let r = close_rect;
    let pts = vec![
        Pos2::new(r.left() + k, r.top()),
        Pos2::new(r.right() - k, r.top()),
        Pos2::new(r.right(), r.top() + k),
        Pos2::new(r.right(), r.bottom() - k),
        Pos2::new(r.right() - k, r.bottom()),
        Pos2::new(r.left() + k, r.bottom()),
        Pos2::new(r.left(), r.bottom() - k),
        Pos2::new(r.left(), r.top() + k),
    ];
    painter.add(Shape::convex_polygon(
        pts,
        if hot { style.panel } else { style.night },
        Stroke::new(1.0_f32, if hot { style.ember } else { style.stroke }),
    ));
    painter.text(
        r.center(),
        Align2::CENTER_CENTER,
        "Close",
        (style.title)(16.0),
        if hot { style.ember } else { style.cream },
    );
    let hints = format!(
        "Drag to pan   ·   Scroll or + and - to zoom   ·   Space to centre on you   ·   {} or Esc to close",
        info.key
    );
    painter.text(
        bottom.center(),
        Align2::CENTER_CENTER,
        hints,
        (style.body)(15.0),
        style.muted,
    );
    resp.clicked()
}

/// The view centre kept inside the world border, so the map cannot pan past the edge of the world.
fn clamp_center(c: [f32; 2]) -> [f32; 2] {
    let h = crate::worker::world_limit().half as f32;
    [c[0].clamp(-h, h), c[1].clamp(-h, h)]
}

/// Draws the world border as a line round the playable square, so the edge reads on the map.
fn paint_border(painter: &egui::Painter, cam: &Camera, style: &Style) {
    let h = crate::worker::world_limit().half as f32;
    let (a, b) = (cam.to_screen(-h, -h), cam.to_screen(h, h));
    painter.rect_stroke(
        Rect::from_two_pos(a, b),
        0.0,
        Stroke::new(2.0, style.shade),
        egui::StrokeKind::Middle,
    );
}

/// The minimap's settings and words, read fresh each frame.
pub struct MiniInfo<'a> {
    pub player: [f32; 3],
    pub biome: &'a str,
    pub light: [f32; 3],
    pub frame: Frame,
    /// Width of the frame, in points.
    pub size: f32,
    /// Blocks across the frame.
    pub span: f32,
    /// Turn the map with the player, so their facing is always up.
    pub rotate: bool,
    /// The named points to draw (waypoints on the map), with their names.
    pub pins: &'a [Pin],
}

/// Gap from the screen's top right corner to the minimap.
const MINI_EDGE: f32 = 16.0;

/// A chamfered rectangle, clockwise: the plate style's cut corners.
fn chamfer(r: Rect, k: f32) -> Vec<Pos2> {
    vec![
        Pos2::new(r.left() + k, r.top()),
        Pos2::new(r.right() - k, r.top()),
        Pos2::new(r.right(), r.top() + k),
        Pos2::new(r.right(), r.bottom() - k),
        Pos2::new(r.right() - k, r.bottom()),
        Pos2::new(r.left() + k, r.bottom()),
        Pos2::new(r.left(), r.bottom() - k),
        Pos2::new(r.left(), r.top() + k),
    ]
}

/// Where the minimap's frame goes: its square, moved in so the whole outline (rim included) stays `MINI_EDGE` from
/// the top and right of the screen. Shapes that reach past their square (hexagon, diamond) are moved in further.
pub fn mini_rect(screen: Rect, frame: Frame, size: f32) -> Rect {
    let rect = Rect::from_min_size(Pos2::ZERO, Vec2::splat(size));
    let poly = frame.outline(rect, MINI_RIM);
    let (mut lo, mut hi) = (Pos2::new(f32::MAX, f32::MAX), Pos2::new(f32::MIN, f32::MIN));
    for p in &poly {
        lo = lo.min(*p);
        hi = hi.max(*p);
    }
    let shift = Vec2::new(
        screen.right() - MINI_EDGE - hi.x,
        screen.top() + MINI_EDGE - lo.y,
    );
    rect.translate(shift)
}

/// How far the outer rim sits outside the map's edge.
const MINI_RIM: f32 = 5.0;

/// Draws the minimap in the top right: the same tiles as the fullscreen map, clipped to the chosen frame, with a
/// rim, compass letters on the edge (north in the accent), the markers, and a plate under it with the player's
/// coordinates and biome. Returns the space it took, so other things can sit below it.
pub fn minimap(
    ctx: &Context,
    view: &mut MapView,
    style: &Style,
    info: &MiniInfo,
    markers: &[Marker],
) -> Rect {
    let screen = ctx.content_rect();
    let rect = mini_rect(screen, info.frame, info.size);
    let player = markers
        .iter()
        .find(|m| m.kind == MarkerKind::Player)
        .map_or(0.0, |m| m.heading);
    let cam = Camera {
        origin: rect.center(),
        center: [info.player[0], info.player[2]],
        zoom: info.size / info.span.max(1.0),
        turn: if info.rotate { -player } else { 0.0 },
    };
    let mut used = rect;
    egui::Area::new(Id::new("world_map_mini"))
        .fixed_pos(screen.min)
        .order(Order::Background)
        .interactable(false)
        .show(ctx, |ui| {
            let painter = ui.painter_at(screen);
            let clip = info.frame.outline(rect, 0.0);
            let outer = info.frame.outline(rect, MINI_RIM);
            // The drop shadow, the dark bed (seen where no tile has come in yet), then the map.
            let shadow: Vec<Pos2> = outer.iter().map(|p| *p + Vec2::new(0.0, 3.0)).collect();
            painter.add(Shape::convex_polygon(
                shadow,
                style.shade.gamma_multiply(0.55),
                Stroke::NONE,
            ));
            painter.add(Shape::convex_polygon(
                outer.clone(),
                style.night,
                Stroke::NONE,
            ));
            let t = tint(info.light);
            paint_tiles(&painter, view, &cam, &clip, t, style.cloud, 0);
            // A soft shade just inside the edge, so the map sits down into its frame.
            painter.add(Shape::closed_line(
                info.frame.outline(rect, -1.5),
                Stroke::new(3.0_f32, style.shade.gamma_multiply(0.45)),
            ));
            // The rim: the map's edge, the dark band, then the thin accent line outside, as on the plates.
            painter.add(Shape::closed_line(
                clip.clone(),
                Stroke::new(1.0_f32, style.stroke),
            ));
            painter.add(Shape::closed_line(
                outer.clone(),
                Stroke::new(1.0_f32, style.ember.gamma_multiply(0.7)),
            ));
            paint_markers(&painter, &cam, &clip, markers, style, 10.0);
            paint_pins(&painter, &cam, &clip, info.pins, style, 9.0, true);
            // Compass letters on the rim. They turn with the map when it turns.
            let font = (style.title)(13.0);
            for (letter, angle) in [("N", 0.0f32), ("E", 90.0), ("S", 180.0), ("W", 270.0)] {
                let a = angle.to_radians() + cam.turn;
                let dir = Vec2::new(a.sin(), -a.cos());
                let at = info.frame.edge(rect, dir) + dir * (MINI_RIM * 0.5);
                let north = letter == "N";
                painter.circle(
                    at,
                    8.5,
                    style.night,
                    Stroke::new(1.0_f32, if north { style.ember } else { style.rule }),
                );
                painter.text(
                    at + Vec2::new(0.0, 0.5),
                    Align2::CENTER_CENTER,
                    letter,
                    font.clone(),
                    if north { style.ember } else { style.cream },
                );
            }
            // The plate under the map: coordinates, then the biome.
            let low = outer.iter().fold(rect.bottom(), |m, p| m.max(p.y));
            let width = rect.width().max(150.0);
            let plate = Rect::from_min_size(
                Pos2::new(rect.center().x - width / 2.0, low + 12.0),
                Vec2::new(width, 42.0),
            );
            let plate = plate.translate(Vec2::new(
                (screen.right() - MINI_EDGE - plate.right()).min(0.0),
                0.0,
            ));
            painter.add(Shape::convex_polygon(
                chamfer(plate.translate(Vec2::new(0.0, 2.0)), 6.0),
                style.shade.gamma_multiply(0.5),
                Stroke::NONE,
            ));
            painter.add(Shape::convex_polygon(
                chamfer(plate, 6.0),
                style.night.gamma_multiply(0.9),
                Stroke::new(1.0_f32, style.stroke),
            ));
            painter.add(Shape::closed_line(
                chamfer(plate.shrink(3.0), 4.5),
                Stroke::new(1.0_f32, style.ember.gamma_multiply(0.3)),
            ));
            let p = info.player;
            painter.text(
                Pos2::new(plate.center().x, plate.top() + 13.0),
                Align2::CENTER_CENTER,
                format!(
                    "{:.0}, {:.0}, {:.0}",
                    p[0].floor(),
                    p[1].floor(),
                    p[2].floor()
                ),
                (style.body)(14.0),
                style.cream,
            );
            painter.text(
                Pos2::new(plate.center().x, plate.top() + 30.0),
                Align2::CENTER_CENTER,
                info.biome,
                (style.body)(13.0),
                style.muted,
            );
            used = Rect::from_min_max(
                Pos2::new(plate.left().min(rect.left()), rect.top()),
                plate.max,
            );
        });
    used
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square(c: f32, r: f32) -> Vec<Pos2> {
        vec![
            Pos2::new(c - r, c - r),
            Pos2::new(c + r, c - r),
            Pos2::new(c + r, c + r),
            Pos2::new(c - r, c + r),
        ]
    }

    fn area(p: &[Pos2]) -> f32 {
        (0..p.len())
            .map(|i| {
                let (a, b) = (p[i], p[(i + 1) % p.len()]);
                a.x * b.y - b.x * a.y
            })
            .sum::<f32>()
            .abs()
            / 2.0
    }

    #[test]
    fn clipping_keeps_the_overlap() {
        let a = square(0.0, 10.0);
        let b = square(10.0, 10.0);
        assert!((area(&clip_convex(&a, &b)) - 100.0).abs() < 0.01);
        // Winding does not matter.
        let rev: Vec<Pos2> = b.iter().rev().copied().collect();
        assert!((area(&clip_convex(&a, &rev)) - 100.0).abs() < 0.01);
        // Apart: nothing.
        assert!(clip_convex(&a, &square(100.0, 5.0)).len() < 3);
    }

    #[test]
    fn camera_round_trips_with_a_turn() {
        let cam = Camera {
            origin: Pos2::new(400.0, 300.0),
            center: [120.0, -40.0],
            zoom: 3.0,
            turn: 0.7,
        };
        let p = cam.to_screen(133.0, -22.0);
        let w = cam.to_world(p);
        assert!((w[0] - 133.0).abs() < 1e-3 && (w[1] + 22.0).abs() < 1e-3);
        assert_eq!(cam.to_screen(120.0, -40.0), Pos2::new(400.0, 300.0));
    }

    #[test]
    fn the_level_follows_the_zoom() {
        let cam = |zoom| Camera {
            origin: Pos2::ZERO,
            center: [0.0; 2],
            zoom,
            turn: 0.0,
        };
        assert_eq!(cam(4.0).level(1.0), 0);
        assert_eq!(cam(1.0).level(2.0), 1);
        assert_eq!(cam(1.0).level(1.0), 2);
        assert_eq!(cam(0.05).level(1.0), LEVELS - 1);
    }

    #[test]
    fn every_frame_is_convex_and_holds_its_centre() {
        let r = Rect::from_center_size(Pos2::new(50.0, 50.0), Vec2::splat(80.0));
        for f in Frame::ALL {
            let poly = f.outline(r, 0.0);
            let tiny = [
                Pos2::new(50.0, 50.0),
                Pos2::new(50.1, 50.0),
                Pos2::new(50.0, 50.1),
            ];
            assert!(clip_convex(&tiny, &poly).len() >= 3, "{f:?}");
            let n = f.edge(r, Vec2::new(0.0, -1.0));
            assert!(n.y < 15.0 && n.y > 0.0, "{f:?} north at {n:?}");
        }
        assert_eq!(Frame::from_index(200), Frame::Diamond);
    }

    #[test]
    fn the_minimap_stays_on_screen_for_every_shape() {
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
        for f in Frame::ALL {
            let r = mini_rect(screen, f, 200.0);
            for p in f.outline(r, MINI_RIM) {
                assert!(p.x <= screen.right() - MINI_EDGE + 0.01, "{f:?}");
                assert!(p.y >= MINI_EDGE - 0.01, "{f:?}");
            }
            assert!((r.width() - 200.0).abs() < 1e-3);
        }
    }

    #[test]
    fn heading_is_clockwise_from_north() {
        assert!((heading(0.0, -1.0)).abs() < 1e-6);
        assert!((heading(1.0, 0.0) - std::f32::consts::FRAC_PI_2).abs() < 1e-6);
    }
}
