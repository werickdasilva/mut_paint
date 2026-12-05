use crate::core::document::Document;

/// Uma ação reversível sobre o documento.
///
/// Toda ação do usuário vira um `Command` nomeado — inclusive ações de GUI
/// (novo documento, exportar, trocar ferramenta). Isso serve para undo,
/// atalhos configuráveis e, no futuro, para plugins.
pub trait Command {
    /// Nome exibido na UI, ex.: "Traço", "Nova camada".
    fn name(&self) -> &str;
    /// Aplica (ou reaplica) a ação sobre o documento.
    fn apply(&mut self, doc: &mut Document);
    /// Desfaz a ação sobre o documento.
    fn undo(&mut self, doc: &mut Document);
}

/// Pilhas de undo/redo.
///
/// O dono (App ou Document) decide onde a `History` vive; aqui fica só a
/// mecânica. Limite de memória/profundidade entra no M4.
pub struct History {
    undo_stack: Vec<Box<dyn Command>>,
    redo_stack: Vec<Box<dyn Command>>,
}

impl History {
    pub fn new() -> Self {
        History {
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    /// Executa um comando novo: aplica sobre o documento, coloca no topo
    /// do desfazer e limpa o refazer.
    pub fn execute(&mut self, mut cmd: Box<dyn Command>, doc: &mut Document) {
        cmd.apply(doc);
        self.undo_stack.push(cmd);
        self.redo_stack.clear();
    }

    /// Desfaz o comando mais recente. Retorna o nome dele para a UI.
    pub fn undo(&mut self, doc: &mut Document) -> Option<String> {
        let mut cmd = self.undo_stack.pop()?;
        cmd.undo(doc);
        let name = cmd.name().to_string();
        self.redo_stack.push(cmd);
        Some(name)
    }

    /// Refaz o comando desfeito mais recentemente.
    pub fn redo(&mut self, doc: &mut Document) -> Option<String> {
        let mut cmd = self.redo_stack.pop()?;
        cmd.apply(doc);
        let name = cmd.name().to_string();
        self.undo_stack.push(cmd);
        Some(name)
    }

    /// Nome do comando que será desfeito (topo da pilha), para menus
    /// do tipo "Desfazer: Traço".
    pub fn undo_name(&self) -> Option<&str> {
        self.undo_stack.last().map(|c| c.name())
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Comando de teste: troca o dpi do documento e guarda o anterior.
    struct SetDpi {
        name: &'static str,
        dpi: u32,
        previous: Option<u32>,
    }

    impl SetDpi {
        fn new(dpi: u32) -> Self {
            SetDpi {
                name: "Mudar dpi",
                dpi,
                previous: None,
            }
        }
    }

    impl Command for SetDpi {
        fn name(&self) -> &str {
            self.name
        }
        fn apply(&mut self, doc: &mut Document) {
            if self.previous.is_none() {
                self.previous = Some(doc.dpi);
            }
            doc.dpi = self.dpi;
        }
        fn undo(&mut self, doc: &mut Document) {
            if let Some(prev) = self.previous.take() {
                doc.dpi = prev;
            }
        }
    }

    #[test]
    fn execute_apply_e_depois_undo_restaura() {
        let mut doc = Document::new_blank(10, 10, 72).unwrap();
        let mut history = History::new();

        history.execute(Box::new(SetDpi::new(300)), &mut doc);
        assert_eq!(doc.dpi, 300);

        assert_eq!(history.undo(&mut doc).as_deref(), Some("Mudar dpi"));
        assert_eq!(doc.dpi, 72);
    }

    #[test]
    fn redo_reaplica_e_execute_limpa_a_pilha_de_redo() {
        let mut doc = Document::new_blank(10, 10, 72).unwrap();
        let mut history = History::new();

        history.execute(Box::new(SetDpi::new(300)), &mut doc);
        history.undo(&mut doc);
        assert!(history.can_redo());

        history.redo(&mut doc);
        assert_eq!(doc.dpi, 300);
        assert!(!history.can_redo());

        history.undo(&mut doc);
        history.execute(Box::new(SetDpi::new(150)), &mut doc);
        assert!(!history.can_redo());
    }

    #[test]
    fn pilhas_vazias_nao_fazem_nada() {
        let mut doc = Document::new_blank(10, 10, 72).unwrap();
        let mut history = History::new();
        assert!(!history.can_undo());
        assert!(!history.can_redo());
        assert_eq!(history.undo(&mut doc), None);
        assert_eq!(history.redo(&mut doc), None);
    }
}
