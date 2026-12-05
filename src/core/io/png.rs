use std::{fs::File, path::Path};

use crate::core::{document::Document, error::CoreError, render};
use gtk::cairo::{Context, Format, ImageSurface};

/// Exporta o documento achatado (camadas visíveis) como PNG.
///
/// A imagem resultante tem o tamanho em pixels do documento — o dpi
/// não é gravado no PNG (metadado pHYs fica para depois, se precisar).
pub fn export_png(doc: &Document, path: &Path) -> Result<(), CoreError> {
    let surface = ImageSurface::create(Format::ARgb32, doc.width as i32, doc.height as i32)?;
    let ctx = Context::new(&surface)?;
    render::paint_layers(&ctx, doc);

    let mut file = File::create(path)?;
    ctx.target().write_to_png(&mut file)?;
    Ok(())
}
