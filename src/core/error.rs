use thiserror::Error;

/// Erros do núcleo do MutPaint.
///
/// A borda (main/gtk_gui) converte estes erros para exibição ao usuário;
/// `anyhow` não entra aqui.
#[derive(Debug, Error)]
pub enum CoreError {
    /// Erro devolvido pelo Cairo ao criar superfícies ou contextos.
    #[error("erro do cairo: {0}")]
    Cairo(#[from] gtk::cairo::Error),
    /// Erro de E/S do sistema ao abrir/criar arquivos.
    #[error("erro de E/S: {0}")]
    Io(#[from] std::io::Error),
    /// Erro devolvido pelo Cairo ao escrever imagens (ex.: PNG).
    #[error("erro ao escrever imagem: {0}")]
    CairoIo(#[from] gtk::cairo::IoError),
    /// Operação tentada sem nenhum documento aberto.
    #[error("nenhum documento aberto")]
    NoDocument,
}
