# Paint RS

Clone do MS Paint feito em Rust com `eframe/egui`.

## Executar

Dê um duplo clique em `PaintRS.exe` (ou rode `.\PaintRS.exe`).

## Funcionalidades

- Lápis (1 px), pincel e borracha com tamanho ajustável (1–64)
- Balde de tinta (preenchimento por inundação)
- Conta-gotas (clique = cor 1, botão direito = cor 2)
- Linha, retângulo, elipse e triângulo (contorno ou preenchido)
- Seleção retangular: mover, recortar, copiar, colar, excluir, recortar imagem
- Texto (fonte bitmap, escala ajustável)
- Paleta de 28 cores + seletor de cores para cor 1 e cor 2
- Zoom de 25% a 1600%
- Desfazer/refazer (40 níveis)
- Novo, abrir (PNG/JPG/BMP/GIF), salvar/salvar como PNG
- Redimensionar imagem, inverter cores, limpar imagem

## Atalhos

`Ctrl+Z` desfazer, `Ctrl+Y` refazer, `Ctrl+C/X/V` copiar/recortar/colar,
`Ctrl+A` selecionar tudo, `Del` excluir seleção, `Esc` desselecionar,
`Ctrl+S` salvar, `Ctrl+O` abrir, `Ctrl+N` nova imagem.

## Recompilar

Esta máquina não tem o linker do MSVC nem um MinGW completo, então o build usa
`cargo-xwin` + `rust-lld`. Rode:

```powershell
.\build.ps1
```

O script usa as ferramentas em `C:\prs-target\tools` (cargo-xwin e um shim
`lld-link.exe`) e gera `PaintRS.exe` na raiz do projeto. Se um dia instalar o
Visual Studio Build Tools, basta rodar `cargo build --release` normalmente.
