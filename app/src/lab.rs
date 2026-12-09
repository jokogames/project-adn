//! The lab as the app holds it: the simulation, how fast its time goes, and which life form is
//! being looked at. Nothing here steers a life form: a click only picks one to inspect.

use adn_sim::{Event, LifeId, Params, STEP, World};
use bevy::input::touch::Touches;
use bevy::prelude::*;

/// How many times faster than real time the lab can run.
pub const SPEEDS: [f32; 9] = [0.25, 0.5, 1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0];
const DEFAULT_SPEED: usize = 2;
/// Beyond this many steps in one frame the lab stops catching up and simply runs slower: better
/// than a frame that never ends.
const MAX_STEPS_PER_FRAME: u32 = 240;

#[derive(Resource)]
pub struct Lab {
    pub world: World,
    /// The settings as the panel shows them; the world follows them at once.
    pub params: Params,
    /// Index in `SPEEDS`.
    pub speed: usize,
    pub paused: bool,
    pub selected: Option<LifeId>,
    /// Lab time owed and not yet stepped.
    owed: f32,
}

impl Lab {
    fn new(params: Params) -> Self {
        Self {
            world: World::new(params.clone()),
            params,
            speed: DEFAULT_SPEED,
            paused: false,
            selected: None,
            owed: 0.0,
        }
    }

    pub fn time_scale(&self) -> f32 {
        SPEEDS[self.speed]
    }

    pub fn faster(&mut self) {
        self.speed = (self.speed + 1).min(SPEEDS.len() - 1);
    }

    pub fn slower(&mut self) {
        self.speed = self.speed.saturating_sub(1);
    }

    /// The settings changed: the world uses them from its next step.
    pub fn apply_params(&mut self) {
        self.world.set_params(self.params.clone());
    }

    /// A new lab, with a new seed and the current settings.
    pub fn renew(&mut self) {
        self.params.seed = fresh_seed();
        self.world = World::new(self.params.clone());
        self.selected = None;
        self.owed = 0.0;
    }
}

/// A panel: a click on it is for the panel, not for the lab beneath.
#[derive(Component)]
pub struct Blocks;

/// What happened in the lab since the last frame, for the view to show.
#[derive(Message, Clone)]
pub struct LabEvent(pub Event);

pub struct LabPlugin;

impl Plugin for LabPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Lab::new(Params {
            seed: fresh_seed(),
            ..Params::default()
        }))
        .add_message::<LabEvent>()
        .add_systems(Update, (keyboard, pick, advance).chain());
    }
}

fn advance(time: Res<Time<Real>>, mut lab: ResMut<Lab>, mut events: MessageWriter<LabEvent>) {
    let lab = &mut *lab;
    if !lab.paused {
        // A long frame (the tab was hidden, the window dragged) is not owed in full.
        lab.owed += time.delta_secs().min(0.25) * lab.time_scale();
        let mut steps = 0;
        while lab.owed >= STEP && steps < MAX_STEPS_PER_FRAME {
            lab.world.step();
            lab.owed -= STEP;
            steps += 1;
        }
        if steps == MAX_STEPS_PER_FRAME {
            lab.owed = 0.0;
        }
    }
    events.write_batch(lab.world.drain_events().map(LabEvent));
    if let Some(id) = lab.selected
        && lab.world.get(id).is_none()
    {
        lab.selected = None;
    }
}

fn keyboard(keys: Res<ButtonInput<KeyCode>>, mut lab: ResMut<Lab>) {
    if keys.just_pressed(KeyCode::Space) {
        lab.paused = !lab.paused;
    }
    if keys.any_just_pressed([KeyCode::Equal, KeyCode::NumpadAdd, KeyCode::ArrowRight]) {
        lab.faster();
    }
    if keys.any_just_pressed([KeyCode::Minus, KeyCode::NumpadSubtract, KeyCode::ArrowLeft]) {
        lab.slower();
    }
    if keys.just_pressed(KeyCode::KeyN) {
        lab.renew();
    }
    if keys.just_pressed(KeyCode::Escape) {
        lab.selected = None;
    }
}

/// A click or a touch on the lab picks the life form under it to inspect, or lets go of it.
fn pick(
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    windows: Query<&Window>,
    cameras: Query<(&Camera, &GlobalTransform)>,
    panels: Query<(&ComputedNode, &UiGlobalTransform, &InheritedVisibility), With<Blocks>>,
    mut lab: ResMut<Lab>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let pressed = if mouse.just_pressed(MouseButton::Left) {
        window.cursor_position()
    } else {
        touches
            .iter_just_pressed()
            .next()
            .map(|touch| touch.position())
    };
    let Some(point) = pressed else {
        return;
    };
    let physical = point * window.scale_factor();
    let on_panel = panels.iter().any(|(node, transform, visible)| {
        visible.get() && !node.is_empty() && node.contains_point(*transform, physical)
    });
    if on_panel {
        return;
    }
    let Ok((camera, camera_transform)) = cameras.single() else {
        return;
    };
    if let Ok(position) = camera.viewport_to_world_2d(camera_transform, point) {
        lab.selected = lab.world.pick(position);
    }
}

/// A seed of its own for each new lab.
fn fresh_seed() -> u64 {
    #[cfg(target_arch = "wasm32")]
    {
        (js_sys::Date::now() * 1000.0) as u64 ^ (js_sys::Math::random() * 1e15) as u64
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1)
    }
}
