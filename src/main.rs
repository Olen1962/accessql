mod app;
mod area_trabalho;
mod backstage;
mod calendario;
mod consulta;
mod csvio;
mod db;
mod desfazer;
mod destak;
mod duplicar_obj;
mod eliminar_obj;
mod estado;
mod estrutura;
mod ficheiro;
mod filtros;
mod formulario;
mod icones;
mod indices;
mod meta;
mod navegacao;
mod qbe;
mod recentes;
mod relacoes;
mod renomear;
mod ribbon;
mod sql_parser;
mod status;
mod substituir;
mod tema;
#[cfg(test)]
mod testes_comuns;
mod totais;
mod totais_linha;
mod validacao;
mod widgets;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1366.0, 820.0])
            .with_min_inner_size([1150.0, 600.0])
            .with_title("AccesSQL")
            .with_app_id("accessql")
            .with_maximized(true),
        ..Default::default()
    };
    eframe::run_native(
        "AccesSQL",
        options,
        Box::new(|cc| Ok(Box::new(estado::AccessApp::new(cc)))),
    )
}
