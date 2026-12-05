# MutPaint — TODO

> Guia de evolução do projeto. Foco atual: **a base** (M0 a M6).
> Sistema de plugins fica para depois (ver seção "Plugins"), mas a base já nasce preparada para ele.

## Como usar este arquivo

- Cada marco (`M0`, `M1`...) termina com algo **usável** e uma tag no Git (`v0.1`, `v0.2`...).
- Tarefas pequenas: no máximo uma noite ou um fim de semana cada.
- Ao concluir uma tarefa, marque `[x]` e faça o commit no formato `feat:`, `fix:`, `refactor:`, `chore:`.
- Quando travar, escolha **uma** tarefa de 1 hora e termine. Não tente fechar o marco inteiro.
- A cada marco, desenhe algo no próprio editor. O que incomodar vira tarefa nova.

**Legenda:** `[ ]` pendente · `[x]` feito · `(!)` bloqueia outras tarefas · `(plugin)` decisão que prepara o terreno para plugins

---

## Decisões de arquitetura (tomar antes do M1)

Custam pouco agora e muito depois. Escreva a decisão final em `docs/ARCHITECTURE.md`.

- [ ] (!) **Documento separado da GUI.** `Document { width, height, dpi, layers }`. O `Canvas` atual vira só a *visão* (zoom, pan, rotação).
- [ ] (!) **Camada = `cairo::ImageSurface` ARGB32** com nome, visibilidade, opacidade, bloqueio e modo de mesclagem. O modelo já nasce com `Vec<Layer>`, mesmo com uma camada só.
- [ ] (!) **Entrada com pressão desde o início.** O evento carrega `{ x, y, pressure, tilt, timestamp }`. Mesmo sem usar a pressão agora, o formato não muda depois.
- [ ] (!) **Undo por região modificada (dirty rect)**, não por snapshot da camada inteira. Uma A4 a 300 dpi tem ~2480×3508 px (~35 MB por snapshot).
- [ ] (plugin) **Toda ação do usuário vira um `Command` nomeado**, incluindo as da GUI (novo documento, exportar, trocar ferramenta). Isso serve para undo, atalhos configuráveis e, no futuro, para plugins chamarem as mesmas ações.
- [ ] (plugin) **Ferramentas atrás de um `trait Tool`** e registradas em um `ToolRegistry` por id (`"builtin.brush"`). Nada de `match` gigante sobre o tipo de ferramenta.
- [ ] (plugin) **Pincéis como dados, não código.** Um pincel é uma `BrushDefinition` (textura, espaçamento, curva de pressão...) que pode ser carregada de arquivo. Importar pincel por PNG e, depois, por plugin vira o mesmo caminho.
- [ ] (plugin) **Nenhum tipo `gtk` novo em `core/`.** O núcleo fala só em `Document`, `Layer`, `Command`, `Tool` e eventos próprios. Cairo pode ficar.
- [ ] **Erros tipados no núcleo** (`thiserror`), `anyhow` só na borda (main e GUI).
- [x] **Idioma: pt-BR como língua fonte.** Strings de UI passam por `gtk_gui::i18n::tr()`; gettext/outros idiomas entram no M10 sem mudar call sites.

### Estrutura de módulos alvo

```
src/
├── main.rs
├── lib.rs
├── core/                     # sem dependência de GTK
│   ├── document.rs           # Document, Layer, BlendMode
│   ├── view.rs               # ViewState: zoom, pan, rotação, matriz (antigo Canvas)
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

### Contratos que valem fixar cedo

```rust
// core/tool.rs
pub trait Tool {
    fn id(&self) -> &'static str;
    fn on_press(&mut self, ctx: &mut ToolContext, ev: &PointerEvent);
    fn on_move(&mut self, ctx: &mut ToolContext, ev: &PointerEvent);
    fn on_release(&mut self, ctx: &mut ToolContext, ev: &PointerEvent) -> Option<Box<dyn Command>>;
    fn cursor(&self) -> CursorKind { CursorKind::Crosshair }
}

// core/command.rs
pub trait Command {
    fn name(&self) -> &str;                  // "Brush stroke", "New layer"...
    fn apply(&mut self, doc: &mut Document);
    fn undo(&mut self, doc: &mut Document);
}
```

`ToolContext` dá acesso a `&mut Document`, `&ViewState`, camada ativa e propriedades da ferramenta (cor, tamanho). Quando o sistema de plugins existir, ele só precisa expor esse mesmo contexto.

---

## M0 — Limpeza e base de qualidade (1 fim de semana)

Objetivo: compilar limpo e ter rede de segurança.

### Código
- [x] `cargo fmt` em tudo
- [x] `cargo clippy --all-targets -- -D warnings` sem erros
- [x] Remover imports não usados
- [x] Trocar `StyleContext` (depreciado) pela API atual do GTK 4.10+
- [x] Renomear `ScroolEvent` → `ScrollEvent` (`core/event.rs`)
- [x] Corrigir rótulo de rotação: mostrar `°` em vez de `%` (`program.rs`, `rotate_view`)
- [x] `MenuBar::new` chamada duas vezes (`gtk_gui/mod.rs`): manter só uma
- [x] Trocar `path.to_str().unwrap()` por uso direto de `Path` (`main_window.rs`)
- [x] Mostrar diálogo de erro quando abrir imagem falhar (hoje falha em silêncio)

### Recursos
- [x] Adicionar `style.css` ao `resources.gresource.xml` e usar `CssProvider::load_from_resource`
- [x] Registrar o caminho dos ícones no `IconTheme` para `tool-pan` e `tool-brush` aparecerem
- [x] Botões de ferramenta mutuamente exclusivos (`ToggleButton::set_group`), com Pan marcado no início
- [x] Tooltips em todos os botões (zoom in/out, ferramentas)

### Projeto
- [x] Renomear `readme.md` → `README.md` com: descrição, screenshot, dependências por distro, build, atalhos
- [x] Preencher `Cargo.toml`: `description`, `license = "GPL-3.0-or-later"`, `repository`, `authors`
- [x] `.gitignore` revisado
- [x] GitHub Actions (`.github/workflows/ci.yml`): `fmt --check`, `clippy`, `build`, `test`
  - [x] Instalar `libgtk-4-dev` no runner (Ubuntu recente, que tenha GTK ≥ 4.14)
- [x] Criar `docs/ARCHITECTURE.md` com as decisões acima
- [x] Criar `CHANGELOG.md` (formato Keep a Changelog)

**Pronto quando:** CI verde e `cargo run` funciona de qualquer diretório, com estilo e ícones corretos.

---

## M1 — Documento, novo arquivo e exportar PNG → v0.1 (1–2 semanas)

Objetivo: criar página, desenhar e salvar. Primeiro marco útil.

### Refatoração (!)
- [x] Criar `core/document.rs` com `Document` e `Layer` (uma camada no início)
- [x] Criar `core/view.rs` movendo zoom/pan/rotação/matriz do `Canvas`
- [x] `App` passa a guardar `Option<Document>` + `ViewState`
- [x] Criar `core/input.rs` com `PointerEvent` e converter os eventos GTK nele
- [x] Criar `trait Tool` e `ToolRegistry`; migrar Pan, Zoom, Rotate e Brush para o trait
- [x] Criar `core/render.rs`: compõe as camadas visíveis em uma surface e a GUI só a desenha na tela

### Novo documento
- [x] Struct `PagePreset` (A4, B5, Tabloide, Personalizado) com mm → px via dpi
- [x] Diálogo "Novo documento": preset, largura/altura, dpi (300/600), cor de fundo
- [x] Ctrl+N
- [x] Abrir imagem passa a criar `Document` com a imagem na camada

### Exportar
- [x] `core/io/png.rs`: `export_png(&Document, &Path) -> Result<()>`
- [x] "Salvar como..." / "Exportar PNG" (Ctrl+Shift+S) com `FileDialog`
- [x] Diálogo de erro em falha de escrita
- [x] Título da janela mostra nome do arquivo e `*` se houver alterações não salvas
- [x] Confirmar antes de fechar com alterações não salvas

### Navegação
- [x] Zoom com âncora correta com rotação (usar matriz inversa)
- [x] Atualizar a matriz fora do `draw` (para `screen_to_canvas` funcionar antes do 1º frame)
- [x] Botões/atalhos: zoom 100% (Ctrl+0), ajustar à janela (Ctrl+9), rotação 0° (Ctrl+R)
- [x] Estado vazio: "Crie um documento (Ctrl+N) ou abra uma imagem (Ctrl+O)"

### Testes
- [x] `ViewState`: conversão tela ↔ canvas (com zoom, pan e rotação, ida e volta)
- [x] `PagePreset`: mm → px (A4 a 300 dpi = 2480×3508)
- [x] `export_png`: exporta e relê com `image`, comparando dimensões

**Pronto quando:** você cria uma página B5, rabisca e exporta um PNG que abre em outro programa.

---

## M2 — Pincel de verdade → v0.2 (1–2 semanas)

Objetivo: o pincel vira ferramenta, não demonstração.

### Correções do motor
- [ ] Espaçamento proporcional ao tamanho (`spacing * size`, mínimo 1 px). Hoje fica sempre em 1.0
- [ ] Sortear o ângulo **uma vez por traço**, não por carimbo
- [ ] Limitar o cache de variantes (arredondar tamanhos em degraus e/ou LRU de ~32 entradas)
- [ ] Interpolar entre pontos do mouse (evita pontilhado em movimento rápido)
- [ ] Reaproveitar o contexto Cairo durante o traço

### Propriedades e interface
- [ ] `ToolSettings { size, color, opacity, hardness }` em um único lugar
- [ ] Painel lateral com: tamanho (slider), opacidade (slider), cor (`ColorDialogButton`)
- [ ] Cor de frente/fundo e troca (`X`)
- [ ] Atalhos: `[` e `]` mudam o tamanho, `B` pincel, `E` borracha
- [ ] Cursor: círculo com o tamanho real do pincel (considerando zoom)

### Borracha
- [ ] `Tool` de borracha usando o operador `CLEAR` (ou `DEST_OUT`) com a mesma geometria do pincel
- [ ] Tamanho próprio, independente do pincel

### Testes
- [ ] Espaçamento: distância entre carimbos para vários tamanhos
- [ ] Cache: nunca passa do limite

**Pronto quando:** você faz um rascunho com cores e tamanhos variados e apaga partes com a borracha.

---

## M3 — Mesa digitalizadora e traço de arte-final → v0.3 (1–2 semanas)

Objetivo: dar ao pincel o comportamento que um mangaká espera. É o diferencial do projeto.

- [ ] Ler pressão e inclinação com `GestureStylus` e preencher `PointerEvent`
- [ ] Mouse continua funcionando (pressão fixa em 1.0)
- [ ] Pressão controla tamanho e/ou opacidade (configurável por pincel)
- [ ] `PressureCurve` (linear, suave, firme, personalizada) com editor simples
- [ ] Detectar a borracha física da caneta (`DeviceTool`) e trocar de ferramenta
- [ ] **Estabilizador de traço** (suavização por atraso / média móvel), com slider de força
- [ ] Pincel **G-pen**: linha vetorial-like com espessura variável e pontas afiladas (entrada/saída)
- [ ] Verificar HiDPI (escala 2x): coordenadas do traço alinhadas com o cursor
- [ ] Testar com tablet real (Wacom/Huion/XP-Pen) e anotar problemas em `docs/TABLETS.md`

### Testes
- [ ] Curva de pressão: valores nos extremos e monotonicidade
- [ ] Estabilizador: com força 0 devolve os mesmos pontos

**Pronto quando:** você desenha uma linha limpa, com entrada e saída afiladas, usando a caneta.

---

## M4 — Desfazer/refazer → v0.4 (1 semana)

Objetivo: perder o medo de errar.

- [ ] `core/command.rs`: `trait Command` e `History { undo_stack, redo_stack }`
- [ ] `StrokeCommand`: guarda o **recorte antes/depois** só da área afetada (dirty rect)
- [ ] Calcular o dirty rect durante o traço (união das caixas dos carimbos)
- [ ] Limite de memória e profundidade (ex.: 100 passos ou 500 MB; descartar os mais antigos)
- [ ] Novo comando limpa a pilha de refazer
- [ ] Atalhos: Ctrl+Z, Ctrl+Shift+Z, Ctrl+Y
- [ ] Menu Edit com "Desfazer: <nome do comando>" (desabilitado quando vazio)
- [ ] Marcar o documento como modificado ao executar comandos

### Testes
- [ ] Desenhar N traços, desfazer todos e comparar com o estado inicial (pixel a pixel)
- [ ] Refazer todos e comparar com o estado final
- [ ] Limite de memória descarta os mais antigos sem corromper a pilha

**Pronto quando:** 20 traços, desfazer tudo, refazer tudo, e o resultado é idêntico.

---

## M5 — Camadas → v0.5 (2–3 semanas)

Objetivo: separar rascunho, arte-final e tons.

- [ ] `Document.active_layer` e `Document.layers: Vec<Layer>`
- [ ] `Layer { id, name, surface, visible, opacity, locked, blend }`
- [ ] Renderização compõe da base ao topo, respeitando opacidade e modo (`Normal`, `Multiply`, `Screen`, via operadores do Cairo)
- [ ] Painel de camadas (`ListView`): miniatura, nome, olho, cadeado
- [ ] Ações: adicionar, duplicar, remover, renomear, reordenar (arrastar ou botões)
- [ ] Ferramentas desenham apenas na camada ativa; camada bloqueada ou oculta não aceita traço (avisar o usuário)
- [ ] Comandos com undo: `AddLayer`, `RemoveLayer`, `MoveLayer`, `RenameLayer`, `SetOpacity`, `SetBlend`
- [ ] Mesclar para baixo
- [ ] Camada de **referência** (scan/rascunho): baixa opacidade e excluída da exportação
- [ ] Exportar PNG achata somente as camadas visíveis e que não são de referência
- [ ] Cache de composição (só recompor a região suja)

### Testes
- [ ] Composição com 2–3 camadas e modos de mesclagem (comparar pixels esperados)
- [ ] Undo/redo de operações de camada

**Pronto quando:** rascunho em uma camada, arte-final em outra, esconde o rascunho e exporta limpo.

---

## M6 — Formato de projeto `.mutp` → v0.6 (1–2 semanas)

Objetivo: salvar e reabrir sem perder camadas.

- [ ] Definir formato: ZIP com `document.json` + `layers/<id>.png` + `thumbnail.png`
- [ ] `document.json` com **`format_version`**, tamanho, dpi, camadas (nome, opacidade, blend, visível, bloqueada, referência)
- [ ] `core/io/project.rs`: `save_project` e `load_project`
- [ ] Ctrl+S salva o `.mutp`; "Exportar PNG" fica separado
- [ ] Salvar escrevendo em arquivo temporário e renomeando (evita corromper em caso de falha)
- [ ] Abrir `.mutp` pelo Ctrl+O e pelo gerenciador de arquivos
- [ ] Lista de arquivos recentes
- [ ] Autosave periódico + recuperação após crash (opcional)
- [ ] Documentar o formato em `docs/FORMAT.md` (outras ferramentas e plugins vão ler isso)

### Testes
- [ ] Roundtrip: salvar, abrir e comparar camadas e metadados
- [ ] Abrir arquivo com `format_version` desconhecida mostra erro claro, sem pânico

**Pronto quando:** você fecha o programa, abre o `.mutp` e tudo está igual.

---

## Depois da base (resumo)

Detalhar cada item só quando o marco anterior estiver fechado.

| Marco | Tema | Itens principais |
|---|---|---|
| M7 | Edição | seleção (retângulo, laço), balde, formas, conta-gotas, transformar |
| M8 | Mangá | painéis (molduras), screentones, texto e balões, speed/focus lines, réguas e guias |
| M9 | Páginas | multi-páginas, miniaturas, PDF, CBZ, sangria e marcas de corte |
| M10 | Linux | `.desktop`, ícone, AppStream, MIME, Flatpak, About, gettext, v1.0 |
| M11 | Plugins | ver abaixo |

---

## Plugins (M11 — não implementar ainda)

Objetivo futuro: adicionar ferramentas, pincéis, filtros e telas sem mexer no código-fonte do app.

### O que o plugin poderá fazer
- Registrar **ferramentas** (`Tool`) novas
- Registrar **pincéis** e **screentones** (dados + parâmetros)
- Aplicar **filtros** em camada ou seleção (ex.: binarizar, desfocar, limiar)
- Adicionar **ações** de menu e atalhos
- Ler e modificar o `Document` **sempre por meio de `Command`** (para ter undo)

### Opções de tecnologia (decidir em M11)

| Opção | Prós | Contras |
|---|---|---|
| **Pincéis/tons como arquivos de dados** (JSON/TOML + PNG) | Simples, seguro, sem código | Só customiza, não cria comportamento novo |
| **Script embutido (Rhai ou Lua via `mlua`)** | Fácil de escrever, rápido de integrar | API precisa ser desenhada com cuidado; desempenho limitado em pixels |
| **WASM (`wasmtime` ou `extism`)** | Isolado (sandbox), várias linguagens | Mais trabalho; interface de memória para imagens |
| **Processo externo (stdin/JSON ou socket)** | Qualquer linguagem, isolamento total | Latência, protocolo próprio |

**Caminho sugerido:** (1) pincéis e tons como dados → (2) filtros por script → (3) ferramentas completas por WASM, se houver demanda.

### Preparação que já entra na base (não adia nada)
- [ ] `Tool`, `Command` e `ToolRegistry` por id (M1)
- [ ] Pincéis como `BrushDefinition` carregável de arquivo (M2)
- [ ] Ações da GUI como `Command` com id estável (M1 em diante)
- [ ] `docs/FORMAT.md` e API do `Document` documentadas (M6)
- [ ] Pasta de usuário definida (`~/.local/share/mutpaint/{brushes,tones,plugins}`) e carregada na inicialização (M2)

### Tarefas do M11 (quando chegar a hora)
- [ ] Definir manifesto do plugin (`plugin.toml`: id, nome, versão, versão mínima da API, permissões)
- [ ] Definir **API versionada** (`api_version`), com regras de compatibilidade
- [ ] Carregador: descobrir, validar e registrar plugins na inicialização
- [ ] Gerenciador de plugins na UI (ativar/desativar, ver erros)
- [ ] Plugin que falha não derruba o app (isolar e mostrar erro)
- [ ] Documentação e um plugin de exemplo em `examples/plugins/`

---

## Backlog (sem urgência)

- [ ] Redesenho por dano parcial e carregamento assíncrono de imagens grandes
- [ ] Tema claro/escuro consistente
- [ ] Atalhos personalizáveis
- [ ] Importar/exportar ORA (OpenRaster) e PSD básico
- [ ] Modo de tela cheia e modo de desenho sem painéis
- [ ] Espelhar o canvas (flip horizontal) para revisar o desenho
- [ ] Profile de cor (sRGB/Gray) e modo "preto e branco 1-bit" para impressão
- [ ] Internacionalização (gettext): pt-BR e en

---

## Registro de decisões

Anote aqui decisões importantes (data, o que, por quê). Ajuda muito quando você voltar ao projeto depois de meses.

| Data | Decisão | Motivo |
|---|---|---|
| 2026-12-05 | Retomar o projeto como editor de mangá para Linux; focar em base antes de plugins | Fundação (documento, undo, camadas) destrava todo o resto |