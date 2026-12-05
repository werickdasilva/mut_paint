use crate::core::error::CoreError;
use gtk::cairo::{Format, ImageSurface};

/// Dpi padrão para documentos novos e imagens abertas.
pub const DEFAULT_DPI: u32 = 300;

/// Modo de mesclagem de uma camada sobre as camadas abaixo dela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BlendMode {
    /// Mesclagem normal (source-over).
    #[default]
    Normal,
    /// Multiplica as cores — escurece a imagem.
    Multiply,
    /// Tela — clareia a imagem.
    Screen,
}

/// Uma camada do documento: superfície ARGB32 mais metadados de exibição.
pub struct Layer {
    /// Identificador estável dentro do documento.
    pub id: u64,
    /// Nome exibido no painel de camadas.
    pub name: String,
    /// Conteúdo raster, sempre no tamanho do documento.
    pub surface: ImageSurface,
    pub visible: bool,
    /// Opacidade de 0.0 (invisível) a 1.0 (opaca).
    pub opacity: f64,
    /// Camada bloqueada não aceita traços.
    pub locked: bool,
    pub blend: BlendMode,
}

impl Layer {
    fn new(id: u64, name: String, surface: ImageSurface) -> Self {
        Layer {
            id,
            name,
            surface,
            visible: true,
            opacity: 1.0,
            locked: false,
            blend: BlendMode::Normal,
        }
    }
}

/// Documento: páginas de pixels organizadas em camadas.
///
/// Não sabe nada sobre janela, zoom ou GTK — a parte visual fica em
/// `core::view` e na `gtk_gui`.
pub struct Document {
    /// Largura em pixels.
    pub width: u32,
    /// Altura em pixels.
    pub height: u32,
    /// Resolução em dpi.
    pub dpi: u32,
    pub layers: Vec<Layer>,
    /// Índice em `layers` da camada que recebe os traços.
    pub active_layer: usize,
    next_layer_id: u64,
}

impl Document {
    /// Cria um documento em branco com uma única camada transparente.
    pub fn new_blank(width: u32, height: u32, dpi: u32) -> Result<Self, CoreError> {
        let surface = ImageSurface::create(Format::ARgb32, width as i32, height as i32)?;
        let mut doc = Self::empty(width, height, dpi);
        doc.push_layer("Camada 1".to_string(), surface);
        Ok(doc)
    }

    /// Cria um documento a partir de uma superfície existente
    /// (ex.: imagem aberta do disco).
    pub fn from_surface(surface: ImageSurface, dpi: u32) -> Result<Self, CoreError> {
        let mut doc = Self::empty(surface.width() as u32, surface.height() as u32, dpi);
        doc.push_layer("Camada 1".to_string(), surface);
        Ok(doc)
    }

    fn empty(width: u32, height: u32, dpi: u32) -> Self {
        Document {
            width,
            height,
            dpi,
            layers: Vec::new(),
            active_layer: 0,
            next_layer_id: 1,
        }
    }

    fn push_layer(&mut self, name: String, surface: ImageSurface) {
        self.layers
            .push(Layer::new(self.next_layer_id, name, surface));
        self.next_layer_id += 1;
    }

    /// Adiciona uma camada vazia acima da camada ativa e a torna ativa.
    /// Retorna o id da camada criada.
    pub fn add_layer(&mut self, name: String) -> Result<u64, CoreError> {
        let surface = ImageSurface::create(Format::ARgb32, self.width as i32, self.height as i32)?;
        let id = self.next_layer_id;
        let layer = Layer::new(id, name, surface);
        self.next_layer_id += 1;
        self.layers.insert(self.active_layer + 1, layer);
        self.active_layer += 1;
        Ok(id)
    }

    /// Camada que recebe os traços. O invariante "pelo menos uma camada"
    /// é mantido pelos construtores.
    pub fn active_layer(&self) -> &Layer {
        &self.layers[self.active_layer]
    }

    pub fn active_layer_mut(&mut self) -> &mut Layer {
        &mut self.layers[self.active_layer]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_blank_cria_uma_camada_do_tamanho_do_documento() {
        let doc = Document::new_blank(100, 50, 300).unwrap();
        assert_eq!(doc.width, 100);
        assert_eq!(doc.height, 50);
        assert_eq!(doc.dpi, 300);
        assert_eq!(doc.layers.len(), 1);
        assert_eq!(doc.active_layer().surface.width(), 100);
        assert_eq!(doc.active_layer().surface.height(), 50);
    }

    #[test]
    fn from_surface_usa_dimensoes_da_superficie() {
        let surface = ImageSurface::create(Format::ARgb32, 640, 480).unwrap();
        let doc = Document::from_surface(surface, 72).unwrap();
        assert_eq!(doc.width, 640);
        assert_eq!(doc.height, 480);
        assert_eq!(doc.layers.len(), 1);
    }

    #[test]
    fn add_layer_insere_acima_e_torna_ativa() {
        let mut doc = Document::new_blank(10, 10, 72).unwrap();
        let id = doc.add_layer("Camada 2".to_string()).unwrap();
        assert_eq!(doc.layers.len(), 2);
        assert_eq!(doc.active_layer().id, id);
        assert_eq!(doc.active_layer().name, "Camada 2");
    }
}
