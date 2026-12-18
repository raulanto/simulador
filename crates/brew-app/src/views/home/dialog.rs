//! Diálogos del inicio: renombrar, borrar (pide escribir el nombre exacto) y volver al inicio
//! con cambios sin guardar.

use ely_gpui_component::{
    buttons::{Button, ButtonVariant},
    forms::Input,
    overlays::Dialog,
    theme::ActiveTheme,
};
use gpui::{App, Entity, IntoElement, ParentElement, Styled, div};

use crate::app::PlantWindow;
use crate::app::home::Dialog as Ask;

fn close(this: &Entity<PlantWindow>) -> impl Fn(&mut gpui::Window, &mut App) + 'static {
    let this = this.clone();
    move |_, cx| {
        this.update(cx, |w, cx| {
            w.home.dialog = None;
            cx.notify();
        })
    }
}

fn button(
    id: &'static str,
    label: &'static str,
    variant: ButtonVariant,
    this: &Entity<PlantWindow>,
    f: impl Fn(&mut PlantWindow, &mut gpui::Context<PlantWindow>) + 'static,
) -> Button {
    Button::new(id, label)
        .variant(variant)
        .on_click(crate::views::act_cx(this, f))
}

pub fn dialog(w: &PlantWindow, this: Entity<PlantWindow>, cx: &App) -> Option<impl IntoElement> {
    let ask = w.home.dialog.clone()?;
    let colors = &cx.theme().colors;
    let error = w
        .home
        .error
        .clone()
        .map(|e| div().text_sm().text_color(colors.danger).child(e));
    let input = w.form.field("inicio-dialogo").map(Input::new);
    let d = match &ask {
        Ask::Rename { name, .. } => Dialog::new("dlg-renombrar", format!("Renombrar «{name}»"), close(&this))
            .children(input)
            .children(error)
            .action({
                let this = this.clone();
                move |_| button("dlg-cancelar", "Cancelar", ButtonVariant::Ghost, &this, |w, _| w.home.dialog = None)
            })
            .action({
                let this = this.clone();
                move |_| button("dlg-ok", "Renombrar", ButtonVariant::Primary, &this, |w, cx| w.confirm(cx))
            }),
        Ask::Delete { name, .. } => Dialog::new("dlg-borrar", format!("Borrar «{name}»"), close(&this))
            .detail(format!(
                "Se borran el proyecto y su bitácora, y no se puede deshacer. Escribe «{name}» para confirmar. Si solo quieres quitarlo de la lista, archívalo."
            ))
            .children(input)
            .children(error)
            .action({
                let this = this.clone();
                move |_| button("dlg-cancelar", "Cancelar", ButtonVariant::Ghost, &this, |w, _| w.home.dialog = None)
            })
            .action({
                let this = this.clone();
                move |_| button("dlg-ok", "Borrar para siempre", ButtonVariant::Danger, &this, |w, cx| w.confirm(cx))
            }),
        Ask::Leave => Dialog::new("dlg-salir", "Hay cambios sin guardar", close(&this))
            .detail("El proyecto abierto tiene cambios que no están en la base.")
            .action({
                let this = this.clone();
                move |_| button("dlg-cancelar", "Seguir editando", ButtonVariant::Ghost, &this, |w, _| w.home.dialog = None)
            })
            .action({
                let this = this.clone();
                move |_| button("dlg-descartar", "Salir sin guardar", ButtonVariant::Danger, &this, |w, _| w.leave(false, true))
            })
            .action({
                let this = this.clone();
                move |_| button("dlg-guardar", "Guardar y salir", ButtonVariant::Primary, &this, |w, _| w.leave(true, false))
            }),
    };
    Some(d)
}
