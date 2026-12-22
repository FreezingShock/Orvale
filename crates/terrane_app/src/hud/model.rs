//! Every item's look, in the three places it shows: the icon in a bag or hotbar slot, the model spinning on the
//! ground as a drop, and the model held in the hand. All three come from one model per item (`orvale_core::item_look`),
//! so the grass in the hotbar is the grass on the ground is the grass in the fist.
//!
//! - Icons are baked once per item on the CPU (`icon_bake`) at 64 pixels and kept as egui textures. A block is seen
//!   from above at the classic three-quarter angle; a plant nearly side on, so its outline reads; a tool lies along
//!   the diagonal.
//! - A drop is the model at about a third of a block, with a rim in its rarity colour (`Frame::hull`), a fainter halo
//!   in its own colour outside that, and a pool of its own colour on the ground under it.
//! - A held item hangs from the fist of the right arm, first person and third, by a grip per kind of item.

use crate::actor::{Bx, Frame, Layer};
use crate::icon_bake::{self, View};
use egui::{Color32, Context, Mesh, Painter, Pos2, Rect, TextureHandle, TextureOptions};
use glam::{Mat4, Vec3};
use orvale_core::gameplay::inventory::Stack;
use orvale_core::gameplay::rarity;
use orvale_core::item_look::{self, Form, Look};
use orvale_core::theme;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};
use std::rc::Rc;
use terrane_core::moves::Beat;

/// Pixels along each edge of a baked icon. Drawn at about 34 points, so it stays sharp on a 2x screen.
pub const ICON_PX: usize = 64;

/// The colour a stack shows where a model cannot be drawn, and the colour of its glow.
pub fn colour(stack: &Stack) -> [u8; 3] {
    item_look::of(stack).glow
}

/// The cache key of a stack's look: its material key, or its gear key.
thread_local! {
    /// A capture aid (`hud_drops_rarity`): an item id shown at this rarity whatever it really is.
    static FORCE_RARITY: RefCell<HashMap<&'static str, rarity::Rarity>> = RefCell::new(HashMap::new());
}

/// Capture only: show drops of `item` at rarity `r`.
pub fn force_drop_rarity(item: &'static str, r: rarity::Rarity) {
    FORCE_RARITY.with(|m| m.borrow_mut().insert(item, r));
}

/// The rarity a drop of this stack shows.
fn drop_rarity(stack: &Stack) -> rarity::Rarity {
    if let Stack::Gear(g) = stack {
        if let Some(r) = FORCE_RARITY.with(|m| m.borrow().get(g.item).copied()) {
            return r;
        }
    }
    rarity::of(stack)
}

fn key(stack: &Stack) -> String {
    match stack {
        Stack::Material { key, .. } => format!("m:{key}"),
        // A book's cover and glow follow its enchant kind, so each look has its own icon (`book_forge`).
        Stack::Gear(g) if orvale_core::gameplay::book::is_book(g) => {
            format!(
                "g:{}:{:?}",
                g.item,
                orvale_core::gameplay::enchant::glint(g)
            )
        }
        // Rarity and the enchant look follow the piece, so two swords of different rarity or enchanting each get
        // their own drop outline and glint.
        Stack::Gear(g) => format!(
            "g:{}:{}:{}",
            g.item,
            drop_rarity(stack) as u8,
            enchant_shine_rgb_real(stack).is_some()
        ),
    }
}

/// A look's boxes, as the renderer and the icon baker take them.
pub fn boxes(look: &Look) -> Vec<Bx> {
    look.pieces
        .iter()
        .map(|p| Bx {
            min: p.min,
            max: p.max,
            rgb: p.rgb,
            glow: p.glow,
        })
        .collect()
}

/// How an icon looks at its item.
pub fn view(form: Form) -> View {
    match form {
        Form::Block => View {
            yaw: FRAC_PI_4,
            pitch: 0.55,
            roll: 0.0,
            fill: 0.86,
        },
        Form::Plant => View {
            yaw: 0.55,
            pitch: 0.22,
            roll: 0.0,
            fill: 0.94,
        },
        Form::Tool => View {
            yaw: 0.25,
            pitch: 0.12,
            roll: -FRAC_PI_4,
            fill: 0.98,
        },
        Form::Small => View {
            yaw: 0.6,
            pitch: 0.45,
            roll: 0.0,
            fill: 0.84,
        },
    }
}

/// A stack's icon as RGBA pixels, `ICON_PX` square.
pub fn icon_pixels(stack: &Stack) -> Vec<u8> {
    let look = item_look::of(stack);
    let mut v = view(look.form);
    // Ground cover (petals, leaf litter, moss) is wide and a few voxels thick. Side on it is a thin streak, so it is
    // shown from nearly above, where its spread reads. Decided from the shape, so new ground cover gets it for free.
    if look.form == Form::Plant {
        let (lo, hi) = item_look::bounds(&look.pieces);
        let flat = hi[1] - lo[1];
        if flat < 0.25 * (hi[0] - lo[0]).max(hi[2] - lo[2]) {
            v = View {
                yaw: 0.6,
                pitch: 0.95,
                roll: 0.0,
                fill: 0.9,
            };
        }
    }
    // Flour sacks and loaves lie on a surface, so they read best from nearly above (Nate, 16 Dec).
    if matches!(
        key(stack).as_str(),
        "m:orvale:wheat_flour"
            | "m:orvale:barley_flour"
            | "m:orvale:wheat_bread"
            | "m:orvale:barley_bread"
    ) {
        v.pitch = 1.0;
    }
    icon_bake::bake(&boxes(&look), ICON_PX, v, Some(theme::NIGHT))
}

/// A stack's icon texture, baked the first time it is asked for and kept in its egui context. Each context has its own
/// texture ids, so the handle is kept there and not in a process-wide cache: a handle from one context can name a
/// different texture in another.
pub fn texture(ctx: &Context, stack: &Stack) -> TextureHandle {
    let k = key(stack);
    let id = egui::Id::unique(("item-icon", k.as_str()));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    let px = icon_pixels(stack);
    let image = egui::ColorImage::from_rgba_unmultiplied([ICON_PX, ICON_PX], &px);
    let t = ctx.load_texture(format!("item-{k}"), image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

/// A white copy of a stack's icon alpha, baked the first time the icon shimmers. The shimmer's light is masked by it.
fn mask_texture(ctx: &Context, stack: &Stack) -> TextureHandle {
    let k = key(stack);
    let id = egui::Id::unique(("item-icon-mask", k.as_str()));
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(id)) {
        return t;
    }
    let mut px = icon_pixels(stack);
    for q in px.chunks_exact_mut(4) {
        q[0] = 255;
        q[1] = 255;
        q[2] = 255;
    }
    let image = egui::ColorImage::from_rgba_unmultiplied([ICON_PX, ICON_PX], &px);
    let t = ctx.load_texture(format!("item-mask-{k}"), image, TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, t.clone()));
    t
}

/// The lowest rarity that sparkles in a slot (Nate's pick, 12 Dec: Rare and above).
const SPARKLE_FROM: rarity::Rarity = rarity::Rarity::Rare;

/// What the icon polish draws for a stack, from its data: any enchanted piece shimmers, Rare and above sparkles in its
/// rarity colour (more stars for higher rarity). Nothing is listed per item, so new items get it with no work.
pub fn fx_wants(stack: &Stack) -> super::icon_fx::Wants {
    use orvale_core::gameplay::rarity::Rarity;
    let enchanted =
        matches!(stack, Stack::Gear(g) if orvale_core::gameplay::enchant::glint(g).is_some());
    let (outline, glint) = shine_parts();
    let rar = rarity::of(stack);
    let sparkles = (rar >= SPARKLE_FROM).then(|| {
        let n = match rar {
            Rarity::Rare => 2,
            Rarity::Epic => 3,
            _ => 4,
        };
        (rar.colour(), n)
    });
    super::icon_fx::Wants {
        shimmer: enchanted && glint,
        outline: enchanted && outline,
        rgb: rar.colour(),
        sparkles,
    }
}

/// Paints a stack's icon into `rect`, then the icon polish over it (enchant shimmer, rarity sparkles; see
/// `icon_fx`). The polish is read from the stack, so every item gets it.
pub fn paint_icon(p: &Painter, rect: Rect, stack: &Stack) {
    let w = fx_wants(stack);
    if w.outline && super::icon_fx::enabled() && rect.width() >= 18.0 {
        super::icon_fx::outline(p, rect, mask_texture(p.ctx(), stack).id(), w.rgb);
    }
    let t = texture(p.ctx(), stack);
    p.image(
        t.id(),
        rect,
        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
        Color32::WHITE,
    );
    super::icon_fx::decorate(p, rect, w, &key(stack), || {
        mask_texture(p.ctx(), stack).id()
    });
}

/// Paints a stack's icon centred at `centre`, `half` points from the middle to an edge, turned by `tilt` radians.
pub fn paint_icon_turned(p: &Painter, centre: Pos2, half: f32, tilt: f32, stack: &Stack) {
    let t = texture(p.ctx(), stack);
    let (s, c) = tilt.sin_cos();
    let corner = |x: f32, y: f32| centre + egui::vec2(x * c - y * s, x * s + y * c) * half;
    let mut mesh = Mesh::with_texture(t.id());
    let uv = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let at = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
    for i in 0..4 {
        mesh.vertices.push(egui::epaint::Vertex {
            pos: corner(at[i].0, at[i].1),
            uv: Pos2::new(uv[i].0, uv[i].1),
            color: Color32::WHITE,
        });
    }
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    p.add(egui::Shape::mesh(mesh));
}

/// How big a drop is drawn, in blocks per model block (a model is about one block across).
fn drop_size(form: Form) -> f32 {
    match form {
        Form::Block => 0.3,
        Form::Plant => 0.48,
        Form::Tool => 0.5,
        Form::Small => 0.4,
    }
}

/// Width of the rarity rim round a drop, in blocks.
const RIM: f32 = 0.022;
/// Width of the halo of the item's own colour outside the rim, in blocks.
const HALO: f32 = 0.06;

/// Most model boxes that get a voxel-shaped outline. A bigger model falls back to the banded outline, which costs a
/// few boxes however detailed the model is.
const VOXEL_OUTLINE_MAX: usize = 320;

/// Edge of a cell of the outline's coarse grid, in model blocks.
const COARSE: f32 = 0.2;

/// The shell the outline is grown from, and for each box the faces on the outside (bit `f` for face `f`).
///
/// A block is its own bounding box: one box, six faces. Anything else (a plant's blades, a tool's handle and head) is
/// put on a coarse grid and each layer filled to the rectangle round its cells, so the shell is a solid clump with no
/// notches. Only faces with no filled neighbour are kept. The rim then runs round the item's outer edge only: no face
/// of it can sit inside the item or poke through a seam, so it never clips the model.
pub fn outline_boxes(bx: &[Bx], form: Form) -> (Vec<Bx>, Vec<u8>) {
    let shell = |min: [f32; 3], max: [f32; 3]| Bx {
        min,
        max,
        rgb: [0; 3],
        glow: false,
    };
    if matches!(form, Form::Block | Form::Small) || bx.len() <= 1 {
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for b in bx {
            for i in 0..3 {
                lo[i] = lo[i].min(b.min[i]);
                hi[i] = hi[i].max(b.max[i]);
            }
        }
        return (vec![shell(lo, hi)], vec![0x3F]);
    }
    // Slice the model into thin bands up the y axis; each band's box is the tight rectangle round the pieces that
    // cross it, so the rim hugs the silhouette. Faces between stacked bands are left out (no inner dashes) unless a
    // band sticks out past its neighbour.
    let (ylo, yhi) = bx.iter().fold((f32::MAX, f32::MIN), |(l, h), b| {
        (l.min(b.min[1]), h.max(b.max[1]))
    });
    let bands = (((yhi - ylo) / COARSE).ceil() as usize).clamp(1, 16);
    let step = (yhi - ylo) / bands as f32;
    let mut boxes: Vec<Bx> = Vec::new();
    for i in 0..bands {
        let (y0, y1) = (ylo + step * i as f32, ylo + step * (i + 1) as f32);
        let mut r = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
        for b in bx
            .iter()
            .filter(|b| b.max[1] > y0 + 1e-4 && b.min[1] < y1 - 1e-4)
        {
            r = [
                r[0].min(b.min[0]),
                r[1].max(b.max[0]),
                r[2].min(b.min[2]),
                r[3].max(b.max[2]),
            ];
        }
        if r[0] <= r[1] {
            boxes.push(shell([r[0], y0, r[2]], [r[1], y1, r[3]]));
        }
    }
    let inside = |a: &Bx, b: &Bx| {
        a.min[0] >= b.min[0] - 1e-4
            && a.max[0] <= b.max[0] + 1e-4
            && a.min[2] >= b.min[2] - 1e-4
            && a.max[2] <= b.max[2] + 1e-4
    };
    let masks = (0..boxes.len())
        .map(|i| {
            let mut m = 0x3Fu8;
            if i + 1 < boxes.len()
                && (boxes[i + 1].min[1] - boxes[i].max[1]).abs() < 1e-4
                && inside(&boxes[i], &boxes[i + 1])
            {
                m &= !(1 << 2);
            }
            if i > 0
                && (boxes[i].min[1] - boxes[i - 1].max[1]).abs() < 1e-4
                && inside(&boxes[i], &boxes[i - 1])
            {
                m &= !(1 << 3);
            }
            m
        })
        .collect();
    (boxes, masks)
}

/// Everything a drop draws, built once per item and kept: the model's boxes, the outline shell and its outer faces,
/// the shell grown a little and drawn clear (so the rim never shows through the model), and the colours.
pub struct DropMesh {
    pub boxes: Vec<Bx>,
    /// The faces of each model box that can be seen: a face against a neighbouring voxel is left out.
    pub open: Vec<u8>,
    pub shell: Vec<Bx>,
    pub faces: Vec<u8>,
    clear: Vec<Bx>,
    /// The shell in the item's own colour: the stand-in drawn for a far drop, a handful of boxes.
    proxy: Vec<Bx>,
    /// One glowing box round the whole model: what a drop past the detail budget draws (`Detail::Speck`).
    speck: Vec<Bx>,
    pub size: f32,
    pub form: Form,
    pub glow: [u8; 3],
    pub rarity: [u8; 3],
    /// An enchanted item: its drop also gets the glint fill, as the held item does.
    pub enchanted: bool,
    /// `boxes` and `open` as faces, built once (`actor::cached_faces`).
    cached: Vec<crate::actor::CachedFace>,
    /// The same faces on the GPU (`drop_gpu`).
    gpu: crate::drop_gpu::Mesh,
}

impl DropMesh {
    fn build(stack: &Stack) -> DropMesh {
        let look = item_look::of(stack);
        let size = drop_size(look.form);
        let boxes = boxes(&look);
        // The rim follows the item's own voxels: every model box is a shell piece, and only its open faces get a rim, so
        // notches and gaps show. A model with too many voxels keeps the old banded outline, so one big model costs a
        // bounded number of quads. The far stand-in always uses the banded outline (a handful of boxes).
        let faces_are_voxels = boxes.len() <= VOXEL_OUTLINE_MAX;
        // A block is one shell: its pieces are boards of mixed sizes, which `open_faces` cannot match up, so every piece
        // face would get its own rim band at the internal seams. The bounding box is the block's shell instead.
        let (shell, faces) = if faces_are_voxels && look.form != Form::Block {
            (boxes.clone(), open_faces(&boxes))
        } else {
            outline_boxes(&boxes, look.form)
        };
        let (bands, _) = outline_boxes(&boxes, look.form);
        // Neighbouring clear boxes overlap a little, closing the hairline seams between them.
        // The clear copy hides the rim's back faces behind the model. A voxel shell needs none: its rim only lies on
        // faces the model draws with depth, so the model hides it and the gaps stay clean. A banded shell (a big
        // model) keeps the banded clear copy, which covers its footprint.
        let seal = RIM * 0.4 / size;
        let clear = if faces_are_voxels {
            Vec::new()
        } else {
            bands
                .iter()
                .map(|b| Bx {
                    min: b.min.map(|v| v - seal),
                    max: b.max.map(|v| v + seal),
                    ..*b
                })
                .collect()
        };
        let proxy = if look.form == Form::Block {
            boxes.clone()
        } else {
            bands
                .iter()
                .map(|b| Bx {
                    rgb: look.glow,
                    ..*b
                })
                .collect()
        };
        let speck = {
            let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
            for b in &boxes {
                for k in 0..3 {
                    lo[k] = lo[k].min(b.min[k]);
                    hi[k] = hi[k].max(b.max[k]);
                }
            }
            if boxes.is_empty() {
                Vec::new()
            } else {
                vec![Bx {
                    min: lo,
                    max: hi,
                    rgb: look.glow,
                    glow: true,
                }]
            }
        };
        let mut open = open_faces(&boxes);
        // A block's boards: drop the faces no view can see, as the held block does (`hide_shell_faces`, #586).
        if look.form == Form::Block {
            hide_shell_faces(&boxes, &mut open);
        }
        let cached = crate::actor::cached_faces(&boxes, Some(&open));
        let enchanted = enchant_shine_rgb_real(stack).is_some();
        let gpu = crate::drop_gpu::Mesh::new([
            crate::actor::drop_cached_verts(&cached),
            crate::actor::drop_verts(&clear, None, 0),
            crate::actor::drop_verts(&shell, Some(&faces), 255),
            if enchanted {
                crate::actor::drop_verts(&boxes, Some(&open), 255)
            } else {
                Vec::new()
            },
        ]);
        DropMesh {
            gpu,
            cached,
            open,
            boxes,
            shell,
            faces,
            clear,
            proxy,
            speck,
            size,
            form: look.form,
            glow: look.glow,
            rarity: drop_rarity(stack).colour(),
            enchanted,
        }
    }

    /// Triangles drawn for this item at full detail: model, clear copy and two shells. For the frame budget.
    pub fn triangles(&self) -> usize {
        let outer: usize = self.faces.iter().map(|m| m.count_ones() as usize).sum();
        let open: usize = self.open.iter().map(|m| m.count_ones() as usize).sum();
        open * 2 + self.clear.len() * 12 + outer * 2 * 2
    }
}

/// For a model made of equal cubes on one grid (a sprite's voxels), the faces of each that do not touch another cube.
/// Any other model keeps every face.
pub(crate) fn open_faces(bx: &[Bx]) -> Vec<u8> {
    let Some(first) = bx.first() else {
        return Vec::new();
    };
    let edge = first.max[0] - first.min[0];
    let same = bx
        .iter()
        .all(|b| (0..3).all(|i| ((b.max[i] - b.min[i]) - edge).abs() < 1e-4));
    if !same || edge <= 0.0 {
        return vec![0x3F; bx.len()];
    }
    let cell = |b: &Bx| b.min.map(|v| (v / edge).round() as i32);
    let set: HashSet<[i32; 3]> = bx.iter().map(cell).collect();
    const DIRS: [[i32; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];
    bx.iter()
        .map(|b| {
            let c = cell(b);
            let mut m = 0u8;
            for (f, d) in DIRS.iter().enumerate() {
                if !set.contains(&[c[0] + d[0], c[1] + d[1], c[2] + d[2]]) {
                    m |= 1 << f;
                }
            }
            m
        })
        .collect()
}

thread_local! {
    static DROP_MESHES: RefCell<HashMap<String, Rc<DropMesh>>> = RefCell::new(HashMap::new());
}

/// A stack's drop mesh, built the first time it is asked for and kept (one per item, not per drop).
pub fn drop_mesh(stack: &Stack) -> Rc<DropMesh> {
    let k = key(stack);
    DROP_MESHES.with(|cache| {
        if let Some(m) = cache.borrow().get(&k) {
            return m.clone();
        }
        let m = Rc::new(DropMesh::build(stack));
        cache.borrow_mut().insert(k, m.clone());
        m
    })
}

/// How much of a drop to draw, by its distance from the eye.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Detail {
    /// Model, rim, halo and ground pool.
    Full,
    /// Model and rim, no halo or pool.
    Near,
    /// A few boxes in the item's colour, glowing: it still reads as a lit speck far off.
    Far,
    /// One glowing box: a drop past the frame's detail budget (`TERRANE_DROP_LOD`). A speck of its colour.
    Speck,
}

/// Draws one drop: the mesh at `at` turned by `spin` and scaled by `scale` (a merge pulse), with `copies` models in a
/// small heap for a bigger stack. `eye` picks the rim's back faces; the pool lies on the ground at `ground`.
#[allow(clippy::too_many_arguments)]
pub fn draw_drop(
    frame: &mut Frame,
    mesh: &DropMesh,
    at: Vec3,
    spin: f32,
    scale: f32,
    copies: usize,
    eye: Vec3,
    ground: Vec3,
    fade: f32,
    detail: Detail,
) {
    let size = mesh.size * scale;
    // A tool lies tipped over on its side, a little tilted, as if dropped; everything else stands.
    let lay = if mesh.form == Form::Tool {
        Mat4::from_rotation_z(FRAC_PI_2 * 0.8)
    } else {
        Mat4::IDENTITY
    };
    // A stack of two or more shows a second (and third) copy behind and beside the first, the way a heap looks.
    const HEAP: [[f32; 3]; 3] = [[0.0, 0.0, 0.0], [0.16, -0.08, -0.14], [-0.14, -0.1, 0.12]];
    let copies = if detail == Detail::Full {
        copies.clamp(1, 3)
    } else {
        1
    };
    for (ci, off) in HEAP.iter().take(copies).enumerate() {
        let m = Mat4::from_translation(at)
            * Mat4::from_rotation_y(spin)
            * Mat4::from_translation(Vec3::from_array(*off) * mesh.size)
            * Mat4::from_scale(Vec3::splat(size))
            * lay;
        if detail == Detail::Speck {
            frame.boxes_inst(m, &mesh.speck, 255);
            continue;
        }
        if detail == Detail::Far {
            frame.boxes_inst(m, &mesh.proxy, 255);
            continue;
        }
        // The glint fill, on the first copy of enchanted gear while the Options toggle is on.
        let glint = ci == 0 && mesh.enchanted && shine_parts().1;
        if crate::drop_gpu::on() {
            let halo = detail == Detail::Full && ci == 0;
            drop_parts(frame, mesh, m, size, eye, glint, halo);
            continue;
        }
        crate::char_prof::lap("drop:other");
        frame.faces_cached_facing(Layer::World, m, &mesh.cached, 255, eye);
        crate::char_prof::lap("drop:body");
        // The same outline and glint code as the held item (`draw_shine`). A drop always has its rarity outline; the
        // glint fill joins it on enchanted gear and follows the Options toggle, as held items and icons do.
        // The heap's second and third copies sit against the first: they keep the outline, and the glint and halo are
        // drawn once, on the first copy, so a stack costs far fewer vertices.
        draw_shine(
            frame,
            Layer::World,
            m,
            &Shine {
                boxes: &mesh.boxes,
                faces: &mesh.open,
                shell: &mesh.shell,
                shell_faces: &mesh.faces,
                clear: &mesh.clear,
            },
            mesh.rarity,
            true,
            glint,
            RIM / size,
            HELD_GLINT_GROW / size,
            size * DROP_RIM_FAR,
            eye,
        );
        crate::char_prof::lap("drop:shine");
        if detail == Detail::Full && ci == 0 {
            frame.hull_faces(
                Layer::World,
                m,
                &mesh.shell,
                Some(&mesh.faces),
                HALO / size,
                eye,
                mesh.rarity,
                40,
            );
        }
    }
    crate::char_prof::lap("drop:halo");
    if detail == Detail::Full {
        let lift = (at.y - ground.y).max(0.0);
        if fade > 0.0 {
            frame.pool(ground, 0.42, mesh.rarity, 0.5 / (1.0 + 2.0 * lift) * fade);
        }
    }
}

/// One copy of a drop on the GPU: the model, then the clear copy, rim, glint and halo in the order the CPU path writes
/// them (`draw_shine` and the halo above).
fn drop_parts(
    frame: &mut Frame,
    mesh: &DropMesh,
    m: Mat4,
    size: f32,
    eye: Vec3,
    glint: bool,
    halo: bool,
) {
    use crate::drop_gpu::{Draw, Keep, PartGpu};
    let gpu = &mesh.gpu;
    let at = frame.world.len();
    let mut add = |range: &std::ops::Range<u32>, part: PartGpu, solid: bool| {
        frame.drops.push(Draw {
            mesh: gpu.clone(),
            range: range.clone(),
            part,
            solid,
            at,
        });
    };
    let rgb = mesh.rarity;
    add(&gpu.body, PartGpu::new(m, eye, Keep::Front), true);
    add(&gpu.clear, PartGpu::new(m, eye, Keep::All), false);
    let rim = PartGpu::new(m, eye, Keep::Back).shell(
        RIM / size,
        size * DROP_RIM_FAR,
        crate::actor::GLOW,
        rgb,
        HELD_RIM_ALPHA,
    );
    add(&gpu.shell, rim, false);
    if glint {
        let part = PartGpu::new(m, eye, Keep::Front).shell(
            HELD_GLINT_GROW / size,
            0.0,
            crate::actor::GLINT,
            rgb,
            HELD_GLINT_ALPHA,
        );
        add(&gpu.glint, part, false);
    }
    if halo {
        let part =
            PartGpu::new(m, eye, Keep::Back).shell(HALO / size, 0.0, crate::actor::GLOW, rgb, 40);
        add(&gpu.shell, part, false);
    }
}

/// Where the fist holds an item, in the arm's model units: just under the fist of the right arm (`orvale_core::character`
/// builds the arm 3 wide from x -7, with the fist at y 4).
pub const GRIP: Vec3 = Vec3::new(-5.5, 3.7, 0.5);

/// The middle of the right fist, in the arm's model units: a tool's handle passes through it, so the fist closes on
/// the handle rather than the tool resting under the hand.
pub const FIST: Vec3 = Vec3::new(-5.5, 4.5, 0.5);

/// The point of a model the hand closes on, in model units. A tool is held near the end of its handle: the middle of
/// the lowest fifth of its voxels, a tenth of its length up from the end. Anything else is held at its middle.
pub fn grip_point(look: &Look) -> Vec3 {
    if look.form != Form::Tool {
        return Vec3::ZERO;
    }
    let (lo, hi) = item_look::bounds(&look.pieces);
    let h = hi[1] - lo[1];
    let vox = h / 16.0;
    // The hand closes on the bare shaft, not on a pommel or a shovel's D-grip: from the bottom, the first band a
    // voxel tall whose pieces are no wider than the shaft (two voxels, with a little slack).
    let mut band = 0.0;
    for k in 0..8 {
        let (y0, y1) = (lo[1] + k as f32 * vox, lo[1] + (k + 1) as f32 * vox);
        let (mut x0, mut x1, mut any) = (f32::MAX, f32::MIN, false);
        for p in look
            .pieces
            .iter()
            .filter(|p| p.max[1] > y0 + 1e-4 && p.min[1] < y1 - 1e-4)
        {
            x0 = x0.min(p.min[0]);
            x1 = x1.max(p.max[0]);
            any = true;
        }
        if any && x1 - x0 <= 2.6 * vox {
            band = k as f32;
            break;
        }
    }
    let y = lo[1] + (band + 1.6) * vox;
    let low: Vec<_> = look
        .pieces
        .iter()
        .filter(|p| p.min[1] < y && p.max[1] > y)
        .collect();
    if low.is_empty() {
        return Vec3::new(0.0, y, 0.0);
    }
    let n = low.len() as f32;
    let x = low.iter().map(|p| (p.min[0] + p.max[0]) * 0.5).sum::<f32>() / n;
    let z = low.iter().map(|p| (p.min[2] + p.max[2]) * 0.5).sum::<f32>() / n;
    Vec3::new(x, y, z)
}

/// A turn whose y axis is `y` and whose x axis is as near `x_hint` as it can be, both in the same frame.
fn aim(y: Vec3, x_hint: Vec3) -> Mat4 {
    let y = y.normalize();
    let x = (x_hint - y * x_hint.dot(y)).normalize();
    let z = x.cross(y);
    Mat4::from_cols(
        x.extend(0.0),
        y.extend(0.0),
        z.extend(0.0),
        Vec3::ZERO.extend(1.0),
    )
}

/// How an item sits in the fist of the third-person figure, in blocks, in the arm's model axes: y up the arm (which
/// hangs down at rest), z forward (the face's side), x to the figure's left.
fn grip_third(form: Form) -> Mat4 {
    match form {
        // A block rests in the palm, a quarter of a block, turned so two sides show.
        Form::Block => {
            Mat4::from_translation(Vec3::new(0.0, -0.02, 0.14))
                * Mat4::from_rotation_y(0.5)
                * Mat4::from_scale(Vec3::splat(0.3))
        }
        // A plant is held by its stem, pointing forward and up out of the fist.
        Form::Plant => {
            aim(Vec3::new(0.0, 0.35, 1.0), Vec3::X)
                * Mat4::from_translation(Vec3::new(0.0, 0.16, 0.0))
                * Mat4::from_scale(Vec3::splat(0.4))
        }
        // A tool is gripped at the end of its handle and points forward, up and a little out from the body, the way
        // a pick is carried: its head well clear of the figure, its flat side facing out so the profile reads from the
        // side and from ahead at an angle. About as long as the arm.
        Form::Tool => {
            // x_hint down the arm: an axe blade (drawn on the model's -x side) then faces away from the hand, not over it.
            aim(Vec3::new(-0.45, 0.45, 1.0), -Vec3::Y) * Mat4::from_scale(Vec3::splat(0.78))
        }
        Form::Small => {
            // Sits on the knuckles, in front of the fist rather than buried in it.
            Mat4::from_translation(Vec3::new(0.0, 0.06, 0.2)) * Mat4::from_scale(Vec3::splat(0.65))
        }
    }
}

/// The first-person pick: which pose option (0 = A, 1 = B, 2 = C) the hand, the sword, the tool, and the block and
/// material grips use. `PICK` is the one-line choice once Nate picks; the `grip_*` capture presets override it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pick {
    pub hand: u8,
    pub sword: u8,
    pub tool: u8,
    pub block: u8,
}

/// The chosen first-person poses: hand B, sword C, pickaxe A, block B (Nate, 8 Dec). Material uses the block pick.
pub const PICK: Pick = Pick {
    hand: 1,
    sword: 2,
    tool: 0,
    block: 1,
};

thread_local! {
    static PICK_OVERRIDE: std::cell::Cell<Option<Pick>> = const { std::cell::Cell::new(None) };
}

/// The pick in force: the capture override if one is set, else `PICK`.
pub fn pick() -> Pick {
    PICK_OVERRIDE.with(|c| c.get()).unwrap_or(PICK)
}

/// Sets (or with `None` clears) the capture override of `pick`.
pub fn set_pick_override(p: Option<Pick>) {
    PICK_OVERRIDE.with(|c| c.set(p));
}

/// A capture preset name with an optional `_s<NN>` suffix: the name without it, and the swing to pin (NN per cent of
/// one swing, 0 = just started, 45 = the hit, 100 = rest). `hand_hold_iron_axe_s45` is the axe at the hit.
pub fn split_swing(name: &str) -> (&str, Option<f32>) {
    if let Some((head, tail)) = name.rsplit_once("_s") {
        if let Ok(n) = tail.parse::<u32>() {
            return (head, Some(n as f32 / 100.0));
        }
    }
    (name, None)
}

/// A `hand_hold_<item>__<set><step>` capture preset (the swing share as `_sNN` after it): the name before the `__`,
/// and the move set's name with its step (0 when no digit follows). `hand_hold_iron_sword__combo2_s48` holds the iron
/// sword at 48 per cent of the third hit of the combo.
pub fn split_move(name: &str) -> (&str, Option<(&str, usize)>) {
    let Some((head, tail)) = name.split_once("__") else {
        return (name, None);
    };
    let digits = tail.trim_start_matches(|c: char| !c.is_ascii_digit());
    let set = &tail[..tail.len() - digits.len()];
    let step = digits.parse::<usize>().map_or(0, |d| d.saturating_sub(1));
    (head, Some((set, step)))
}

/// A `grip_<class>_<X>` capture preset: the item it holds in hotbar key 1, and the pick it shows. `class` is `hand`
/// (all three hand poses, holding a sword), `sword`, `tool`, `block` (a cobble block) or `material` (an iron ingot).
/// `X` is A, B or C. None for any other name.
pub fn grip_preset(name: &str) -> Option<(&'static str, Pick)> {
    let rest = split_swing(name).0.strip_prefix("grip_")?;
    let (class, letter) = rest.rsplit_once('_')?;
    let option = match letter {
        "A" => 0,
        "B" => 1,
        "C" => 2,
        _ => return None,
    };
    let (item, pick) = match class {
        "hand" => (
            "iron_sword",
            Pick {
                hand: option,
                ..PICK
            },
        ),
        "sword" => (
            "iron_sword",
            Pick {
                sword: option,
                ..PICK
            },
        ),
        "tool" => (
            "iron_pickaxe",
            Pick {
                tool: option,
                ..PICK
            },
        ),
        "block" => (
            "block",
            Pick {
                block: option,
                ..PICK
            },
        ),
        "material" => (
            "sunbrass_ingot",
            Pick {
                block: option,
                ..PICK
            },
        ),
        _ => return None,
    };
    Some((item, pick))
}

/// How an item sits in the first-person fist, posed in the hand's view axes (x right, y up, z forward), in blocks.
/// `to_arm` turns view axes into the arm's (`hand::view_to_arm`). Each class has three options (A, B, C); the pick
/// (`pick()`) chooses one.
fn grip_first(held: &HeldMesh, to_arm: Mat4) -> Mat4 {
    let p = pick();
    let view = match held.form {
        // A block sits in the palm (or on the knuckles), turned so its top and two sides show. Materials share it.
        Form::Block | Form::Small => match p.block {
            // A: on the knuckles, as before.
            0 => {
                if held.form == Form::Block {
                    Mat4::from_translation(Vec3::new(-0.06, 0.24, 0.16))
                        * aim(Vec3::new(0.1, 1.0, -0.35), Vec3::new(1.0, 0.0, 0.7))
                        * Mat4::from_scale(Vec3::splat(0.3))
                } else {
                    Mat4::from_translation(Vec3::new(-0.1, 0.3, 0.16))
                        * aim(Vec3::new(0.1, 1.0, -0.35), Vec3::new(1.0, 0.0, 0.7))
                        * Mat4::from_scale(Vec3::splat(1.15))
                }
            }
            // B: lower and turned toward the view, so the top and the near side both show, wider than the fist.
            1 => {
                if held.form == Form::Block {
                    Mat4::from_translation(Vec3::new(-0.1, 0.14, 0.2))
                        * aim(Vec3::new(0.25, 1.0, -0.2), Vec3::new(1.0, 0.0, 0.2))
                        * Mat4::from_scale(Vec3::splat(0.42))
                } else {
                    Mat4::from_translation(Vec3::new(-0.12, 0.16, 0.2))
                        * aim(Vec3::new(0.25, 1.0, -0.2), Vec3::new(1.0, 0.0, 0.2))
                        * Mat4::from_scale(Vec3::splat(1.3))
                }
            }
            // C: square to the view, upright, held a little higher, so the front face reads.
            _ => {
                if held.form == Form::Block {
                    Mat4::from_translation(Vec3::new(0.0, 0.2, 0.24))
                        * aim(Vec3::new(0.0, 1.0, -0.6), Vec3::new(1.0, 0.0, 0.0))
                        * Mat4::from_scale(Vec3::splat(0.36))
                } else {
                    Mat4::from_translation(Vec3::new(0.0, 0.26, 0.22))
                        * aim(Vec3::new(0.0, 1.0, -0.6), Vec3::new(1.0, 0.0, 0.0))
                        * Mat4::from_scale(Vec3::splat(1.2))
                }
            }
        },
        // A plant stands up out of the fist, leaning away and a little to the left.
        Form::Plant => {
            aim(Vec3::new(-0.25, 1.0, 0.35), Vec3::new(1.0, 0.0, 0.3))
                * Mat4::from_translation(Vec3::new(0.0, 0.17, 0.0))
                * Mat4::from_scale(Vec3::splat(0.4))
        }
        // A mirrored tool (a hoe or an axe) is gripped on the far side of its handle, so its head reads on the left.
        // A mirrored hoe stands more upright than the axe, so its blade reads on the left at eye level.
        Form::Tool if held.mirrored => {
            aim(Vec3::new(-0.3, 0.85, 0.45), Vec3::new(-0.3, -0.9, 0.4))
                * Mat4::from_scale(Vec3::splat(1.05))
        }
        // A sword's blade goes up and forward from the fist; a tool's head goes forward. Both are as large as a forearm.
        // A spear points straight out ahead and a little up, along the line of sight, its head well out in front of the
        // fist: the jab then drives it along its own length.
        Form::Tool if held.spear => {
            aim(Vec3::new(-0.42, 0.75, 0.75), Vec3::new(1.0, 0.0, 0.0))
                * Mat4::from_scale(Vec3::splat(0.8))
        }
        Form::Tool if held.sword => match p.sword {
            // A: leaning up, forward and a little left, flat side turned off the view (as before).
            0 => {
                aim(Vec3::new(-0.35, 0.85, 0.45), Vec3::new(-0.71, -0.54, 0.46))
                    * Mat4::from_scale(Vec3::splat(1.05))
            }
            // B: blade straight up and forward, its edge toward the viewer.
            1 => {
                aim(Vec3::new(-0.1, 1.0, 0.7), Vec3::new(1.0, 0.0, 0.0))
                    * Mat4::from_scale(Vec3::splat(1.0))
            }
            // C: the blade follows the forearm, up and forward to the left, its flat side turned up to the eye, so the
            // whole blade shows. The swing brings it down across the body.
            _ => {
                aim(Vec3::new(-0.62, 0.62, 0.5), Vec3::new(-0.8, -0.3, -0.5))
                    * Mat4::from_scale(Vec3::splat(1.15))
            }
        },
        Form::Tool => match p.tool {
            // A: the head straight up and turned a quarter so its tips point along the swing (forward), not across it:
            // the hit drives a tip into the ground.
            0 => {
                aim(Vec3::new(-0.1, 1.0, 0.3), Vec3::new(0.0, 0.0, 1.0))
                    * Mat4::from_scale(Vec3::splat(1.05))
            }
            // B: the head forward and up, the handle back into the fist.
            1 => {
                aim(Vec3::new(-0.25, 0.7, 0.8), Vec3::new(1.0, 0.0, 0.2))
                    * Mat4::from_scale(Vec3::splat(0.95))
            }
            // C: lying across the body, the head out to the right, flat side turned off the view.
            _ => {
                aim(Vec3::new(-0.5, 0.6, 0.62), Vec3::new(0.0, 0.0, 1.0))
                    * Mat4::from_scale(Vec3::splat(0.95))
            }
        },
    };
    to_arm * view
}

/// Where a first-person tool sits, in view axes (blocks): lower and further right than its fist would, so the butt
/// of the handle leaves the screen.
const TOOL_OFFSET: Vec3 = Vec3::new(0.12, -0.3, 0.0);
/// How far a tool moves in a full swing (view axes, blocks): up and forward, so the head stays on screen as it chops.
const TOOL_LIFT: Vec3 = Vec3::new(-0.05, 0.28, 0.12);
/// Where the bow's grip sits in the hand's view axes (x right, y up, z toward the viewer, so forward is -z; blocks, from the fist): low at the
/// right, as in a drawn bow's first-person view.
const BOW_AT: [f32; 3] = [-0.02, 0.33, 0.0];
/// The point the arrow aims at (blocks, view axes from the fist): ahead and to the left of the grip, so the arrow runs
/// from the lower right toward the crosshair.
const BOW_AIM: [f32; 3] = [0.091, 0.41, 0.630];
/// How far the limbs lean from straight up (radians; negative leans the top toward the left, as a bow held counter-clockwise).
const BOW_ROLL: f32 = 0.25;
/// The bow's size in the hand, against its model.
const BOW_SCALE: f32 = 1.0;

/// The held bow's one first-person pose, in view axes about the fist. The arrow lies along the line from the grip to
/// a point on the view's centre line, so it points where it will fly; the limbs stand across it (up, leaning a
/// little right); the model's -x (toward its belly and the arrow's head) is that line. It never changes between rest
/// and the draw: only the string and arrow move.
fn bow_pose() -> Mat4 {
    let at = Vec3::from(BOW_AT) + Vec3::from(BOW_KICK.with(|k| k.get()));
    let d = (Vec3::from(BOW_AIM) - at).normalize();
    let up = (Vec3::Y - d * Vec3::Y.dot(d)).normalize();
    let right = d.cross(up);
    let limb = up * BOW_ROLL.cos() + right * BOW_ROLL.sin();
    let x = -d;
    let z = x.cross(limb);
    Mat4::from_translation(at)
        * Mat4::from_cols(
            x.extend(0.0),
            limb.extend(0.0),
            z.extend(0.0),
            glam::Vec4::W,
        )
        * Mat4::from_scale(Vec3::splat(BOW_SCALE))
}

thread_local! {
    /// The bow's recoil: a small shove of the held bow in the hand's view axes, set by the app each frame after a shot.
    static BOW_KICK: std::cell::Cell<[f32; 3]> = const { std::cell::Cell::new([0.0; 3]) };
}

/// Shove the held bow by `v` (hand view axes, +z toward the player) for this frame; pass zero to rest.
pub fn set_bow_kick(v: [f32; 3]) {
    BOW_KICK.with(|k| k.set(v));
}

/// How much larger a first-person tool is drawn than the item model.
const TOOL_SCALE: f32 = 1.2;

/// A keyed move's first-person turn of the held item, in the hand's view axes about the fist: roll (positive lays the
/// item's top over to the left), then pitch (positive tips it away from the eye), then yaw (positive turns it left; a
/// turn about +y takes forward toward +x, the right, so the yaw goes in negated).
fn view_turn(beat: &Beat) -> Mat4 {
    let [pitch, yaw, roll] = beat.view_rot;
    Mat4::from_rotation_y(-yaw) * Mat4::from_rotation_x(pitch) * Mat4::from_rotation_z(roll)
}

/// How the held item turns in a swing, in the hand's view axes (x right, y up, z forward), about the fist. `arc` is
/// the swing's progress (0 at rest, 1 at the hit). A tool chops: its head pitches forward and down toward the
/// crosshair. A sword sweeps: it pitches forward and slashes across from right to left.
fn swing_turn(held: &HeldMesh, arc: f32) -> Mat4 {
    if held.form != Form::Tool {
        return Mat4::IDENTITY;
    }
    if held.spear {
        // A jab drives straight out (`view_pos`); the spear does not tip or sweep.
        Mat4::IDENTITY
    } else if held.sword {
        Mat4::from_rotation_z(0.75 * arc) * Mat4::from_rotation_x(0.25 * arc)
    } else {
        Mat4::from_rotation_x(0.55 * arc)
    }
}

/// A closed fist round a tool's handle, in arm model units, in a frame whose y runs along the handle and whose z faces
/// the viewer: the palm, four fingers side by side along the handle with a seam between them, and the thumb over
/// the far side. The handle passes through the middle, so it shows above and below the fist and nowhere inside it.
fn fist_boxes(rgb: [u8; 3]) -> Vec<Bx> {
    let shade = |k: f32| {
        [
            (rgb[0] as f32 * k) as u8,
            (rgb[1] as f32 * k) as u8,
            (rgb[2] as f32 * k) as u8,
        ]
    };
    let b = |min: [f32; 3], max: [f32; 3], rgb| Bx {
        min,
        max,
        rgb,
        glow: false,
    };
    let mut out = vec![b([-1.7, -2.0, -1.7], [1.7, 2.0, 0.8], shade(0.92))];
    // Four fingers, front side, each a little over a unit along the handle, darker at the seams.
    for i in 0..4 {
        let y0 = -2.0 + i as f32 * 1.0;
        out.push(b([-1.7, y0 + 0.06, 0.8], [1.7, y0 + 0.94, 1.9], rgb));
    }
    // The thumb folds over the handle on the side toward the body, pointing along it.
    out.push(b([1.0, -0.6, -0.5], [1.9, 1.5, 1.3], shade(1.05)));
    out
}

/// Draws a held item. `arm` is the right arm's matrix (arm model units in, world blocks out) and `unit` blocks per
/// model unit. `first` is `Some(view_to_arm)` for the first-person hand (its own pass), `None` for a figure. `fist` is
/// the colour of the hand closed on a tool, and `arc` how far into a swing it is (0 at rest, 1 at the hit). `beat` is a
/// keyed move playing on the arm (`terrane_core::moves`): in first person its view offsets move and turn the item about
/// the fist; on a figure its wrist and grip roll turn the item in the fist (the arm itself is already posed).
#[allow(clippy::too_many_arguments)]
pub fn draw_held(
    frame: &mut Frame,
    stack: &Stack,
    arm: Mat4,
    unit: f32,
    first: Option<Mat4>,
    fist: [u8; 3],
    arc: f32,
    beat: &Beat,
) -> Mat4 {
    let held = held_mesh(stack);
    let m = held_matrix(&held, arm, unit, first, arc, beat);
    let layer = if first.is_some() {
        Layer::Hand
    } else {
        Layer::World
    };
    frame.boxes_faces(layer, m, &held.boxes, Some(&held.faces), 255);
    enchant_shine(frame, stack, layer, m, &held);
    if held.form == Form::Tool && first.is_none() {
        // The fist closes on the handle, turned with it: y along the handle, thumb toward the body (+x of the arm).
        let grip = held_grip(&held, first, arc, beat);
        let dir = grip.transform_vector3(Vec3::Y);
        let frame_of_fist = aim(dir, Vec3::X);
        let m =
            arm * Mat4::from_translation(FIST) * frame_of_fist * Mat4::from_scale(Vec3::splat(0.8));
        frame.boxes_faces(layer, m, &fist_boxes(fist), None, 255);
    }
    m
}

/// Extra pieces drawn with a held item's matrix `m` (as `draw_held` returned it): the arrow nocked on a drawn bow.
pub fn draw_nock(frame: &mut Frame, m: Mat4, first: bool, pieces: &[item_look::Piece]) {
    let bx: Vec<Bx> = pieces
        .iter()
        .map(|p| Bx {
            min: p.min,
            max: p.max,
            rgb: p.rgb,
            glow: p.glow,
        })
        .collect();
    let layer = if first { Layer::Hand } else { Layer::World };
    frame.boxes_faces(layer, m, &bx, None, 255);
}

/// `draw_held` on a figure whose fist is at `fist` in its arm joint's model units (not the dwarf's `FIST`): a
/// creature holding a player's item (a skeleton's bow).
pub fn draw_held_fist(
    frame: &mut Frame,
    stack: &Stack,
    arm: Mat4,
    fist: Vec3,
    unit: f32,
    beat: &Beat,
) -> Mat4 {
    // No modelled fist: the creature's own hand is in its rig.
    let held = held_mesh(stack);
    let m = held_matrix(
        &held,
        arm * Mat4::from_translation(fist - FIST),
        unit,
        None,
        0.0,
        beat,
    );
    frame.boxes_faces(Layer::World, m, &held.boxes, Some(&held.faces), 255);
    enchant_shine(frame, stack, Layer::World, m, &held);
    m
}

/// How far the held enchant outline and glint shell stand off the model, in model units (about blocks).
const HELD_RIM: f32 = 0.011;
/// How far behind the model the first-person rim is pushed, in blocks (more than the model is deep).
const HELD_RIM_FAR: f32 = 0.3;
const HELD_GLINT_GROW: f32 = 0.004;
/// Strongest alpha of the held glint shell and of the outline.
const HELD_GLINT_ALPHA: u8 = 215;
const HELD_RIM_ALPHA: u8 = 235;

thread_local! {
    /// A capture aid (`hand_hold_<item>_ench_<rarity>_<outline|glint>`): the colour and parts the held enchant look
    /// shows, whatever the item's real rarity. `(rarity, outline, glint)`.
    static SHINE_DEMO: std::cell::Cell<Option<(rarity::Rarity, bool, bool)>> = const { std::cell::Cell::new(None) };
}

/// The Options choice for the enchant look (held items and icons): bit 0 the outline, bit 1 the glint. Both on by default.
static SHINE_PARTS: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(3);

/// Sets which parts of the enchant look show (the Options toggles). A capture override beats it for held items.
pub fn set_shine_parts(outline: bool, glint: bool) {
    SHINE_PARTS.store(
        u8::from(outline) | (u8::from(glint) << 1),
        std::sync::atomic::Ordering::Relaxed,
    );
}

/// `(outline, glint)` as the Options set them.
pub fn shine_parts() -> (bool, bool) {
    let v = SHINE_PARTS.load(std::sync::atomic::Ordering::Relaxed);
    (v & 1 != 0, v & 2 != 0)
}

/// Sets the capture override of the held enchant look from the tail of a `_ench` demo name, e.g. `epic_outline`.
pub fn set_shine_demo(tail: &str) {
    use rarity::Rarity::*;
    let mut parts = tail.split('_');
    let r = match parts.next() {
        Some("common") => Common,
        Some("uncommon") => Uncommon,
        Some("rare") => Rare,
        Some("epic") => Epic,
        Some("legendary") => Legendary,
        Some("mythic") => Mythic,
        Some("divine") => Divine,
        _ => {
            SHINE_DEMO.set(None);
            return;
        }
    };
    let (outline, glint) = match parts.next() {
        Some("outline") => (true, false),
        Some("glint") => (false, true),
        _ => (true, true),
    };
    SHINE_DEMO.set(Some((r, outline, glint)));
}

/// Whether a stack is enchanted gear (ignores the capture override).
fn enchant_shine_rgb_real(stack: &Stack) -> Option<()> {
    matches!(stack, Stack::Gear(g) if orvale_core::gameplay::enchant::glint(g).is_some())
        .then_some(())
}

/// The rarity colour an enchanted stack shines in, or None for anything unenchanted.
pub fn enchant_shine_rgb(stack: &Stack) -> Option<[u8; 3]> {
    match stack {
        Stack::Gear(g) if orvale_core::gameplay::enchant::glint(g).is_some() => Some(
            SHINE_DEMO
                .get()
                .map_or_else(|| rarity::of(stack), |d| d.0)
                .colour(),
        ),
        _ => None,
    }
}

/// An enchanted held item (first person and third, anything that holds it): an outline round it in its rarity colour,
/// as a dropped item has, and a glint shell over it, the same colour, with a band sweeping across (`actor.wgsl`).
fn enchant_shine(frame: &mut Frame, stack: &Stack, layer: Layer, m: Mat4, held: &HeldMesh) {
    let Some(rgb) = enchant_shine_rgb(stack) else {
        return;
    };
    let (outline, glint) = SHINE_DEMO.get().map_or_else(shine_parts, |d| (d.1, d.2));
    // In first person the model is close and its layers are deep, so the rim is pushed back behind the model.
    let far = if matches!(layer, Layer::Hand) {
        HELD_RIM_FAR
    } else {
        0.0
    };
    let eye = frame.eye;
    draw_shine(
        frame,
        layer,
        m,
        &Shine {
            boxes: &held.boxes,
            faces: &held.faces,
            shell: &held.rim_shell,
            shell_faces: &held.rim_faces,
            clear: &held.rim_clear,
        },
        rgb,
        outline,
        glint,
        HELD_RIM,
        HELD_GLINT_GROW,
        far,
        eye,
    );
}

/// How far behind a dropped item its outline is pushed, as a share of the drop's size (see `HELD_RIM_FAR`).
const DROP_RIM_FAR: f32 = 0.5;

/// The parts of a model the shared outline and glint need: the model's own boxes and visible faces, the outline shell
/// with its outer faces, and the clear copy a banded shell hides its back faces with.
struct Shine<'a> {
    boxes: &'a [Bx],
    faces: &'a [u8],
    shell: &'a [Bx],
    shell_faces: &'a [u8],
    clear: &'a [Bx],
}

/// The one outline and glint painter: held items (both views) and dropped items both draw through it, so the two
/// cannot drift apart. `far` pushes the outline straight away from the eye so it shows only past the silhouette.
#[allow(clippy::too_many_arguments)]
fn draw_shine(
    frame: &mut Frame,
    layer: Layer,
    m: Mat4,
    p: &Shine,
    rgb: [u8; 3],
    outline: bool,
    glint: bool,
    rim: f32,
    glint_grow: f32,
    far: f32,
    eye: Vec3,
) {
    if outline && !p.clear.is_empty() {
        frame.boxes(layer, m, p.clear, 0);
    }
    if outline {
        frame.hull_faces_far(
            layer,
            m,
            p.shell,
            Some(p.shell_faces),
            rim,
            eye,
            rgb,
            HELD_RIM_ALPHA,
            far,
        );
    }
    if glint {
        frame.glint_faces(
            layer,
            m,
            p.boxes,
            Some(p.faces),
            glint_grow,
            rgb,
            HELD_GLINT_ALPHA,
            eye,
        );
    }
}

/// Where `draw_held` puts a held item on a figure (third person), without drawing it.
pub fn held_world_matrix(stack: &Stack, arm: Mat4, unit: f32, beat: &Beat) -> Mat4 {
    held_matrix(&held_mesh(stack), arm, unit, None, 0.0, beat)
}

/// The point of a held item (the top of its model: a blade's tip) and the unit direction from its grip to that point,
/// placed by `m` (the matrix `draw_held` returns), in world blocks. Particles run from here (edge sparks, ability bursts).
pub fn held_tip(stack: &Stack, m: Mat4) -> (Vec3, Vec3) {
    let held = held_mesh(stack);
    let grip = m.transform_point3(held.grip);
    let Some(b) = held
        .boxes
        .iter()
        .max_by(|a, b| a.max[1].total_cmp(&b.max[1]))
    else {
        return (grip, Vec3::Y);
    };
    let top = Vec3::new(
        (b.min[0] + b.max[0]) * 0.5,
        b.max[1],
        (b.min[2] + b.max[2]) * 0.5,
    );
    let tip = m.transform_point3(top);
    (tip, (tip - grip).normalize_or(Vec3::Y))
}

/// The colour a slash trail fades toward: the warm cream of the lamp glow, so the trail reads as light on the blade.
const TRAIL_RGB: [u8; 3] = [0xFD, 0xFC, 0xC1];

/// A ghost of a held item drawn at matrix `m` (as `draw_held` returned it, now or on an earlier frame): the item's
/// boxes tinted toward the trail cream at `alpha`. A slash trail is a few of these behind the blade.
pub fn draw_ghost(frame: &mut Frame, stack: &Stack, m: Mat4, first: bool, alpha: u8) {
    let held = held_mesh(stack);
    let tint: Vec<Bx> = held
        .boxes
        .iter()
        .map(|b| Bx {
            rgb: terrane_core::color::mix_rgb(b.rgb, TRAIL_RGB, 0.6),
            glow: true,
            ..*b
        })
        .collect();
    let layer = if first { Layer::Hand } else { Layer::World };
    frame.boxes_faces(layer, m, &tint, Some(&held.faces), alpha);
}

/// Where a held item sits: model units of the item in, world out (see `draw_held`).
pub fn held_item_matrix(
    stack: &Stack,
    arm: Mat4,
    unit: f32,
    first: Option<Mat4>,
    arc: f32,
    beat: &Beat,
) -> Mat4 {
    held_matrix(&held_mesh(stack), arm, unit, first, arc, beat)
}

fn held_matrix(
    held: &HeldMesh,
    arm: Mat4,
    unit: f32,
    first: Option<Mat4>,
    arc: f32,
    beat: &Beat,
) -> Mat4 {
    let grip = held_grip(held, first, arc, beat);
    // A tool's handle goes through the fist. In first person anything else rests on the knuckles (posed from GRIP);
    // on a figure it sits in the fist.
    let at = if held.form == Form::Tool || first.is_none() {
        FIST
    } else {
        GRIP
    };
    arm * Mat4::from_translation(at)
        * Mat4::from_scale(Vec3::splat(1.0 / unit))
        * grip
        * Mat4::from_translation(-held.grip)
}

fn held_grip(held: &HeldMesh, first: Option<Mat4>, arc: f32, beat: &Beat) -> Mat4 {
    match first {
        // The item's own axes go straight into view axes (as `grip_first` does): no turn back into the arm's.
        Some(to_arm) if held.bow => to_arm * bow_pose(),
        Some(to_arm) => {
            // The swing turns the item in view axes before the view is turned into the arm's.
            let g = grip_first(held, to_arm);
            let turn = to_arm * view_turn(beat) * swing_turn(held, arc) * to_arm.inverse();
            let moved = Vec3::from_array(beat.view_pos);
            // A food being eaten shrinks bite by bite (`view_scale`); never to nothing.
            let size = (1.0 + beat.view_scale).max(0.05);
            if held.form == Form::Tool {
                // No arm is drawn (as in Minecraft): the tool is a little larger and sits low and to the right, its
                // handle running off the bottom of the screen where the hand would be.
                let off = to_arm
                    * Mat4::from_translation(TOOL_OFFSET + TOOL_LIFT * arc + moved)
                    * to_arm.inverse();
                off * turn * Mat4::from_scale(Vec3::splat(TOOL_SCALE * size)) * g
            } else {
                // A block or material floats low at the right, as it does in Minecraft.
                let off = to_arm
                    * Mat4::from_translation(Vec3::new(0.22, -0.1, 0.0) + moved)
                    * to_arm.inverse();
                off * turn * Mat4::from_scale(Vec3::splat(size)) * g
            }
        }
        // The wrist tips the item from pointing out of the fist toward lying along the arm (about the fist's x), then
        // the grip roll turns it about the forearm.
        None => {
            // A bow turns half about the arm's x, at the fist: its string then sits toward the archer and the arrow points
            // out past the bow hand (the straight grip had the string on the target's side: the bow read as backwards).
            let flip = if held.bow {
                Mat4::from_rotation_x(std::f32::consts::PI)
            } else {
                Mat4::IDENTITY
            };
            flip * Mat4::from_rotation_y(beat.grip_roll)
                * Mat4::from_rotation_x(beat.wrist)
                * grip_third(held.form)
        }
    }
}

/// A held item's model as the hand draws it, built once per item and kept (as `DropMesh` is for drops): the boxes,
/// the faces each box shows, and where it is gripped. Rebuilding a patterned block's 1,000-plus plates every frame
/// cost more than the rest of the held frame.
pub struct HeldMesh {
    pub boxes: Vec<Bx>,
    /// Bit `f` set for each face of a box that is drawn (+x, -x, +y, -y, +z, -z). A plate of a block's shell does not
    /// draw the face inside the block, which nothing outside can see.
    pub faces: Vec<u8>,
    pub form: Form,
    /// A sword (a tool that fights), which holds a different first-person grip from the other tools.
    pub sword: bool,
    /// A spear: a fighting tool held further up its shaft, pointing forward, with no sweep in its swing.
    pub spear: bool,
    pub grip: Vec3,
    /// A hoe whose blade is swung to the other side of the hand (see `item_look::holds_mirrored`).
    pub mirrored: bool,
    /// A bow: held in one fixed first-person pose, whatever the move (only its string and arrow change).
    pub bow: bool,
    /// The enchant outline's shell and the faces of it that are on the outside (as `DropMesh` has), and, for a model
    /// with too many boxes for a voxel outline, a clear copy that hides the outline behind the model.
    rim_shell: Vec<Bx>,
    rim_faces: Vec<u8>,
    rim_clear: Vec<Bx>,
}

thread_local! {
    static HELD_MESHES: RefCell<HashMap<String, Rc<HeldMesh>>> = RefCell::new(HashMap::new());
}

/// Hides the faces of a block's shell that nothing outside can see: a plate's inward face, and the edge of a plate
/// that meets another plate of the same face (the same layer of texels). A plate is 1/16 thick on one axis and flush
/// with the cube's face. The occupancy is on the texel grid of each face (16 by 16), so a neighbour is any texel.
fn hide_shell_faces(boxes: &[Bx], faces: &mut [u8]) {
    const TEXELS: i32 = 16;
    const PLATE: f32 = 1.0 / 16.0;
    // Each plate: the face it lies on (+x 0, -x 1, +y 2, -y 3, +z 4, -z 5) and its texel range on the two other axes.
    let mut plates: Vec<Option<(usize, [(i32, i32); 3])>> = Vec::with_capacity(boxes.len());
    for b in boxes {
        let mut found = None;
        for axis in 0..3 {
            if ((b.max[axis] - b.min[axis]) - PLATE).abs() > 1e-4 {
                continue;
            }
            let face = if (b.max[axis] - 0.5).abs() < 1e-4 {
                2 * axis
            } else if (b.min[axis] + 0.5).abs() < 1e-4 {
                2 * axis + 1
            } else {
                continue;
            };
            let mut range = [(0, 0); 3];
            for k in 0..3 {
                range[k] = (
                    ((b.min[k] + 0.5) * TEXELS as f32).round() as i32,
                    ((b.max[k] + 0.5) * TEXELS as f32).round() as i32,
                );
            }
            found = Some((face, range));
            break;
        }
        plates.push(found);
    }
    // Occupancy: which texels of each face hold a plate.
    let mut occ = vec![vec![false; (TEXELS * TEXELS) as usize]; 6];
    for (face, range) in plates.iter().flatten() {
        let axis = face / 2;
        let (b, c) = match axis {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        for u in range[b].0..range[b].1 {
            for v in range[c].0..range[c].1 {
                occ[*face][(u * TEXELS + v) as usize] = true;
            }
        }
    }
    let covered = |face: usize, u: i32, v: i32| {
        (0..TEXELS).contains(&u) && (0..TEXELS).contains(&v) && occ[face][(u * TEXELS + v) as usize]
    };
    for (i, plate) in plates.iter().enumerate() {
        let Some((face, range)) = plate else { continue };
        // The inward face is hidden (the cube is hollow inside).
        faces[i] &= !(1 << (face ^ 1));
        let axis = face / 2;
        let (b, c) = match axis {
            0 => (1, 2),
            1 => (0, 2),
            _ => (0, 1),
        };
        let (b0, b1) = range[b];
        let (c0, c1) = range[c];
        // Every texel along an edge has a neighbour on the same face: the edge is hidden.
        if (c0..c1).all(|v| covered(*face, b0 - 1, v)) {
            faces[i] &= !(1 << (2 * b + 1));
        }
        if (c0..c1).all(|v| covered(*face, b1, v)) {
            faces[i] &= !(1 << (2 * b));
        }
        if (b0..b1).all(|u| covered(*face, u, c0 - 1)) {
            faces[i] &= !(1 << (2 * c + 1));
        }
        if (b0..b1).all(|u| covered(*face, u, c1)) {
            faces[i] &= !(1 << (2 * c));
        }
    }
}

/// A stack's held model, built the first time it is held and kept.
pub fn held_mesh(stack: &Stack) -> Rc<HeldMesh> {
    let k = key(stack);
    HELD_MESHES.with(|cache| {
        if let Some(m) = cache.borrow().get(&k) {
            return m.clone();
        }
        let m = Rc::new(build_held(stack));
        cache.borrow_mut().insert(k, m.clone());
        m
    })
}

/// Turns a tool's boxes and grip across the handle, so its head swings to the other side of the hand. The axis is
/// the middle of the handle: the pieces in the lowest part of the model, which are handle alone.
fn mirror_about_handle(look: &Look, boxes: &mut [Bx], grip: &mut Vec3) {
    let (lo, hi) = item_look::bounds(&look.pieces);
    let cut = lo[1] + 0.4 * (hi[1] - lo[1]);
    let xs: Vec<f32> = look
        .pieces
        .iter()
        .filter(|p| (p.min[1] + p.max[1]) * 0.5 < cut)
        .map(|p| (p.min[0] + p.max[0]) * 0.5)
        .collect();
    if xs.is_empty() {
        return;
    }
    let axis = xs.iter().sum::<f32>() / xs.len() as f32;
    for b in boxes.iter_mut() {
        let (a, c) = (b.min[0], b.max[0]);
        b.min[0] = 2.0 * axis - c;
        b.max[0] = 2.0 * axis - a;
    }
    grip.x = 2.0 * axis - grip.x;
}

fn build_held(stack: &Stack) -> HeldMesh {
    let mut look = item_look::of(stack);
    // A bow in the hand is its frame alone: the string is drawn each frame (`bow_string`), straight or drawn back.
    if let Stack::Gear(g) = stack {
        if let Some(def) = orvale_core::bow::def(g.item) {
            look.pieces = orvale_core::item_forge::bow_frame(&def.look);
        }
    }
    let mut boxes = boxes(&look);
    let mut grip = grip_point(&look);
    // A bow is held at its handle, the middle of the hand-coloured voxels.
    if let Stack::Gear(g) = stack {
        if let Some(def) = orvale_core::bow::def(g.item) {
            let hands: Vec<&Bx> = boxes.iter().filter(|b| b.rgb == def.look.grip).collect();
            if !hands.is_empty() {
                let n = hands.len() as f32;
                let mut c = Vec3::ZERO;
                for b in &hands {
                    c += (Vec3::from(b.min) + Vec3::from(b.max)) * 0.5 / n;
                }
                grip = c;
            }
        }
    }
    if item_look::holds_mirrored(stack) {
        mirror_about_handle(&look, &mut boxes, &mut grip);
    }
    // A spear is held a third of the way up its shaft, so the butt trails behind the fist and the head leads.
    if is_spear(stack) {
        let (lo, hi) = item_look::bounds(&look.pieces);
        grip.y = lo[1] + 0.34 * (hi[1] - lo[1]);
    }
    let mut faces = vec![0x3Fu8; boxes.len()];
    if look.form == Form::Block {
        hide_shell_faces(&boxes, &mut faces);
    }
    // The enchant outline follows the voxels as the drop's rim does; a block or a very big model uses a banded shell.
    let voxels = boxes.len() <= VOXEL_OUTLINE_MAX && look.form != Form::Block;
    let (rim_shell, rim_faces) = if voxels {
        (boxes.clone(), open_faces(&boxes))
    } else {
        outline_boxes(&boxes, look.form)
    };
    let rim_clear = if boxes.len() <= VOXEL_OUTLINE_MAX {
        Vec::new()
    } else {
        rim_shell
            .iter()
            .map(|b| Bx {
                min: b.min.map(|v| v - HELD_RIM * 0.4),
                max: b.max.map(|v| v + HELD_RIM * 0.4),
                ..*b
            })
            .collect()
    };
    HeldMesh {
        rim_shell,
        rim_faces,
        rim_clear,
        grip,
        mirrored: item_look::holds_mirrored(stack),
        bow: matches!(stack, Stack::Gear(g) if orvale_core::bow::def(g.item).is_some()),
        form: look.form,
        sword: is_sword(stack),
        spear: is_spear(stack),
        boxes,
        faces,
    }
}

/// Is the stack a spear: a fighting tool whose weapon line is the spear.
pub(crate) fn is_spear(stack: &Stack) -> bool {
    is_sword(stack)
        && matches!(stack, Stack::Gear(g) if orvale_core::gameplay::weapons::kind_of(g.item)
            == orvale_core::gameplay::weapons::Kind::Spear)
}

/// Is the stack a sword: a gear piece whose tool layer is the fight action.
pub(crate) fn is_sword(stack: &Stack) -> bool {
    match stack {
        Stack::Gear(gear) => matches!(
            gear.def().map(|d| d.layer),
            Some(orvale_core::gameplay::item::Layer::Tool(
                orvale_core::gameplay::action::Action::Fight
            ))
        ),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use orvale_core::gameplay::item::Gear;

    /// Vertices one drop pushes at each detail level, for a few items (3 copies = a stack of 3). `cargo test --release
    /// -p terrane_app --lib drop_vertex_bench -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn drop_vertex_bench() {
        use crate::actor::Frame;
        let mut ench = Gear::new("orvale:rime_sword");
        ench.enchants = vec![orvale_core::gameplay::enchant::Enchantment {
            key: "orvale:keenedge",
            level: 2,
        }];
        let items = [
            (
                "oak_log",
                Stack::Material {
                    key: "orvale:oak_log",
                    count: 1,
                },
            ),
            (
                "cobble",
                Stack::Material {
                    key: "cobble",
                    count: 1,
                },
            ),
            ("rime_sword", Stack::Gear(Gear::new("orvale:rime_sword"))),
            ("sword_ench", Stack::Gear(ench)),
        ];
        for (name, st) in items {
            let mesh = drop_mesh(&st);
            for (d, dn, copies) in [
                (Detail::Full, "full", 1),
                (Detail::Full, "full x3", 3),
                (Detail::Near, "near", 1),
            ] {
                let mut f = Frame::default();
                draw_drop(
                    &mut f,
                    &mesh,
                    Vec3::ZERO,
                    0.0,
                    1.0,
                    copies,
                    Vec3::new(0.0, 1.0, 3.0),
                    Vec3::ZERO,
                    1.0,
                    d,
                );
                println!("DROPVERTS {name} {dn}: {}", f.world.len());
            }
        }
    }

    fn mat(key: &'static str) -> Stack {
        Stack::Material { key, count: 1 }
    }

    /// CPU cost of one held frame's model: the look, its boxes and the vertices pushed for them. Run with
    /// `cargo test --release -p terrane_app held_block_bench -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn held_block_bench() {
        use crate::actor::Frame;
        for key in ["brick", "coal_ore", "trunk"] {
            let stack = mat(Box::leak(key.to_string().into_boxed_str()));
            let t = std::time::Instant::now();
            let mut frame = Frame::default();
            let n = 200;
            for _ in 0..n {
                frame.clear();
                draw_held(
                    &mut frame,
                    &stack,
                    Mat4::IDENTITY,
                    1.0,
                    None,
                    [200, 150, 120],
                    0.0,
                    &terrane_core::moves::REST,
                );
            }
            let per = t.elapsed().as_secs_f64() * 1e3 / n as f64;
            eprintln!(
                "HELD_BENCH {key}: {per:.3} ms per frame, {} verts",
                frame.hand.len() + frame.world.len()
            );
        }
    }

    #[test]
    fn every_kind_has_an_icon() {
        for s in [
            mat("orvale:oak_log"),
            mat("grass_tuft"),
            mat("stone"),
            Stack::Gear(Gear::new("orvale:oak_axe")),
            Stack::Gear(Gear::new("orvale:hearth_cloak")),
            Stack::Gear(Gear::new("orvale:seedling_charm")),
        ] {
            let px = icon_pixels(&s);
            let drawn = px.chunks(4).filter(|p| p[3] > 0).count();
            assert!(drawn > ICON_PX * ICON_PX / 10, "{s:?} draws {drawn} pixels");
        }
    }

    /// The grass icon is mostly green, has clear sky between its blades (not a filled square), and is taller than
    /// its foot is wide.
    #[test]
    fn grass_icon_is_a_tuft() {
        let px = icon_pixels(&mat("grass_tuft"));
        let mut green = 0;
        let mut drawn = 0;
        for p in px.chunks(4).filter(|p| p[3] > 200) {
            drawn += 1;
            if p[1] > p[0] && p[1] > p[2] {
                green += 1;
            }
        }
        assert!(green * 2 > drawn, "green {green} of {drawn}");
        // Not a filled square: well under the whole picture is drawn.
        assert!(drawn < ICON_PX * ICON_PX / 2, "drawn {drawn}");
    }

    /// Contact sheet of the creative menu's items (the ones whose id has one of the comma-separated words in
    /// `TERRANE_ICON_FILTER`, or all) written to `TERRANE_ICON_AUDIT`, with their ids, row by row, in `<file>.txt`.
    /// Unlike `icon_sheet` it reads the creative list, so every item the menu offers is on it, trapdoors and signs
    /// included.
    #[test]
    fn icon_audit_sheet() {
        let Ok(out) = std::env::var("TERRANE_ICON_AUDIT") else {
            return;
        };
        // The game registers its axis logs at startup; without it the lying logs would be listed as items.
        orvale_core::logs::register();
        let filter = std::env::var("TERRANE_ICON_FILTER").unwrap_or_default();
        let words: Vec<&str> = filter.split(',').filter(|w| !w.is_empty()).collect();
        let list: Vec<_> = orvale_core::gameplay::creative::by_id()
            .into_iter()
            .filter(|l| words.is_empty() || words.iter().any(|w| l.id.contains(w)))
            .collect();
        let cols = 16usize;
        let cell = ICON_PX + 4;
        let (w, h) = (cols * cell, list.len().div_ceil(cols).max(1) * cell);
        let mut img = vec![0u8; w * h * 4];
        for px in img.chunks_exact_mut(4) {
            px.copy_from_slice(&[0x2A, 0x2F, 0x43, 255]);
        }
        let mut names = String::new();
        for (i, l) in list.iter().enumerate() {
            let Some(stack) = orvale_core::gameplay::creative::stack_for(&l.id, 1) else {
                continue;
            };
            let icon = icon_pixels(&stack);
            let (ox, oy) = ((i % cols) * cell + 2, (i / cols) * cell + 2);
            for y in 0..ICON_PX {
                for x in 0..ICON_PX {
                    let src = &icon[(y * ICON_PX + x) * 4..][..4];
                    let a = src[3] as u32;
                    let o = ((oy + y) * w + ox + x) * 4;
                    for c in 0..3 {
                        img[o + c] =
                            ((src[c] as u32 * a + img[o + c] as u32 * (255 - a)) / 255) as u8;
                    }
                }
            }
            names.push_str(&format!("row {} col {}: {}\n", i / cols, i % cols, l.id));
        }
        let file = std::fs::File::create(&out).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&img).unwrap();
        std::fs::write(format!("{out}.txt"), names).unwrap();
    }

    /// Writes every item's icon into one sheet when `TERRANE_ICON_SHEET` names a file, for looking at by eye.
    #[test]
    fn icon_sheet() {
        let Ok(path) = std::env::var("TERRANE_ICON_SHEET") else {
            return;
        };
        let mut stacks: Vec<Stack> = orvale_core::blocks::DEFS
            .iter()
            .filter(|d| orvale_core::gameplay::inventory::item_block(d.name).is_some())
            .map(|d| mat(d.name))
            .collect();
        // The forge's items first, so a look at the sheet starts with them.
        let mut forged: Vec<Stack> = Vec::new();
        for k in [
            "orvale:iron_knife",
            "orvale:gold_knife",
            "orvale:diamond_knife",
            "blast_furnace",
            "smoker",
            "cutting_board",
            "orvale:iron_bars",
            "orvale:gold_bars",
            "orvale:sunbrass_ingot",
            "orvale:azure_steel_ingot",
            "orvale:glow_steel_ingot",
            "orvale:rime_diamond_ingot",
            "orvale:verdant_ingot",
            "orvale:coal",
            "orvale:lapis_lazuli",
            "orvale:diamond",
            "orvale:emerald",
            "orvale:redspark_dust",
            "orvale:gem_dust",
            "orvale:oak_log",
            "orvale:sap",
            "oak_sapling",
            "orvale:stick",
            "orvale:ember",
            "orvale:pearl",
            "orvale:honeycomb",
            "orvale:wheat",
            "orvale:wheat_seeds",
            "orvale:barley",
            "orvale:barley_seeds",
            "orvale:rice",
            "orvale:rice_seeds",
            "orvale:corn",
            "orvale:corn_seeds",
            "orvale:onion",
            "orvale:onion_seeds",
            "orvale:carrot",
            "orvale:potato",
            "orvale:golden_carrot",
            "orvale:baked_potato",
            "orvale:carrot_cake_slice",
            "orvale:cherry_pie_slice",
            "orvale:wheat_pretzel",
            "orvale:honey_biscuit",
            "orvale:wheat_flour",
            "orvale:barley_flour",
            "orvale:wheat_bread",
            "orvale:barley_bread",
        ] {
            forged.push(mat(k));
        }
        for def in orvale_core::gameplay::data::ITEMS {
            forged.push(Stack::Gear(Gear::new(def.key)));
        }
        forged.append(&mut stacks);
        let stacks = forged;
        let cols = 10;
        let cell = ICON_PX + 8;
        let rows = stacks.len().div_ceil(cols);
        let (w, h) = (cols * cell, rows * cell);
        let mut img = vec![0u8; w * h * 4];
        for px in img.chunks_mut(4) {
            px.copy_from_slice(&[0x2A, 0x2F, 0x43, 255]);
        }
        for (i, s) in stacks.iter().enumerate() {
            let icon = icon_pixels(s);
            let (ox, oy) = ((i % cols) * cell + 4, (i / cols) * cell + 4);
            for y in 0..ICON_PX {
                for x in 0..ICON_PX {
                    let src = &icon[(y * ICON_PX + x) * 4..][..4];
                    let a = src[3] as u32;
                    let o = ((oy + y) * w + ox + x) * 4;
                    for c in 0..3 {
                        img[o + c] =
                            ((src[c] as u32 * a + img[o + c] as u32 * (255 - a)) / 255) as u8;
                    }
                }
            }
        }
        let file = std::fs::File::create(&path).unwrap();
        let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&img).unwrap();
    }
}

/// The companion at your side as the world draws it: its motion (`crate::follow`) and its model, built once per
/// companion and kept until another takes its place.
#[derive(Default)]
pub struct Pet {
    pub follow: crate::follow::Follow,
    /// The item key, its model's boxes and open faces, and the middle of its bounds (model units).
    mesh: Option<(&'static str, Rc<DropMesh>, Vec3)>,
}

/// Block edge of the companion model at the two sizes. A companion fits a unit box, so this is its size in blocks.
pub const PET_SIZE: f32 = 0.46;
pub const PET_SIZE_SMALL: f32 = 0.32;
/// Closer to the eye than this, the companion is not drawn, so it never fills the screen as the camera passes it.
const PET_NEAR: f32 = 0.45;

impl Pet {
    /// Draws the companion `key` (or nothing, and forgets its place, for `None`). `eye` is the player's eye, `fwd` the
    /// view direction, `cam` the camera, `now` a clock in seconds.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        frame: &mut Frame,
        key: Option<&'static str>,
        show: orvale_core::gameplay::companion::Show,
        eye: Vec3,
        fwd: Vec3,
        cam: Vec3,
        now: f32,
    ) {
        let Some(key) = key.filter(|_| show.visible) else {
            self.follow.reset();
            return;
        };
        if self.mesh.as_ref().map(|m| m.0) != Some(key) {
            let stack = Stack::Gear(orvale_core::gameplay::item::Gear::new(key));
            let mesh = drop_mesh(&stack);
            let (lo, hi) = item_look::bounds(&item_look::of(&stack).pieces);
            let mid = (Vec3::from_array(lo) + Vec3::from_array(hi)) * 0.5;
            self.mesh = Some((key, mesh, mid));
        }
        let Some((_, mesh, mid)) = self.mesh.as_ref() else {
            return;
        };
        let size = if show.small { PET_SIZE_SMALL } else { PET_SIZE };
        let spec = crate::follow::Spec {
            side: if show.right { 0.85 } else { -0.85 },
            bob: if show.bob { 0.07 } else { 0.0 },
            // The smaller one rides a little higher, nearer the shoulder.
            up: if show.small { -0.28 } else { -0.38 },
            ..crate::follow::Spec::default()
        };
        let target = crate::follow::anchor(eye, fwd, &spec);
        let face = Vec3::new(fwd.x, 0.0, fwd.z).normalize_or(Vec3::Z);
        let (at, yaw) = self.follow.step(target, face, now, &spec);
        if at.distance(cam) < PET_NEAR {
            return;
        }
        // A slight nod with the bob, so it floats rather than slides on a rail.
        let tilt = if show.bob {
            0.06 * (now * 2.1 + 0.9).cos()
        } else {
            0.0
        };
        let m = Mat4::from_translation(at)
            * Mat4::from_rotation_y(yaw)
            * Mat4::from_rotation_x(tilt)
            * Mat4::from_scale(Vec3::splat(size))
            * Mat4::from_translation(-*mid);
        frame.boxes_faces(Layer::World, m, &mesh.boxes, Some(&mesh.open), 255);
    }
}

/// `cargo test --release -p terrane_app pet_sheet -- --ignored`: every companion from the front, three-quarter, side
/// and back, at 192 pixels each, one row per companion, written to `PET_SHEET` (default `/tmp/pet_sheet.png`). For
/// reviewing the models, not a check.
#[cfg(test)]
mod pet_sheet {
    use super::*;

    #[test]
    #[ignore]
    fn pet_sheet() {
        const PX: usize = 192;
        let views = [0.0f32, 0.7, FRAC_PI_2, std::f32::consts::PI];
        let all = orvale_core::gameplay::companion::ALL;
        let (w, h) = (PX * views.len(), PX * all.len());
        let mut img = vec![0u8; w * h * 4];
        for (row, c) in all.iter().enumerate() {
            let look = item_look::of(&Stack::Gear(orvale_core::gameplay::item::Gear::new(c.key)));
            let bx = boxes(&look);
            for (col, yaw) in views.iter().enumerate() {
                let v = View {
                    yaw: *yaw,
                    pitch: 0.25,
                    roll: 0.0,
                    fill: 0.86,
                };
                let pic = icon_bake::bake(&bx, PX, v, None);
                for y in 0..PX {
                    for x in 0..PX {
                        let s = (y * PX + x) * 4;
                        let d = ((row * PX + y) * w + col * PX + x) * 4;
                        let a = pic[s + 3] as u32;
                        // Over the night panel colour, so the shade reads as it does in the book.
                        let bg = [0x2Au32, 0x2F, 0x43];
                        for i in 0..3 {
                            img[d + i] = ((pic[s + i] as u32 * a + bg[i] * (255 - a)) / 255) as u8;
                        }
                        img[d + 3] = 255;
                    }
                }
            }
        }
        let path = std::env::var("PET_SHEET").unwrap_or_else(|_| "/tmp/pet_sheet.png".into());
        let f = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
        let mut enc = png::Encoder::new(f, w as u32, h as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().unwrap().write_image_data(&img).unwrap();
    }
}

/// `cargo test --release -p terrane_app pet_bench -- --ignored --nocapture`: the cost of drawing the companion for a
/// frame (the follow step and its triangles), for each companion. For the perf rule, not a check.
#[cfg(test)]
mod pet_bench {
    use super::*;

    #[test]
    #[ignore]
    fn pet_bench() {
        let show = orvale_core::gameplay::companion::Show::default();
        for c in orvale_core::gameplay::companion::ALL {
            let mut pet = Pet::default();
            let mut frame = Frame::default();
            let n = 20_000;
            let t = std::time::Instant::now();
            let mut tris = 0;
            for i in 0..n {
                frame.clear();
                let x = i as f32 * 0.05;
                pet.draw(
                    &mut frame,
                    Some(c.key),
                    show,
                    Vec3::new(x, 60.0, 0.0),
                    Vec3::X,
                    Vec3::new(x - 4.0, 61.0, 0.0),
                    i as f32 / 60.0,
                );
                tris = frame.world.len() / 3;
            }
            let us = t.elapsed().as_secs_f64() * 1e6 / n as f64;
            println!("pet_bench {:24} {:5} tris {:6.2} us/frame", c.key, tris, us);
        }
    }
}

#[cfg(test)]
mod fx_tests {
    use super::*;

    #[test]
    fn common_material_wants_nothing() {
        let w = fx_wants(&Stack::Material {
            key: "orvale:oak_log",
            count: 1,
        });
        assert!(!w.shimmer);
        assert!(w.sparkles.is_none());
    }

    #[test]
    fn divine_gear_sparkles_with_four_stars() {
        let w = fx_wants(&Stack::Gear(orvale_core::gameplay::item::Gear::new(
            "orvale:rime_helmet",
        )));
        assert_eq!(w.sparkles.map(|s| s.1), Some(4));
        assert!(!w.shimmer);
    }
}
