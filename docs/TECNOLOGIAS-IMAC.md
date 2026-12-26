# POCO F3 como iMac — todas as tecnologias

Objetivo: POCO processa (Adreno 650/Snapdragon 870), PC (i3-3220 + GT 610
+ HD 2500) mostra e manda teclado/mouse, como um iMac/desktop de verdade.
O iDroid/macOS roda dentro do POCO; o poco-link é a ponte.

## Já ligado no poco-link (perfis)
| Tecnologia | Como | Ganho |
|---|---|---|
| Display virtual 16:9 | `--new-display=1920x1080` (scrcpy ≥3) | tarja zero, desktop nasce 16:9 |
| UHID teclado+mouse | `--keyboard=uhid --mouse=uhid` | celular vê HID físico de kernel, sem root, efeito hub USB |
| Decode DXVA/D3D11VA | `--hwdec=d3d11va` + sonda `poco-link dxva` | H.264 decodifica na GT 610/iGPU, CPU livre |
| Bitrate alto USB | 24–40 Mbps (padrão oficial: 8) | some borrão/bloco |
| 120 fps | `--max-fps=120` (tela F3 120 Hz) | framerate real |
| Buffer zero + pacing | `--video-buffer=0`; módulo `pacing.rs` latest-frame-wins | frame velho descartado, não enfileira |
| Mouse raw | módulo `raw_mouse.rs` (WM_INPUT -> relatório UHID, sem aceleração) | mira 1:1, delta grande fatiado sem perder |
| Áudio Opus | `--audio-codec=opus` | som do POCO no PC, baixa latência |
| Clipboard 2 sentidos | autosync padrão do scrcpy | copiar/colar PC <-> POCO |
| Arrastar arquivo/APK | padrão do scrcpy (drag&drop) | soltar arquivo instala/copia |
| Tela apagada + stay-awake | perfil latência/jogo | POCO frio, bateria poupa |

## No fork do scrcpy (oficial não tem) — ver FORK-SCRCPY.md
1. Preset POCO automático (detecta modelo/USB e escolhe bitrate/fps/codec).
2. HUD de latência (encode+rede+decode+apresentação separados).
3. Estatística de pacing (descartados/substituídos) na janela.
4. Coalescência de relatório de mouse raw a 1000 Hz -> UHID.
5. Reconexão automática USB sem perder display virtual.
6. Bitrate adaptativo por velocidade real do cabo (USB2 x USB3).
7. Atalho desktop/iMac: um clique abre display virtual + UHID + fullscreen.

## Limites honestos
- GT 610 não decodifica H.265 em hardware: usar H.264 no teu PC.
- UHID não é hub USB físico; pro Android o efeito é o mesmo.
- Adreno não vira GPU do PC: quem renderiza é o POCO, PC decodifica/mostra.
- Nada testado no Windows/POCO daqui: `doctor`, `dxva`, `selftest` são a prova local; prova real é no teu PC com cabo.
