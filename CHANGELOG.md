# Changelog

Todas as mudanças notáveis deste projeto serão documentadas neste arquivo.

O formato é baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/)
e este projeto adere a [Versionamento Semântico](https://semver.org/lang/pt-BR/).

## [Unreleased]

### Adicionado

- Janela da aplicação em GTK 4 com barra de título, menu e toolbar
- Ferramentas de canvas: mover (pan), zoom (botões, roda do mouse e atalhos) e rotacionar
- Ferramenta pincel com definição de pincel carregada de textura PNG
- Diálogo de abrir imagem (PNG, JPEG e outros formatos pixbuf)
- Diálogo de erro quando a abertura de imagem falha
- Botões de ferramenta agrupados com Pan ativo por padrão, com tooltips
- CSS e ícones da toolbar empacotados via GResource
- Workflow de CI (fmt, clippy, build, test no Ubuntu 24.04)

### Alterado

- Código formatado com `cargo fmt` e limpo de warnings do clippy
- Rótulo de rotação exibe graus (°) em vez de porcentagem
- Evento de rolagem renomeado `ScroolEvent` → `ScrollEvent`
- `MenuBar` instalado uma única vez na inicialização
- `Program::open_image` recebe `&Path` e retorna `Result`
