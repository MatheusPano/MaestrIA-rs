//! Os detalhes de um plugin: o que ele é, o que faz, as teclas, o que pode e
//! onde mora. Abre pelo botão direito no ícone da barra e pelo menu do plugin
//! nas configurações.

use gpui::{
    Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled,
    Window, div, px,
};
use mx_plugins::PluginInfo;

use super::widgets::{Close, barrier, card, text_button};
use crate::app::host::StoreHost;
use crate::chrome::dialog::frame::BARRIER;
use crate::chrome::style::{MONO, hsla, theme};
use crate::rfw_view::plugin_glyph;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Details {
    pub name: String,
    pub byline: String,
    pub description: String,
    /// O nome curto do comando e a tecla dele, quando tem.
    pub commands: Vec<(String, Option<String>)>,
    pub permissions: Vec<String>,
    pub folder: String,
    pub dev: bool,
    pub icon: Option<String>,
}

/// "Versão 1.7.0 · Matheus Pano", sem o que faltar.
pub fn byline(version: &str, author: &str) -> String {
    let mut parts = Vec::new();
    if !version.is_empty() {
        parts.push(format!("Versão {version}"));
    }
    if !author.is_empty() {
        parts.push(author.to_owned());
    }
    parts.join(" · ")
}

fn capitalized(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// [keys]: (id do comando, tecla) já com o que você trocou nas configurações.
pub fn details_of(info: &PluginInfo, keys: &[(String, String)]) -> Details {
    let name = info.name().to_owned();
    let m = info.manifest.as_deref();
    Details {
        byline: m.map(|m| byline(&m.version, &m.author)).unwrap_or_default(),
        description: m.map(|m| m.description.clone()).unwrap_or_default(),
        commands: m
            .map(|m| {
                m.commands
                    .iter()
                    .map(|c| {
                        let key = keys.iter().find(|(id, _)| *id == c.id).map(|(_, k)| k.clone());
                        (capitalized(c.short_title(&name)), key)
                    })
                    .collect()
            })
            .unwrap_or_default(),
        permissions: m.map(|m| m.permissions.iter().map(|p| capitalized(p.label())).collect()).unwrap_or_default(),
        folder: info.dir.to_string_lossy().into_owned(),
        dev: info.linked,
        icon: m.and_then(|m| m.icon.clone()),
        name,
    }
}

pub struct DetailsDialog {
    host: Entity<StoreHost>,
    plugin: String,
    close: Close,
}

impl DetailsDialog {
    pub fn new(host: Entity<StoreHost>, plugin: String, close: Close) -> Self {
        DetailsDialog { host, plugin, close }
    }
}

fn keys_of(store: &mx_store::Store, plugin: &str) -> Vec<(String, String)> {
    crate::keymap::plugin_bindings(store)
        .into_iter()
        .filter(|(b, _)| b.plugin_id == plugin && b.args.is_none())
        .filter_map(|(b, chord)| Some((b.command.clone(), chord?.label(cfg!(target_os = "linux")))))
        .collect()
}

impl Render for DetailsDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = theme(cx);
        let store = &self.host.read(cx).store;
        let d = store
            .plugins()
            .and_then(|r| r.get(&self.plugin))
            .map(|info| details_of(&info, &keys_of(store, &self.plugin)))
            .unwrap_or_else(|| Details { name: self.plugin.clone(), ..Details::default() });
        let (fg, dim, faint) = (hsla(t.fg), hsla(t.fg_dim), hsla(t.fg_faint));
        let section = |label: &'static str| {
            div().pt(px(16.)).pb(px(6.)).text_size(px(14.)).font_weight(FontWeight::MEDIUM).text_color(faint).child(label)
        };

        let mut header = div().flex().items_center().gap(px(12.)).child(
            div()
                .size(px(40.))
                .flex_none()
                .rounded(px(10.))
                .bg(hsla(t.bg_active))
                .flex()
                .items_center()
                .justify_center()
                .child(plugin_glyph(d.icon.as_deref(), Some(std::path::Path::new(&d.folder)), 22., fg)),
        );
        let mut names = div().flex().flex_col().gap(px(2.)).child(
            div().text_size(px(18.)).font_weight(FontWeight::SEMIBOLD).text_color(fg).child(d.name.clone()),
        );
        if !d.byline.is_empty() {
            names = names.child(div().text_size(px(14.)).text_color(faint).child(d.byline.clone()));
        }
        header = header.child(names);

        let mut body = div().id("plugin-details").max_h(px(460.)).overflow_y_scroll().px(px(24.)).pb(px(8.)).child(header);
        if !d.description.is_empty() {
            body = body.child(div().pt(px(14.)).text_size(px(16.)).text_color(dim).child(d.description.clone()));
        }
        if !d.commands.is_empty() {
            body = body.child(section("Comandos"));
            for (label, key) in &d.commands {
                let mut row = div().flex().items_center().justify_between().gap(px(12.)).py(px(4.)).child(
                    div().text_size(px(16.)).text_color(dim).child(label.clone()),
                );
                if let Some(k) = key {
                    row = row.child(
                        div()
                            .flex_none()
                            .px(px(6.))
                            .py(px(2.))
                            .rounded(px(5.))
                            .bg(hsla(t.bg_active))
                            .font_family(MONO)
                            .text_size(px(14.))
                            .text_color(faint)
                            .child(k.clone()),
                    );
                }
                body = body.child(row);
            }
        }
        body = body.child(section("Pode"));
        if d.permissions.is_empty() {
            body = body.child(div().text_size(px(16.)).text_color(dim).child("Nada além de desenhar a própria janela"));
        }
        for p in &d.permissions {
            body = body.child(div().py(px(2.)).text_size(px(16.)).text_color(dim).child(p.clone()));
        }
        body = body.child(section(if d.dev { "Pasta (de desenvolvimento)" } else { "Pasta" })).child(
            div().font_family(MONO).text_size(px(14.)).text_color(faint).child(d.folder.clone()),
        );

        let (close, dismiss) = (self.close.clone(), self.close.clone());
        barrier(BARRIER, move |w, cx| dismiss(w, cx)).flex().items_center().justify_center().child(
            card(&t, 520.)
                .child(div().pt(px(22.)).child(body))
                .child(
                    div()
                        .px(px(16.))
                        .py(px(12.))
                        .flex()
                        .justify_end()
                        .child(text_button("details-close", "Fechar", hsla(t.accent), None, move |w, cx| close(w, cx))),
                ),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn info(json: serde_json::Value) -> PluginInfo {
        let manifest = mx_plugins::manifest::PluginManifest::parse(json.as_object().unwrap()).unwrap();
        PluginInfo {
            id: "maestria.pomodoro".into(),
            dir: "/home/u/.maestria-rs/plugins/maestria.pomodoro".into(),
            data_dir: "/tmp/d".into(),
            manifest: Some(Arc::new(manifest)),
            problem: None,
            linked: false,
            enabled: true,
            crash: None,
            state: mx_plugins::PluginState::Running,
            palettes: vec![],
        }
    }

    #[test]
    fn the_byline_drops_what_is_missing() {
        assert_eq!(byline("1.7.0", "Matheus Pano"), "Versão 1.7.0 · Matheus Pano");
        assert_eq!(byline("1.7.0", ""), "Versão 1.7.0");
        assert_eq!(byline("", "Ana"), "Ana");
        assert_eq!(byline("", ""), "");
    }

    #[test]
    fn details_read_the_manifest_with_short_titles_keys_and_labels() {
        let i = info(serde_json::json!({
            "id": "maestria.pomodoro",
            "name": "Pomodoro",
            "version": "1.7.0",
            "author": "Matheus Pano",
            "description": "Um pomodoro.",
            "maestria": 1,
            "main": ["node", "main.js"],
            "permissions": ["notifications"],
            "contributes": { "commands": [
                { "id": "alternar", "title": "pomodoro: iniciar/pausar" },
                { "id": "zerar", "title": "zerar o ciclo" }
            ] }
        }));
        let d = details_of(&i, &[("alternar".into(), "Super+Alt+O".into())]);
        assert_eq!(d.name, "Pomodoro");
        assert_eq!(d.byline, "Versão 1.7.0 · Matheus Pano");
        assert_eq!(d.description, "Um pomodoro.");
        assert_eq!(
            d.commands,
            vec![("Iniciar/pausar".to_owned(), Some("Super+Alt+O".to_owned())), ("Zerar o ciclo".to_owned(), None)]
        );
        assert_eq!(d.permissions.len(), 1);
        assert!(d.permissions[0].chars().next().unwrap().is_uppercase());
        assert_eq!(d.folder, "/home/u/.maestria-rs/plugins/maestria.pomodoro");
        assert!(!d.dev);
    }
}
