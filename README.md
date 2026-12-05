# MutPaint

Um editor de mangá e quadrinhos para Linux, escrito em Rust com GTK 4 e Cairo.

> Em desenvolvimento — estágio inicial.

## Funcionalidades

- Abrir imagens (PNG, JPEG e outros formatos pixbuf)
- Mover, aproximar e rotacionar o canvas
- Ferramenta pincel

## Dependências

Você precisa dos pacotes de desenvolvimento do GTK 4 para a sua distro:

- **Debian/Ubuntu:** `sudo apt install libgtk-4-dev`
- **Fedora:** `sudo dnf install gtk4-devel`
- **Arch Linux:** `sudo pacman -S gtk4 base-devel`

## Compilar

```sh
cargo build --release
```

## Executar

```sh
cargo run
# ou
./target/release/mut_paint
```

## Controles

| Ação | Atalho |
|---|---|
| Abrir imagem | <kbd>Ctrl</kbd>+<kbd>O</kbd> |
| Sair | <kbd>Ctrl</kbd>+<kbd>Q</kbd> |
| Aproximar | <kbd>Ctrl</kbd>+<kbd>+</kbd> |
| Afastar | <kbd>Ctrl</kbd>+<kbd>-</kbd> |
| Ferramenta mover | <kbd>Espaço</kbd> |
| Ferramenta pincel | <kbd>Ctrl</kbd>+<kbd>B</kbd> |

A roda do mouse sobre o canvas aproxima. Arraste com a ferramenta Mover para
deslocar o canvas. Girar para a esquerda/direita está na barra de ferramentas.

## Captura de tela

_Adicione uma captura de tela aqui._

## Licença

[GPL-3.0-or-later](LICENSE)
