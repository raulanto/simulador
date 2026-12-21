//! Lo operativo de un sensor en el inspector: diagnóstico NAMUR NE 107 con la corriente del
//! lazo (NE 43), la unidad en que se muestra, sus alarmas ISA-18.2 con su modo y «Simular
//! falla» con los tipos de falla de instrumento (solo en modo prueba), y dónde se lee (la
//! línea de su burbuja ISA-5.1 en el plano).

use brew_core::{
    AlarmMode, Command, DisplayUnit, EditCommand, Location, Mode, Ne107, Permission, Plant, Sensor,
    SensorFault,
};
use ely_gpui_component::{
    buttons::ButtonVariant,
    data_display::{Badge, Tone},
    menus::{DropdownMenu, Menu, MenuItem},
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::views::readout;

fn run(
    this: &Entity<PlantWindow>,
    command: Command,
) -> impl Fn(&mut gpui::Window, &mut App) + use<> {
    let this = this.clone();
    move |_, cx| {
        let command = command.clone();
        this.update(cx, |w, cx| {
            w.run(command);
            cx.notify();
        })
    }
}

fn set(sensor: Sensor) -> Command {
    Command::Edit(EditCommand::SetSensor {
        sensor: Box::new(sensor),
    })
}

fn tone(s: Ne107) -> Tone {
    match s {
        Ne107::Ok => Tone::Success,
        Ne107::Failure => Tone::Danger,
        Ne107::FunctionCheck | Ne107::OutOfSpecification => Tone::Warning,
        Ne107::MaintenanceRequired => Tone::Info,
    }
}

pub fn detail(
    w: &PlantWindow,
    plant: &Plant,
    s: &Sensor,
    this: &Entity<PlantWindow>,
    cx: &App,
) -> impl IntoElement {
    let muted = cx.theme().colors.fg_muted;
    let rules = plant.can(&w.user, Permission::EditRules);
    let operate =
        plant.can(&w.user, Permission::OperateEquipment) && plant.project.mode == Mode::Test;
    let d = plant.diagnosis(&s.id);
    let mut diag = format!("NE 107 {} · {}", d.status.code(), d.status.label());
    if let Some(ma) = d.ma {
        diag.push_str(&format!(" · lazo {ma:.2} mA"));
    }
    if let Some(f) = s.fault {
        diag.push_str(&format!(" · falla simulada: {}", f.label()));
    }
    let project_unit = plant.project.settings.units.for_kind(s.kind);
    let units = std::iter::once((None, format!("La del proyecto ({})", project_unit.symbol())))
        .chain(
            DisplayUnit::options(s.kind)
                .iter()
                .map(|u| (Some(*u), format!("{} · UCUM «{}»", u.symbol(), u.ucum()))),
        )
        .fold(Menu::new(), |m, (u, label)| {
            let mut sensor = s.clone();
            sensor.display = u;
            m.item(
                MenuItem::new(label)
                    .disabled(!rules)
                    .on_click(run(this, set(sensor))),
            )
        });
    let places = Location::ALL.iter().fold(Menu::new(), |m, l| {
        let mut sensor = s.clone();
        sensor.location = *l;
        m.item(
            MenuItem::new(l.label())
                .disabled(!rules)
                .on_click(run(this, set(sensor))),
        )
    });
    let faults = SensorFault::ALL
        .iter()
        .map(|f| (Some(*f), f.label().to_string()))
        .chain(std::iter::once((None, "Quitar la falla".to_string())))
        .fold(Menu::new(), |m, (f, label)| {
            let cmd = Command::SetSensorFault {
                sensor_id: s.id.clone(),
                fault: f,
            };
            m.item(
                MenuItem::new(label)
                    .disabled(!operate)
                    .on_click(run(this, cmd)),
            )
        });
    let edit_alarms = plant.can(&w.user, Permission::EditAlarms);
    let alarms = s.alarms.iter().enumerate().map(|(i, a)| {
        // Suprimir o sacar de servicio pide motivo: esos modos abren el editor de alarmas.
        let modes = AlarmMode::ALL.iter().fold(Menu::new(), |m, mode| {
            let (this, id, mode) = (this.clone(), s.id.clone(), *mode);
            m.item(
                MenuItem::new(mode.label())
                    .disabled(!edit_alarms)
                    .on_click(move |_, cx| {
                        let id = id.clone();
                        this.update(cx, |w, cx| {
                            w.set_alarm_mode(id, i, mode, cx);
                            cx.notify();
                        })
                    }),
            )
        });
        let unit = plant.unit_of(s).symbol();
        let band = (plant.shown(s, a.value + a.deadband) - plant.shown(s, a.value)).abs();
        let band = format!("{band:.2}");
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_2()
            .child(Badge::new(a.limit.code()).tone(crate::theme::severity_tone(a.severity())))
            .child(div().child(format!(
                "{} {} {unit} · prioridad {} · banda {band} {unit} · retardos {:.0}/{:.0} s",
                if a.limit.is_high() { ">" } else { "<" },
                readout::number(plant, s, a.value),
                a.priority.label().to_lowercase(),
                a.on_delay_s,
                a.off_delay_s
            )))
            .child(
                DropdownMenu::new(format!("modo-{}-{i}", s.id), a.mode.label(), modes)
                    .variant(ButtonVariant::Ghost),
            )
    });
    div()
        .flex()
        .flex_col()
        .gap_1()
        .text_xs()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_2()
                .child(Badge::new(format!("NE 107 {}", d.status.code())).tone(tone(d.status)))
                .child(div().text_color(muted).child(diag)),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .child(
                    DropdownMenu::new(
                        format!("unidad-{}", s.id),
                        format!("Unidad: {}", plant.unit_of(s).symbol()),
                        units,
                    )
                    .variant(ButtonVariant::Outline),
                )
                .child(
                    DropdownMenu::new(
                        format!("lugar-{}", s.id),
                        format!("Se lee en: {}", s.location.label()),
                        places,
                    )
                    .variant(ButtonVariant::Outline),
                )
                .child(
                    DropdownMenu::new(format!("falla-{}", s.id), "Simular falla", faults)
                        .variant(ButtonVariant::Outline),
                ),
        )
        .children((!s.alarms.is_empty()).then(|| div().text_color(muted).child("Alarmas ISA-18.2")))
        .children(alarms)
}
