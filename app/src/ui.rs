//! The panels over the lab: time (pause, speed, a new lab), the settings, and the inspector that
//! shows the strand of the life form picked. All text is French, like the people using it.

use crate::lab::{Blocks, Lab, SPEEDS};
use adn_sim::{BASES_PER_GENE, Base, Fate, Gene, Knob, LifeForm};
use bevy::prelude::*;
use bevy::ui_widgets::{Activate, Button};

const PANEL: Color = Color::srgba(0.025, 0.055, 0.075, 0.86);
const PANEL_BORDER: Color = Color::srgba(0.35, 0.6, 0.7, 0.3);
const BUTTON: Color = Color::srgba(0.1, 0.19, 0.24, 0.95);
const TEXT: Color = Color::srgb(0.87, 0.94, 0.96);
const MUTED: Color = Color::srgb(0.56, 0.68, 0.72);
const ACCENT: Color = Color::srgb(0.55, 0.9, 0.85);
const TRACK: Color = Color::srgba(1.0, 1.0, 1.0, 0.08);
/// Narrower than this, the settings start folded away.
const NARROW: f32 = 900.0;

pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        let font = {
            let mut fonts = app.world_mut().resource_mut::<Assets<Font>>();
            fonts.add(Font::from_bytes(
                include_bytes!("../assets/fonts/Saira.ttf").to_vec(),
            ))
        };
        app.insert_resource(Fonts(font))
            .insert_resource(ShowSettings(true))
            .add_systems(Startup, spawn)
            .add_systems(
                Update,
                (
                    refresh_texts,
                    refresh_bases,
                    refresh_bars,
                    show_panels,
                    fold_on_narrow_screens,
                ),
            );
    }
}

#[derive(Resource)]
struct Fonts(Handle<Font>);

impl Fonts {
    fn text(&self, size: f32) -> TextFont {
        TextFont {
            font: self.0.clone().into(),
            font_size: FontSize::Px(size),
            ..default()
        }
    }
}

#[derive(Resource)]
struct ShowSettings(bool);

/// A text that follows the lab.
#[derive(Component, Clone, Copy)]
enum Live {
    Pause,
    Speed,
    Stats,
    Knob(Knob),
    Title,
    Info,
    GeneValue(Gene),
    BaseLetter(usize),
}

#[derive(Component)]
struct SettingsPanel;

#[derive(Component)]
struct Inspector;

#[derive(Component)]
struct BaseCell(usize);

#[derive(Component)]
struct GeneBar(Gene);

fn panel_node(node: Node) -> (Node, BackgroundColor, BorderColor, Blocks) {
    (
        Node {
            padding: UiRect::all(px(10)),
            border: px(1).all(),
            border_radius: BorderRadius::all(px(10)),
            ..node
        },
        BackgroundColor(PANEL),
        BorderColor::all(PANEL_BORDER),
        Blocks,
    )
}

fn button(fonts: &Fonts, label: &str) -> impl Bundle {
    (
        Node {
            padding: UiRect::axes(px(10), px(4)),
            min_width: px(32),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(px(6)),
            ..default()
        },
        Button,
        BackgroundColor(BUTTON),
        children![(Text::new(label), fonts.text(15.0), TextColor(TEXT))],
    )
}

fn live_text(fonts: &Fonts, live: Live, size: f32, color: Color) -> impl Bundle {
    (live, Text::new(""), fonts.text(size), TextColor(color))
}

fn spawn(mut commands: Commands, fonts: Res<Fonts>) {
    let fonts = &*fonts;

    // Time, centered at the top. The row spanning the width lets clicks through; only the bar
    // itself blocks them.
    let bar = commands
        .spawn(panel_node(Node {
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::Center,
            column_gap: px(6),
            padding: UiRect::axes(px(8), px(6)),
            ..default()
        }))
        .id();
    let pause = commands
        .spawn((
            Node {
                padding: UiRect::axes(px(10), px(4)),
                min_width: px(78),
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            Button,
            BackgroundColor(BUTTON),
            children![live_text(fonts, Live::Pause, 15.0, TEXT)],
        ))
        .observe(|_: On<Activate>, mut lab: ResMut<Lab>| lab.paused = !lab.paused)
        .id();
    let slower = commands
        .spawn(button(fonts, "−"))
        .observe(|_: On<Activate>, mut lab: ResMut<Lab>| lab.slower())
        .id();
    let speed = commands
        .spawn((
            Node {
                min_width: px(44),
                justify_content: JustifyContent::Center,
                ..default()
            },
            children![live_text(fonts, Live::Speed, 16.0, ACCENT)],
        ))
        .id();
    let faster = commands
        .spawn(button(fonts, "+"))
        .observe(|_: On<Activate>, mut lab: ResMut<Lab>| lab.faster())
        .id();
    let renew = commands
        .spawn(button(fonts, "Nouveau labo"))
        .observe(|_: On<Activate>, mut lab: ResMut<Lab>| lab.renew())
        .id();
    let settings = commands
        .spawn(button(fonts, "Réglages"))
        .observe(|_: On<Activate>, mut show: ResMut<ShowSettings>| show.0 = !show.0)
        .id();
    commands
        .entity(bar)
        .add_children(&[pause, slower, speed, faster, renew, settings]);
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: px(8),
            left: px(0),
            right: px(0),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .add_child(bar);

    // What the lab has become, at the bottom.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            bottom: px(6),
            left: px(0),
            right: px(0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            ..default()
        },
        children![
            live_text(fonts, Live::Stats, 14.0, TEXT),
            (
                Text::new(
                    "Espace : pause · + / − : vitesse · N : nouveau labo · clic : inspecter une forme"
                ),
                fonts.text(12.0),
                TextColor(MUTED),
            ),
        ],
    ));

    spawn_settings(&mut commands, fonts);
    spawn_inspector(&mut commands, fonts);
}

fn spawn_settings(commands: &mut Commands, fonts: &Fonts) {
    let panel = commands
        .spawn((
            SettingsPanel,
            panel_node(Node {
                position_type: PositionType::Absolute,
                top: px(64),
                left: px(10),
                width: px(330),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                ..default()
            }),
        ))
        .with_child((
            Text::new("Réglages du labo"),
            fonts.text(17.0),
            TextColor(ACCENT),
        ))
        .id();
    for knob in Knob::ALL {
        let label = if knob.on_next_lab() {
            format!("{} *", knob.label())
        } else {
            knob.label().to_string()
        };
        let down = commands
            .spawn(button(fonts, "−"))
            .observe(move |_: On<Activate>, mut lab: ResMut<Lab>| {
                knob.nudge(&mut lab.params, -1);
                lab.apply_params();
            })
            .id();
        let up = commands
            .spawn(button(fonts, "+"))
            .observe(move |_: On<Activate>, mut lab: ResMut<Lab>| {
                knob.nudge(&mut lab.params, 1);
                lab.apply_params();
            })
            .id();
        let name = commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                children![(Text::new(label), fonts.text(14.0), TextColor(TEXT))],
            ))
            .id();
        let value = commands
            .spawn((
                Node {
                    width: px(62),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                children![live_text(fonts, Live::Knob(knob), 14.0, ACCENT)],
            ))
            .id();
        let row = commands
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(4),
                ..default()
            })
            .add_children(&[name, down, value, up])
            .id();
        commands.entity(panel).add_child(row);
    }
    commands.entity(panel).with_child((
        Text::new("* au prochain labo"),
        fonts.text(12.0),
        TextColor(MUTED),
    ));
}

fn base_color(base: Base) -> Color {
    match base {
        Base::A => Color::srgb(0.35, 0.8, 0.45),
        Base::C => Color::srgb(0.35, 0.6, 1.0),
        Base::G => Color::srgb(1.0, 0.75, 0.3),
        Base::T => Color::srgb(1.0, 0.42, 0.45),
    }
}

fn spawn_inspector(commands: &mut Commands, fonts: &Fonts) {
    let panel = commands
        .spawn((
            Inspector,
            panel_node(Node {
                position_type: PositionType::Absolute,
                top: px(64),
                right: px(10),
                width: px(310),
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                display: Display::None,
                ..default()
            }),
            children![
                live_text(fonts, Live::Title, 17.0, ACCENT),
                live_text(fonts, Live::Info, 13.0, TEXT),
            ],
        ))
        .id();
    for gene in Gene::ALL {
        let row = commands
            .spawn(Node {
                flex_direction: FlexDirection::Row,
                align_items: AlignItems::Center,
                column_gap: px(3),
                ..default()
            })
            .with_child((
                Node {
                    width: px(92),
                    ..default()
                },
                children![(Text::new(gene.label()), fonts.text(13.0), TextColor(MUTED))],
            ))
            .id();
        for k in 0..BASES_PER_GENE {
            let index = gene.index() * BASES_PER_GENE + k;
            commands.entity(row).with_child((
                BaseCell(index),
                Node {
                    width: px(18),
                    height: px(18),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(base_color(Base::A)),
                children![live_text(
                    fonts,
                    Live::BaseLetter(index),
                    12.0,
                    Color::srgb(0.04, 0.06, 0.08)
                )],
            ));
        }
        commands.entity(row).with_children(|row| {
            row.spawn((
                Node {
                    width: px(70),
                    height: px(6),
                    margin: UiRect::left(px(6)),
                    border_radius: BorderRadius::all(px(3)),
                    ..default()
                },
                BackgroundColor(TRACK),
                children![(
                    GeneBar(gene),
                    Node {
                        width: percent(0),
                        height: percent(100),
                        border_radius: BorderRadius::all(px(3)),
                        ..default()
                    },
                    BackgroundColor(ACCENT),
                )],
            ));
            row.spawn(live_text(fonts, Live::GeneValue(gene), 12.0, MUTED));
        });
        commands.entity(panel).add_child(row);
    }
}

fn show_panels(
    lab: Res<Lab>,
    show: Res<ShowSettings>,
    mut settings: Query<&mut Node, (With<SettingsPanel>, Without<Inspector>)>,
    mut inspector: Query<&mut Node, (With<Inspector>, Without<SettingsPanel>)>,
) {
    let display = |on: bool| if on { Display::Flex } else { Display::None };
    for mut node in &mut settings {
        let wanted = display(show.0);
        if node.display != wanted {
            node.display = wanted;
        }
    }
    for mut node in &mut inspector {
        let wanted = display(lab.selected.is_some());
        if node.display != wanted {
            node.display = wanted;
        }
    }
}

/// On a phone the settings would cover the lab: folded at first, a press on Réglages opens them.
fn fold_on_narrow_screens(
    windows: Query<&Window>,
    mut show: ResMut<ShowSettings>,
    mut done: Local<bool>,
) {
    if *done {
        return;
    }
    if let Ok(window) = windows.single()
        && window.width() > 0.0
    {
        *done = true;
        if window.width() < NARROW {
            show.0 = false;
        }
    }
}

fn decimal(value: f32, digits: usize) -> String {
    format!("{value:.digits$}").replace('.', ",")
}

fn duration(seconds: f64) -> String {
    let s = seconds as u64;
    match (s / 3600, (s / 60) % 60, s % 60) {
        (0, 0, s) => format!("{s} s"),
        (0, m, s) => format!("{m} min {s:02} s"),
        (h, m, _) => format!("{h} h {m:02} min"),
    }
}

fn stats(lab: &Lab) -> String {
    let census = lab.world.census();
    let totals = lab.world.totals();
    format!(
        "{} · {} formes · génération moyenne {} (max {}) · {} naissances · {} ruptures · {} mutations · diversité {}",
        duration(lab.world.time()),
        census.population,
        decimal(census.mean_generation, 1),
        census.max_generation,
        totals.births,
        totals.ruptures,
        totals.mutations,
        decimal(census.diversity, 2),
    )
}

fn info(life: &LifeForm) -> String {
    let origin = match life.parents {
        Some((a, b)) => format!("née de n° {a} et n° {b}"),
        None => "du labo d'origine".to_string(),
    };
    let state = match life.dying {
        None => "vivante",
        Some(d) if d.fate == Fate::Ruptured => "membrane rompue, se dissout",
        Some(_) => "s'éteint de vieillesse",
    };
    format!(
        "Génération {}, {origin}\nÂge {} · membrane {} % · {} mutation{}\n{state}",
        life.generation,
        duration(f64::from(life.age)),
        (life.health() * 100.0).round(),
        life.mutations,
        if life.mutations > 1 { "s" } else { "" },
    )
}

fn refresh_texts(lab: Res<Lab>, mut texts: Query<(&Live, &mut Text)>) {
    let selected = lab.selected.and_then(|id| lab.world.get(id));
    for (live, mut text) in &mut texts {
        let wanted = match *live {
            Live::Pause => if lab.paused { "Lecture" } else { "Pause" }.to_string(),
            Live::Speed => {
                let speed = SPEEDS[lab.speed];
                if speed < 1.0 {
                    format!("×{}", decimal(speed, 2).trim_end_matches('0'))
                } else {
                    format!("×{speed}")
                }
            }
            Live::Stats => stats(&lab),
            Live::Knob(knob) => knob.format(knob.get(&lab.params)).replace('.', ","),
            Live::Title => selected.map_or(String::new(), |l| format!("Forme n° {}", l.id)),
            Live::Info => selected.map_or(String::new(), info),
            Live::GeneValue(gene) => {
                selected.map_or(String::new(), |l| l.dna.raw(gene).to_string())
            }
            Live::BaseLetter(index) => {
                selected.map_or(String::new(), |l| l.dna.bases()[index].letter().to_string())
            }
        };
        if text.0 != wanted {
            text.0 = wanted;
        }
    }
}

fn refresh_bases(lab: Res<Lab>, mut cells: Query<(&BaseCell, &mut BackgroundColor)>) {
    let Some(life) = lab.selected.and_then(|id| lab.world.get(id)) else {
        return;
    };
    for (cell, mut background) in &mut cells {
        let wanted = base_color(life.dna.bases()[cell.0]);
        if background.0 != wanted {
            background.0 = wanted;
        }
    }
}

fn refresh_bars(lab: Res<Lab>, mut bars: Query<(&GeneBar, &mut Node)>) {
    let Some(life) = lab.selected.and_then(|id| lab.world.get(id)) else {
        return;
    };
    for (bar, mut node) in &mut bars {
        let wanted = percent(life.dna.value(bar.0) * 100.0);
        if node.width != wanted {
            node.width = wanted;
        }
    }
}
