# Arquitetura do MutPaint

Documento de decisões. Cada item aqui foi escolhido pensando no custo de mudar
depois — corrigir agora é barato, corrigir com plugins e formato de arquivo
estáveis é caro.

## Princípios

1. **O núcleo não conhece GTK.** `core/` fala apenas `Document`, `Layer`,
   `Command`, `Tool` e eventos próprios. Cairo pode aparecer (é só 2D raster).
2. **Tudo que o usuário faz é reversível e nomeável.** Ações viram `Command`,
   o que serve para undo, atalhos configuráveis e plugins.
3. **Dados, não código, para conteúdo.** Pincéis e screentones futuros são
   `BrushDefinition` carregáveis de arquivo.

## Documento separado da visualização

- `Document { width, height, dpi, layers }` é o modelo de dados puro.
- O `Canvas` atual vira `ViewState`: zoom, pan, rotação e a matriz de
  transformação. Ele **desenha** o documento, não **é** o documento.
- Consequência: dá para ter multi-página, thumbnails e exportação sem depender
  do que está na tela.

## Camadas

- `Layer` = `cairo::ImageSurface` em **ARGB32** + metadados: nome,
  visibilidade, opacidade, bloqueio e modo de mesclagem.
- O modelo nasce com `Vec<Layer>` e `active_layer` desde o M1, mesmo com uma
  camada só — evita retrabalho no M5.
- Mesclagem via operadores do Cairo (`Multiply`, `Screen`, etc.).

## Entrada com pressão

- Todo evento de ponteiro carrega `{ x, y, pressure, tilt, timestamp }`
  (`PointerEvent` em `core/input.rs`).
- Mouse preenche pressão fixa em `1.0`; tablet preenche o real via
  `GestureStylus` (M3).
- O formato **não muda** quando a pressão começar a ser usada — por isso é
  decidido agora.

## Undo/redo por região modificada

- `History` guarda `Command`s; cada comando sabe aplicar e desfazer.
- `StrokeCommand` guarda o **recorte antes/depois** (dirty rect) só da área
  afetada, não a camada inteira — uma A4 a 300 dpi tem ~2480×3508 px
  (~35 MB por snapshot; inviável).
- O dirty rect é a união das caixas dos carimbos durante o traço.
- Limite de memória/profundidade com descarte dos mais antigos.

## Ferramentas atrás de trait

```rust
pub trait Tool {
    fn id(&self) -> &'static str;
    fn on_press(&mut self, ctx: &mut ToolContext, ev: &PointerEvent);
    fn on_move(&mut self, ctx: &mut ToolContext, ev: &PointerEvent);
    fn on_release(&mut self, ctx: &mut ToolContext, ev: &PointerEvent) -> Option<Box<dyn Command>>;
    fn on_scroll(&mut self, ctx: &mut ToolContext, ev: &ScrollEvent) {}      // default: ignora
    fn on_app_action(&mut self, ctx: &mut ToolContext, a: AppAction) -> bool { false }
    fn cursor(&self) -> CursorKind { CursorKind::Crosshair }
}
```

- `on_scroll` cobre roda do mouse/touchpad (zoom não é gesto de
  pressionamento); `on_app_action` cobre botões/atalhos de interface
  (`AppAction::ZoomIn`, `RotateLeft`...). Ambos têm default no-op.
- `ToolContext` carrega `document: &mut Option<Document>` (None = estado
  vazio), `view: &mut ViewState` e `needs_paint: bool` para pedir redraw.
- Registro por id (`"builtin.brush"`) em `ToolRegistry` — nada de `match`
  gigante sobre tipo de ferramenta.
- `ToolContext` expõe `&mut Document`, `&ViewState`, camada ativa e
  propriedades da ferramenta (cor, tamanho). É a mesma superfície que plugins
  vão usar no M11.

## Comandos

```rust
pub trait Command {
    fn name(&self) -> &str;
    fn apply(&mut self, doc: &mut Document);
    fn undo(&mut self, doc: &mut Document);
}
```

- Toda ação do usuário vira `Command` nomeado — inclusive ações de GUI
  (novo documento, exportar, trocar ferramenta).
- Comando novo limpa a pilha de refazer.

## Pincéis como dados

- `BrushDefinition` = textura + espaçamento + curva de pressão + parâmetros,
  carregável de arquivo (PNG, depois JSON/TOML).
- Importar pincel por arquivo e por plugin futuro usam o mesmo caminho.

## Erros

- `thiserror` para erros tipados no núcleo (`core/error.rs`).
- `anyhow` só na borda: `main` e `gtk_gui`.

## Idioma

- **pt-BR é a língua fonte do projeto**: documentação, comentários e
  strings de interface saem em português; identificadores do código ficam
  em inglês (padrão do ecossistema Rust).
- Toda string visível ao usuário passa por `gtk_gui::i18n::tr()`, que hoje
  devolve o texto original.
- O app fica **preparado para outros idiomas**: no M10 o corpo de `tr()` é
  trocado por uma consulta ao gettext (ou similar) e os pontos de chamada
  não mudam — só entram os arquivos de tradução.

## Estrutura de módulos alvo

```
src/
├── main.rs
├── lib.rs
├── core/                     # sem dependência de GTK
│   ├── document.rs           # Document, Layer, BlendMode
│   ├── view.rs               # ViewState: zoom, pan, rotação, matriz
│   ├── input.rs              # PointerEvent { x, y, pressure, tilt, t }
│   ├── command.rs            # trait Command + History (undo/redo)
│   ├── tool.rs               # trait Tool + ToolRegistry + ToolContext
│   ├── brush/                # BrushDefinition, BrushEngine, BrushManager
│   ├── render.rs             # compor camadas em uma surface
│   ├── io/                   # png.rs, project.rs (.mutp)
│   └── error.rs
├── tools/                    # implementações: pan, zoom, rotate, brush, eraser...
└── gtk_gui/                  # janela, menus, painéis, diálogos, atalhos
```

## O que isso habilita depois

- **Plugins (M11):** um plugin registra `Tool`/`BrushDefinition`/`Command` pelo
  mesmo `ToolContext` — sem API paralela.
- **Formato `.mutp` (M6):** `Document` serializável porque não depende de GUI.
- **Undo confiável (M4):** dirty rect + `Command` desde o primeiro traço.
