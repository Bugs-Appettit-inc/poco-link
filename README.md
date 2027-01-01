# poco-link

POCO F3 como desktop/"iMac" via USB no Windows: o celular processa
(Adreno 650), o PC mostra e manda teclado/mouse como HID físico.

Launcher em Rust (zero dependências) que configura o
[scrcpy](https://github.com/Genymobile/scrcpy) certo pra este hardware
(POCO F3 + i3-3220/GT 610/HD 2500): H.264 (único decode em hardware nas
duas GPUs do PC), 60 fps, 12–16 Mbps, UHID teclado+mouse, display
virtual 1920×1080 sem tarja preta, buffer zero, decode D3D11VA.

## Pesquisa

Pesquisa concreta completa, com fontes, números e limites:
[docs/PESQUISA.md](docs/PESQUISA.md) — encode MediaCodec, decode
GT 610/HD 2500, UHID/AOA/OTG, display virtual, latência/frame pacing,
alternativas (Sunshine/Moonlight, Apollo, spacedesk, Parsec, Deskreen,
Weylus), iDroid e recomendação fechada.
Também: [docs/RELATORIO-GANHO.md](docs/RELATORIO-GANHO.md),
[docs/TECNOLOGIAS-IMAC.md](docs/TECNOLOGIAS-IMAC.md),
[docs/FORK-SCRCPY.md](docs/FORK-SCRCPY.md).

## Uso (Windows)

1. Baixar scrcpy oficial (zip Windows, ≥ 3.0) e extrair.
2. Compilar: Rust via rustup + `build-windows.bat`
   (ou `cargo build --release`).
3. Copiar `poco-link.exe` pra pasta do scrcpy.
4. POCO no USB, depuração USB ligada.
   `poco-link doctor`, `poco-link dxva`, `poco-link run desktop`
   (perfis: `qualidade`, `latencia`, `desktop`, `jogo`).

## Estado

Protótipo compilado/testado no host Linux (6 testes + selftest);
**não testado ainda no Windows/POCO do dono**. Pacing latest-frame,
mouse raw WM_INPUT→UHID e sonda DXVA implementados em Rust; patches C
do fork do scrcpy descritos, não compilados.

## Licença


Copyright © 2026-2027 Bugs-Appettit-inc e contribuidores.

GPL-3.0-or-later. scrcpy é Apache-2.0 (Genymobile); este projeto não
inclui código dele, só o invoca.
