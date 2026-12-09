//! What the lab looks like: one mesh rebuilt every frame holds the rays' bands and the life forms'
//! bodies; gizmos draw membranes, the rays' cores, the square, and the little flashes that mark a
//! birth, a mutation or a rupture.

use crate::lab::{Lab, LabEvent};
use adn_sim::{Event, Fate, LifeForm, Ray};
use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::NoFrustumCulling;
use bevy::gizmos::config::{DefaultGizmoConfigGroup, GizmoConfigStore, GizmoLineJoint};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::sprite_render::AlphaMode2d;
use std::f32::consts::TAU;

/// The water inside the square.
const WATER: Color = Color::srgb(0.014, 0.034, 0.05);
const OUTLINE_POINTS: usize = 40;
const NUCLEUS_POINTS: usize = 16;
/// Beyond this many flashes at once (a fast lab), new ones are not shown.
const MAX_EFFECTS: usize = 400;

pub struct ViewPlugin;

impl Plugin for ViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Effects>()
            .add_systems(Startup, setup)
            .add_systems(
                PostUpdate,
                (collect_effects, draw_mesh, draw_lines, draw_effects),
            );
    }
}

#[derive(Resource)]
struct Canvas(Handle<Mesh>);

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut gizmos: ResMut<GizmoConfigStore>,
    lab: Res<Lab>,
) {
    let side = lab.world.params().arena;
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(side, side))),
        MeshMaterial2d(materials.add(ColorMaterial::from_color(WATER))),
        Transform::from_xyz(0.0, 0.0, -1.0),
    ));

    let mesh = meshes.add(Shapes::default().into_mesh());
    commands.insert_resource(Canvas(mesh.clone()));
    commands.spawn((
        Mesh2d(mesh),
        MeshMaterial2d(materials.add(ColorMaterial {
            color: Color::WHITE,
            alpha_mode: AlphaMode2d::Blend,
            ..default()
        })),
        Transform::default(),
        // The mesh changes every frame; its bounds from the first frame would hide it.
        NoFrustumCulling,
    ));

    let (config, _) = gizmos.config_mut::<DefaultGizmoConfigGroup>();
    config.line.width = 1.5;
    config.line.joints = GizmoLineJoint::Round(4);
}

/// Triangles with a color at each corner, gathered for one frame.
#[derive(Default)]
struct Shapes {
    positions: Vec<[f32; 3]>,
    colors: Vec<[f32; 4]>,
    indices: Vec<u32>,
}

impl Shapes {
    fn vertex(&mut self, p: Vec2, color: [f32; 4]) -> u32 {
        self.positions.push([p.x, p.y, 0.0]);
        self.colors.push(color);
        self.positions.len() as u32 - 1
    }

    /// A filled outline: triangles from the center to each edge.
    fn fan(&mut self, center: Vec2, inner: [f32; 4], rim: &[Vec2], outer: [f32; 4]) {
        let c = self.vertex(center, inner);
        let first = self.positions.len() as u32;
        for &p in rim {
            self.vertex(p, outer);
        }
        let n = rim.len() as u32;
        for i in 0..n {
            self.indices.extend([c, first + i, first + (i + 1) % n]);
        }
    }

    fn quad(&mut self, corners: [Vec2; 4], color: [f32; 4]) {
        let [a, b, c, d] = corners.map(|p| self.vertex(p, color));
        self.indices.extend([a, b, c, a, c, d]);
    }

    fn write(self, mesh: &mut Mesh) {
        // An empty buffer is not something every GPU backend takes: one invisible triangle.
        let mut shapes = self;
        if shapes.indices.is_empty() {
            for _ in 0..3 {
                shapes.vertex(Vec2::ZERO, [0.0; 4]);
            }
            shapes.indices.extend([0, 1, 2]);
        }
        let n = shapes.positions.len();
        mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, shapes.positions);
        mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, vec![[0.0, 0.0, 1.0]; n]);
        mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, vec![[0.0, 0.0]; n]);
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, shapes.colors);
        mesh.insert_indices(Indices::U32(shapes.indices));
    }

    fn into_mesh(self) -> Mesh {
        let mut mesh = Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        );
        self.write(&mut mesh);
        mesh
    }
}

fn hsla(hue: f32, saturation: f32, lightness: f32, alpha: f32) -> Color {
    Color::hsla(
        hue.rem_euclid(360.0),
        saturation.clamp(0.0, 1.0),
        lightness.clamp(0.0, 1.0),
        alpha.clamp(0.0, 1.0),
    )
}

fn linear(color: Color) -> [f32; 4] {
    color.to_linear().to_f32_array()
}

/// The same color brighter than white, so that the bloom makes it glow.
fn glow(color: Color, strength: f32) -> Color {
    let c = color.to_linear();
    Color::LinearRgba(LinearRgba::new(
        c.red * strength,
        c.green * strength,
        c.blue * strength,
        c.alpha,
    ))
}

/// How a life form shows at this moment: growing, worn, or dissolving.
struct Look {
    alpha: f32,
    scale: f32,
    saturation: f32,
    lightness: f32,
}

impl Look {
    fn of(life: &LifeForm) -> Self {
        let health = life.health();
        let mut look = Self {
            alpha: 1.0,
            scale: life.scale(),
            saturation: life.traits.vividness,
            lightness: 0.36 + 0.14 * health,
        };
        if let Some(dying) = life.dying {
            let p = dying.progress();
            look.alpha = (1.0 - p).powi(2);
            match dying.fate {
                Fate::Ruptured => look.scale *= 1.0 + 0.5 * p,
                Fate::Faded => {
                    look.scale *= 1.0 - 0.4 * p;
                    look.saturation *= 1.0 - p;
                }
            }
        }
        look
    }
}

fn outline(life: &LifeForm, scale: f32, time: f32) -> Vec<Vec2> {
    life.traits
        .outline(life.position, life.rotation, scale, time, OUTLINE_POINTS)
        .collect()
}

fn draw_mesh(lab: Res<Lab>, canvas: Res<Canvas>, mut meshes: ResMut<Assets<Mesh>>) {
    let world = &lab.world;
    let half = world.half();
    let time = world.time() as f32;
    let mut shapes = Shapes::default();

    for ray in world.rays() {
        let i = ray.intensity();
        band(&mut shapes, ray, half, 1.0, [0.55, 0.45, 1.0, 0.13 * i]);
        band(&mut shapes, ray, half, 0.3, [0.8, 0.7, 1.0, 0.22 * i]);
    }

    for life in world.lives() {
        let look = Look::of(life);
        let hue = life.traits.hue;
        let rim = outline(life, look.scale, time);
        shapes.fan(
            life.position,
            linear(hsla(
                hue,
                look.saturation,
                look.lightness + 0.08,
                0.9 * look.alpha,
            )),
            &rim,
            linear(hsla(
                hue,
                look.saturation,
                look.lightness,
                0.45 * look.alpha,
            )),
        );
        let radius = life.traits.radius * look.scale * life.traits.nucleus;
        let wobble = Vec2::from_angle(life.rotation * 1.7) * radius * 0.25;
        let center = life.position + wobble;
        let nucleus: Vec<Vec2> = (0..NUCLEUS_POINTS)
            .map(|k| center + Vec2::from_angle(k as f32 / NUCLEUS_POINTS as f32 * TAU) * radius)
            .collect();
        shapes.fan(
            center,
            linear(hsla(hue + 40.0, look.saturation, 0.72, 0.95 * look.alpha)),
            &nucleus,
            linear(hsla(hue + 40.0, look.saturation, 0.6, 0.6 * look.alpha)),
        );
    }

    if let Some(mut mesh) = meshes.get_mut(&canvas.0) {
        shapes.write(&mut mesh);
    }
}

/// A ray's band, `share` of its width, inside the square.
fn band(shapes: &mut Shapes, ray: &Ray, half: f32, share: f32, color: [f32; 4]) {
    let offset = ray.width * share * 0.5;
    if let (Some((a, b)), Some((c, d))) =
        (ray.segment_in(half, -offset), ray.segment_in(half, offset))
    {
        shapes.quad([a, b, d, c], color);
    }
}

fn draw_lines(lab: Res<Lab>, real: Res<Time<Real>>, mut gizmos: Gizmos) {
    let world = &lab.world;
    let half = world.half();
    let time = world.time() as f32;

    gizmos.rect_2d(
        Isometry2d::IDENTITY,
        Vec2::splat(half * 2.0),
        Color::srgba(0.4, 0.6, 0.7, 0.35),
    );

    for ray in world.rays() {
        if let Some((a, b)) = ray.segment_in(half, 0.0) {
            let color = glow(Color::srgba(0.75, 0.65, 1.0, ray.intensity()), 2.5);
            gizmos.line_2d(a, b, color);
        }
    }

    for life in world.lives() {
        let look = Look::of(life);
        let health = life.health();
        let mut rim = outline(life, look.scale, time);
        let color = glow(
            hsla(
                life.traits.hue,
                look.saturation,
                0.72,
                look.alpha * (0.35 + 0.65 * health),
            ),
            1.0 + 0.8 * health,
        );
        if matches!(life.dying, Some(d) if d.fate == Fate::Ruptured) {
            // A torn membrane: pieces of it, drifting apart.
            for (k, pair) in rim.windows(2).enumerate() {
                if k % 3 != 0 {
                    gizmos.line_2d(pair[0], pair[1], color);
                }
            }
        } else {
            rim.push(rim[0]);
            gizmos.linestrip_2d(rim, color);
        }
    }

    if let Some(life) = lab.selected.and_then(|id| world.get(id)) {
        let pulse = (real.elapsed_secs() * 3.0).sin() * 2.0;
        gizmos
            .circle_2d(
                life.position,
                life.radius() * 1.7 + 6.0 + pulse,
                glow(Color::WHITE, 1.6),
            )
            .resolution(48);
    }
}

enum EffectKind {
    Birth,
    Mutation,
    Rupture,
    Fading,
}

struct Effect {
    kind: EffectKind,
    position: Vec2,
    hue: f32,
    age: f32,
}

impl Effect {
    fn life(&self) -> f32 {
        match self.kind {
            EffectKind::Birth => 1.2,
            EffectKind::Mutation => 0.6,
            EffectKind::Rupture => 0.9,
            EffectKind::Fading => 1.4,
        }
    }
}

#[derive(Resource, Default)]
struct Effects(Vec<Effect>);

fn collect_effects(
    lab: Res<Lab>,
    mut events: MessageReader<LabEvent>,
    mut effects: ResMut<Effects>,
) {
    for LabEvent(event) in events.read() {
        if effects.0.len() >= MAX_EFFECTS {
            continue;
        }
        let (kind, id, position) = match *event {
            Event::Born { id, position, .. } => (EffectKind::Birth, id, position),
            Event::Mutated { id, position, .. } => (EffectKind::Mutation, id, position),
            Event::Ruptured { id, position } => (EffectKind::Rupture, id, position),
            Event::Faded { id, position } => (EffectKind::Fading, id, position),
            Event::Ray { .. } => continue,
        };
        let hue = lab.world.get(id).map_or(0.0, |l| l.traits.hue);
        effects.0.push(Effect {
            kind,
            position,
            hue,
            age: 0.0,
        });
    }
}

fn draw_effects(real: Res<Time<Real>>, mut effects: ResMut<Effects>, mut gizmos: Gizmos) {
    let dt = real.delta_secs();
    effects.0.retain_mut(|effect| {
        effect.age += dt;
        let t = (effect.age / effect.life()).min(1.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        let fade = (1.0 - t).powi(2);
        match effect.kind {
            EffectKind::Birth => {
                let color = glow(hsla(effect.hue, 0.8, 0.75, fade), 2.0);
                gizmos
                    .circle_2d(effect.position, 4.0 + 40.0 * eased, color)
                    .resolution(40);
            }
            EffectKind::Mutation => {
                let color = glow(Color::srgba(1.0, 0.9, 0.35, fade), 3.0);
                for k in 0..6 {
                    let direction = Vec2::from_angle(k as f32 / 6.0 * TAU + effect.hue);
                    let from = effect.position + direction * (4.0 + 10.0 * eased);
                    gizmos.line_2d(from, from + direction * 6.0 * (1.0 - t), color);
                }
            }
            EffectKind::Rupture => {
                let color = glow(Color::srgba(1.0, 0.45, 0.25, fade), 2.5);
                gizmos
                    .circle_2d(effect.position, 10.0 + 55.0 * eased, color)
                    .resolution(40);
            }
            EffectKind::Fading => {
                let color = Color::srgba(0.6, 0.65, 0.7, 0.5 * fade);
                gizmos
                    .circle_2d(effect.position, 8.0 + 20.0 * eased, color)
                    .resolution(32);
            }
        }
        effect.age < effect.life()
    });
}
