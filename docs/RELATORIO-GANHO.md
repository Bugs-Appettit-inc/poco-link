# poco-link — novo scrcpy em Rust pro POCO F3: qual o ganho?

## Resposta curta
Reescrever o scrcpy em Rust, por si só, ganha **quase nada** em qualidade/fps/latência.
O gargalo não é a linguagem do cliente: é o encode MediaCodec no POCO (Snapdragon 870),
o decode no PC (i3-3220 + GT 610) e o USB. O scrcpy oficial já declara 35–70 ms de
latência e até 120 fps — ele já é C otimizado com FFmpeg/SDL.

O ganho real vem de **configuração + o que o scrcpy já tem e tu não estava usando**:

| Problema teu | Causa | Correção | Ganho esperado |
|---|---|---|---|
| Qualidade ruim | bitrate padrão 8 Mbps pra 2400×1080 | 24–40 Mbps (USB aguenta) | some o borrão/bloco em movimento |
| Framerate ruim | sem `--max-fps`, decode pesado | `--max-fps=120`, H.264 no perfil latência | até 120 fps reais (tela do F3 é 120 Hz) |
| Tarja preta | celular 20:9 × monitor 16:9 | janela na proporção exata; ou `--new-display=1920x1080` | tarja zero; no desktop a imagem nasce 16:9 |
| Teclado/mouse não reconhecidos | injeção SDK (Xiaomi ainda bloqueia sem "depuração USB (segurança)") | `--keyboard=uhid --mouse=uhid` | celular enxerga HID físico de kernel, como hub USB, sem root |
| Latência | buffer de vídeo | `--video-buffer=0`, cabo USB, `--no-audio` no jogo | frame mostrado assim que chega |

## O que o protótipo faz (Rust, zero dependências, 386 KB)
- `poco-link doctor` — checa scrcpy/adb/celular/modelo/tela.
- `poco-link show <perfil>` — mostra o comando gerado.
- `poco-link run <perfil>` — roda.
- Perfis: `qualidade` (H.265 40 Mbps 120 fps nativo), `latencia` (H.264 24 Mbps,
  tela do celular apagada, sem áudio), `desktop` (display virtual 1920×1080 16:9 —
  é onde o iDroid/macOS deve rodar, janela cheia sem tarja), `jogo` (1600 px, 120 fps).
- Todos com UHID teclado+mouse sempre ligados.

## Onde Rust ganharia de verdade (fase 2, se quiser)
1. Cliente nativo Windows com decode por **Media Foundation/DXVA na GT 610** e
   apresentação Direct3D sem cópia — pode cortar alguns ms vs SDL genérico.
2. **Frame pacing** próprio: descartar frame velho em vez de enfileirar.
3. Input UHID com polling de mouse raw (WM_INPUT) — mouse relativo de jogo.
4. Um .exe único, sem depender da pasta do scrcpy (embutir servidor+adb).
Isso é semanas de trabalho pra ganhar talvez 5–15 ms. O perfil certo ganha hoje.

## Limites honestos
- Protótipo compilado e testado no host Linux (show/doctor); **não testado no
  Windows nem no POCO F3** — sem aparelho conectado aqui.
- `--new-display` exige scrcpy ≥ 3.0; conferir com `scrcpy --version`.
- H.265 40 Mbps exige decode H.265 no PC; GT 610 (Fermi) **não** decodifica H.265
  em hardware — no teu PC o perfil `qualidade` pode pesar na CPU. Pra ti,
  `latencia`/`desktop` em H.264 são os certos; qualidade H.265 só se o i3 aguentar.
- UHID não é hub USB físico: é HID virtual criado pelo kernel do Android.
  Pro celular, o efeito é o mesmo (teclado/mouse físicos), sem root e sem OTG.
- Modo desktop de verdade depende do app no celular aceitar display virtual
  (iDroid rodando numa tela 16:9 separada); o espelho comum continua 20:9.

## Como usar no Windows
1. Baixar scrcpy oficial (zip Windows) e extrair.
2. Compilar: instalar Rust (rustup) e rodar `build-windows.bat`, ou
   `cargo build --release` — gera `target\release\poco-link.exe`.
3. Copiar `poco-link.exe` pra pasta do scrcpy (junto do `scrcpy.exe`/`adb.exe`).
4. POCO no USB, depuração USB ligada. `poco-link doctor`, depois
   `poco-link run desktop` (ou `latencia`).
