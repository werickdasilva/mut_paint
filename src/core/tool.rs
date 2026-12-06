use crate::core::{
    command::Command,
    document::Document,
    input::{PointerEvent, ScrollEvent},
    view::ViewState,
};
use std::collections::HashMap;

/// Tipo de cursor exibido quando a ferramenta está ativa.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CursorKind {
    #[default]
    Default,
    Crosshair,
}

/// Ações de interface (botões, atalhos) que uma ferramenta pode tratar.
///
/// Não são gesto de ponteiro — vão por `Tool::on_app_action`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppAction {
    ZoomIn,
    ZoomOut,
    /// Zoom 100% (1:1), centralizado.
    ZoomActual,
    /// Ajusta o conteúdo inteiro à viewport.
    ZoomFit,
    RotateLeft,
    RotateRight,
    /// Volta a rotação para 0°.
    RotateReset,
}

/// Contexto entregue às ferramentas durante os eventos.
///
/// Reúne o que uma ferramenta pode tocar: o documento aberto (se houver),
/// a visão (zoom/pan/rotação) e, no futuro, as propriedades da ferramenta
/// (cor, tamanho — M2). É a mesma superfície que plugins vão usar no M11.
pub struct ToolContext<'a> {
    /// Documento aberto. Ferramentas que precisam dele devem tratar
    /// `None` (estado vazio: nem todo evento exige documento).
    pub document: &'a mut Option<Document>,
    pub view: &'a mut ViewState,
    /// A ferramenta marca `true` quando altera pixels ou a visão,
    /// pedindo à GUI que redesenhe.
    pub needs_paint: bool,
    /// A ferramenta marca `true` quando altera o conteúdo do documento
    /// (não a visão). Usado para o `*` de "não salvo" no título.
    pub document_dirty: bool,
}

/// Uma ferramenta interativa do editor.
///
/// As implementações ficam em `tools/`; o registry as indexa por `id`.
/// Quando o sistema de plugins existir, plugins registram `Tool`s pelo
/// mesmo caminho.
pub trait Tool {
    /// Id estável usado no registry e por plugins ("builtin.pan").
    fn id(&self) -> &'static str;
    fn on_press(&mut self, ctx: &mut ToolContext, ev: &PointerEvent);
    fn on_move(&mut self, ctx: &mut ToolContext, ev: &PointerEvent);
    /// Devolve o comando a executar no `History`, se o gesto produziu um.
    fn on_release(&mut self, ctx: &mut ToolContext, ev: &PointerEvent) -> Option<Box<dyn Command>>;
    /// Rolagem do mouse/touchpad. Default: ignora.
    fn on_scroll(&mut self, _ctx: &mut ToolContext, _ev: &ScrollEvent) {}
    /// Ação de interface (botão/atalho). Default: não tratada.
    fn on_app_action(&mut self, _ctx: &mut ToolContext, _action: AppAction) -> bool {
        false
    }
    /// Lê uma opção numérica da ferramenta (ex.: "size", "opacity").
    /// `None` = a ferramenta não tem essa opção. Default: nenhuma.
    fn get_option(&self, _key: &str) -> Option<f64> {
        None
    }
    /// Define uma opção numérica. Retorna `true` se a chave foi
    /// reconhecida e aplicada. Default: não tratada.
    fn set_option(&mut self, _key: &str, _value: f64) -> bool {
        false
    }
    fn cursor(&self) -> CursorKind {
        CursorKind::Crosshair
    }
}

/// Registro de ferramentas indexadas por id.
///
/// Mantém o estado de cada ferramenta entre eventos e sabe qual está ativa.
pub struct ToolRegistry {
    tools: HashMap<&'static str, Box<dyn Tool>>,
    active_id: Option<&'static str>,
}

impl ToolRegistry {
    pub fn new() -> Self {
        ToolRegistry {
            tools: HashMap::new(),
            active_id: None,
        }
    }

    /// Registra uma ferramenta. Se o id já existir, substitui.
    pub fn register(&mut self, tool: Box<dyn Tool>) {
        let id = tool.id();
        self.tools.insert(id, tool);
        if self.active_id.is_none() {
            self.active_id = Some(id);
        }
    }

    /// Ativa a ferramenta de id `id`. Retorna false se não existir.
    pub fn set_active(&mut self, id: &str) -> bool {
        match self.tools.get_key_value(id) {
            Some((key, _)) => {
                self.active_id = Some(key);
                true
            }
            None => false,
        }
    }

    pub fn active_id(&self) -> Option<&'static str> {
        self.active_id
    }

    pub fn get(&self, id: &str) -> Option<&dyn Tool> {
        self.tools.get(id).map(|t| t.as_ref())
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Box<dyn Tool>> {
        self.tools.get_mut(id)
    }

    pub fn active_mut(&mut self) -> Option<&mut Box<dyn Tool>> {
        let id = self.active_id?;
        self.tools.get_mut(id)
    }

    pub fn ids(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.tools.keys().copied()
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakeTool(&'static str);

    impl Tool for FakeTool {
        fn id(&self) -> &'static str {
            self.0
        }
        fn on_press(&mut self, _ctx: &mut ToolContext, _ev: &PointerEvent) {}
        fn on_move(&mut self, _ctx: &mut ToolContext, _ev: &PointerEvent) {}
        fn on_release(
            &mut self,
            _ctx: &mut ToolContext,
            _ev: &PointerEvent,
        ) -> Option<Box<dyn Command>> {
            None
        }
    }

    #[test]
    fn registra_e_ativa_ferramentas_por_id() {
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(FakeTool("builtin.pan")));
        registry.register(Box::new(FakeTool("builtin.brush")));

        assert_eq!(registry.active_id(), Some("builtin.pan"));
        assert!(registry.set_active("builtin.brush"));
        assert_eq!(registry.active_id(), Some("builtin.brush"));
        assert!(!registry.set_active("nao.existe"));
    }

    #[test]
    fn get_mut_devolve_a_ferramenta_certa() {
        let mut registry = ToolRegistry::new();
        registry.register(Box::new(FakeTool("builtin.pan")));
        registry.register(Box::new(FakeTool("builtin.brush")));

        assert_eq!(registry.get("builtin.pan").unwrap().id(), "builtin.pan");
        assert_eq!(registry.active_mut().unwrap().id(), "builtin.pan");
    }
}
