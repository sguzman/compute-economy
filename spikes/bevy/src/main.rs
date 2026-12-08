use bevy::prelude::*;
use compute_economy::economy::{Business, Hardware};
use compute_economy::presentation::{Overview, Theme, money};

fn rgb(value: u32) -> Color {
    Color::srgb_u8((value >> 16) as u8, (value >> 8) as u8, value as u8)
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Compute Economy — Bevy renderer experiment".into(),
                resolution: (1280., 720.).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    let theme = if std::env::args().any(|arg| arg == "--light") {
        Theme::Light
    } else {
        Theme::Dark
    };
    let p = theme.palette();
    let mut firm = Business::new(1_000_000, 42).unwrap();
    firm.buy(Hardware::Balanced, 2).unwrap();
    let view = Overview::from_business(&firm).unwrap();
    commands.insert_resource(ClearColor(rgb(p.canvas)));
    commands.spawn((
        Node {
            width: Val::Percent(100.),
            height: Val::Percent(100.),
            padding: UiRect::all(Val::Px(24.)),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(20.),
            ..default()
        },
        BackgroundColor(rgb(p.canvas)),
    )).with_children(|root| {
        root.spawn((Text::new("COMPUTE ECONOMY   /   DAY 000"), TextFont { font_size: 20., ..default() }, TextColor(rgb(p.accent))));
        root.spawn((Text::new("Business overview"), TextFont { font_size: 32., ..default() }, TextColor(rgb(p.text))));
        root.spawn(Node { flex_direction: FlexDirection::Row, column_gap: Val::Px(16.), ..default() }).with_children(|row| {
            for (label, value) in [
                ("NET ASSETS", money(view.net_assets)),
                ("LIQUID CAPITAL", money(view.cash.into())),
                ("OPERATING PROFIT", money(view.profit)),
            ] {
                row.spawn((
                    Node { flex_grow: 1., padding: UiRect::all(Val::Px(20.)), flex_direction: FlexDirection::Column, row_gap: Val::Px(8.), ..default() },
                    BackgroundColor(rgb(p.panel)),
                )).with_children(|card| {
                    card.spawn((Text::new(label), TextFont { font_size: 14., ..default() }, TextColor(rgb(p.secondary))));
                    card.spawn((Text::new(value), TextFont { font_size: 32., ..default() }, TextColor(rgb(p.text))));
                });
            }
        });
        for line in [
            format!("Electricity  {} / kWh", money(view.energy_quote.into())),
            format!("Mining  {} / unit", money(view.mining_quote.into())),
            format!("Inference  {} / unit", money(view.inference_quote.into())),
            format!("Compute capacity  {} units", view.capacity),
            "Renderer baseline — read-only, no gameplay controls in this candidate yet.".to_owned(),
        ] {
            root.spawn((Text::new(line), TextFont { font_size: 18., ..default() }, TextColor(rgb(p.text))));
        }
    });
}
