use crate::estado::{a_escrever, AccessApp, ObjKind};
use eframe::egui;

impl eframe::App for AccessApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        ctx.options_mut(|o| o.zoom_with_keyboard = false);
        let passos_zoom: f32 = ctx.input(|i| {
            i.events
                .iter()
                .filter_map(|e| match e {
                    egui::Event::MouseWheel {
                        unit,
                        delta,
                        modifiers,
                    } if modifiers.ctrl => {
                        let y = match unit {
                            egui::MouseWheelUnit::Point => delta.y / 50.0,
                            _ => delta.y,
                        };
                        Some(y)
                    }
                    _ => None,
                })
                .sum()
        });
        if passos_zoom != 0.0 {
            let z = ctx.zoom_factor() * 1.1_f32.powf(passos_zoom);
            let z = z.clamp(0.5, 2.5);
            ctx.set_zoom_factor((z * 20.0).round() / 20.0);
        }
        if std::env::var_os("ACCESSQL_DEBUG").is_some() {
            let t: Vec<String> = ctx.input(|i| {
                i.events
                    .iter()
                    .filter_map(|e| match e {
                        egui::Event::Key {
                            key,
                            pressed: true,
                            modifiers,
                            ..
                        } => Some(format!(
                            "{:?}{}",
                            key,
                            if modifiers.ctrl { "+Ctrl" } else { "" }
                        )),
                        egui::Event::Text(s) => Some(format!("texto«{}»", s.escape_debug())),
                        _ => None,
                    })
                    .collect()
            });
            if !t.is_empty() {
                self.msg = format!("[depuração] {}", t.join(" "));
            }
        }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            self.backstage = false;
            self.confirm_del = None;
            self.pedir_nome = None;
            self.renomear_obj = None;
            self.duplicar_obj = None;
            self.menu_col = None;
            self.importar = None;
            self.exportar_csv = None;
            self.totais_aberto = false;
            self.indices = None;
            self.relacoes = None;
            self.eliminar_obj = None;
            self.eliminar_varios = None;
            self.substituir = None;
        }
        if ctx.input(|i| i.pointer.primary_pressed()) {
            if let Some(pos) = ctx.input(|i| i.pointer.interact_pos()) {
                self.foco_nav = !self.backstage && self.nav_rect.map_or(false, |r| r.contains(pos));
            }
        }
        if self.foco_nav
            && self.renomear_obj.is_none()
            && !a_escrever(ctx)
            && ctx.input(|i| i.key_pressed(egui::Key::F2))
        {
            if self.nav_num_selecionados() > 1 {
                self.msg = "Selecione um só objeto para mudar o nome".into();
            } else {
                self.pedir_renomear_nav();
            }
        }
        if self.foco_nav
            && self.renomear_obj.is_none()
            && self.duplicar_obj.is_none()
            && self.eliminar_obj.is_none()
            && !a_escrever(ctx)
            && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::D))
        {
            if self.nav_num_selecionados() > 1 {
                self.msg = "Selecione um só objeto para duplicar".into();
            } else {
                self.pedir_duplicar_nav();
            }
        }
        if self.foco_nav
            && !self.backstage
            && !a_escrever(ctx)
            && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::A))
        {
            self.nav_selecionar_tudo();
        }
        if !self.backstage && ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::H)) {
            self.abrir_substituir();
        }
        if self.foco_nav
            && self.eliminar_obj.is_none()
            && self.eliminar_varios.is_none()
            && self.renomear_obj.is_none()
            && !a_escrever(ctx)
            && ctx.input(|i| i.key_pressed(egui::Key::Delete))
        {
            self.pedir_eliminar_nav();
        }

        if self.maximizado_inicial { ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true)); self.maximizado_inicial = false; }
        if self.qbe_add_table_aberto {
            self.qbe_dialogo_adicionar_tabela_inline(ctx);
        }
        let join_props_aberto = self.docs.get(self.active).and_then(|d| d.qbe.as_ref()).map_or(false, |q| q.join_props.is_some());
        if join_props_aberto {
            self.qbe_dialogo_join_props(ctx);
        }
        // Popup de erro do QBE
        let erro_popup = self.docs.get(self.active).and_then(|d| d.qbe.as_ref()).and_then(|q| q.erro_popup.clone());
        if let Some(err) = erro_popup {
            let mut fechar = false;
            egui::Window::new("Erro na consulta")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
                .show(ctx, |ui| {
                    ui.label(egui::RichText::new(err).color(egui::Color32::from_rgb(0xB0,0,0x20)));
                    ui.add_space(8.0);
                    if ui.button("OK").clicked() { fechar = true; }
                });
            if fechar {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    if let Some(q) = doc.qbe.as_mut() { q.erro_popup = None; }
                }
            }
        }

        self.qat(ctx);
        self.tab_strip(ctx);
        self.status_bar(ctx);
        if self.backstage {
            self.backstage_ui(ctx);
        } else {
            self.ribbon(ctx);
            self.nav_pane(ctx);
            self.workspace(ctx);
            self.dialogo_eliminar(ctx);
            self.dialogo_guardar_consulta(ctx);
            self.dialogo_renomear(ctx);
            self.dialogo_duplicar(ctx);
            self.desenhar_menu_col(ctx);
            self.dialogo_importar_csv(ctx);
            self.dialogo_exportar_csv(ctx);
            self.desenhar_totais(ctx);
            self.dialogo_indices(ctx);
            self.dialogo_relacoes(ctx);
            self.dialogo_eliminar_obj(ctx);
            self.dialogo_eliminar_varios(ctx);
            self.dialogo_substituir(ctx);
        }
        // Processar acções pendentes do QBE
        if self.qbe_executar_pendente {
            self.qbe_executar_pendente = false;
            if self.docs.get(self.active).map_or(false, |d| d.kind == ObjKind::QueryDesign) { self.qbe_gerar_sql(false); }
        }
        if self.qbe_guardar_pendente {
            self.qbe_guardar_pendente = false;
            if self.docs.get(self.active).map_or(false, |d| d.kind == ObjKind::QueryDesign) { self.qbe_guardar_como_view(); }
        }
        ctx.output_mut(|o| o.ime = None);
    }
}
