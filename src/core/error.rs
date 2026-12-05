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
}
