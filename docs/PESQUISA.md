# Pesquisa concreta — POCO F3 como desktop/"iMac" via USB no Windows

Data: 2026-12-26. Hardware alvo: POCO F3 (Snapdragon 870, Adreno 650,
tela 2400×1080 20:9 a 120 Hz, USB-C **2.0**) e PC gabicnt-2 no Windows
(i3-3220, GT 610 Fermi, HD Graphics 2500 Ivy Bridge, 7,7 GB RAM).
Nada aqui foi medido no aparelho; números de fonte estão marcados e o
que é estimativa de engenharia está dito como estimativa.

## 0. O limite físico que decide tudo

O POCO F3 é USB 2.0 (480 Mbps de sinalização, ~280–320 Mbps práticos,
30–40 MB/s) e **não tem DisplayPort Alt Mode/HDMI**: não existe vídeo
cru pelo cabo. Toda solução é vídeo comprimido + input sobre túnel ADB,
USB tethering (RNDIS) ou AOA. A Adreno não vira GPU do PC: o POCO
renderiza e codifica, o PC decodifica e mostra. Dividir o mesmo quadro
entre Adreno e GT 610 não compensa (USB atrasa, memória não é
compartilhada, cada lado espera o outro).
Fonte specs: https://www.gsmarena.com/xiaomi_poco_f3-10758.php

Duas direções, vencedores diferentes:
- **A: Windows aparece na tela do POCO** (POCO = monitor touch).
- **B: POCO é o computador, Windows é monitor/teclado/mouse** — é a do
  poco-link e a do "iMac" (iDroid/macOS rodando dentro do POCO).

## 1. scrcpy — arquitetura (direção B, vencedor disparado)

Genymobile/scrcpy, Apache-2.0, versão de referência v5.2.
- Cliente nativo no PC: SDL (janela/eventos), FFmpeg (decode), libusb (AOA).
- Servidor Java no Android: JAR com classes.dex enviado para
  /data/local/tmp e executado via app_process como usuário `shell`.
  Sem root, sem app permanente, exige depuração USB no modo normal.
- Captura e encode da Surface via MediaCodec; áudio via AudioRecord +
  MediaCodec assíncrono. Até 3 sockets: vídeo, áudio, controle.
- Túnel ADB reverso por padrão. Protocolo interno muda entre versões:
  cliente e servidor precisam da **mesma versão**.
Fontes: https://github.com/Genymobile/scrcpy ·
https://github.com/Genymobile/scrcpy/blob/master/doc/develop.md

## 2. Encode no POCO (MediaCodec)

Codecs aceitos: h264 (padrão), h265, av1, vp8, vp9. Oficial: H.265
qualidade melhor por bitrate, **H.264 latência menor**. Padrão 8 Mbps;
exemplos oficiais 2 e 16 Mbps; sem teto universal declarado.
`--max-fps` é teto, não garantia; stream só gera quadro quando a tela
muda; `--max-size` reduz mantendo proporção; falha de encode tenta
definição menor. Encoders reais da ROM: `scrcpy --list-encoders`.
Fonte: https://github.com/Genymobile/scrcpy/blob/master/doc/video.md

Snapdragon 870/Adreno 650: encode/decode HW H.264 e H.265 (HEVC 10
bits), **sem AV1 em hardware**. Tela 2400×1080 = 2,59 Mpx; a 60 fps
155,5 Mpx/s, a 120 fps 311 Mpx/s; 1920×1080@60 = 124,4 Mpx/s. O README
declara 30–120 fps conforme aparelho — não é garantia de 2400×1080@120
neste conjunto.

## 3. Decode no PC — o gargalo real

**GT 610 (Fermi GF119, PureVideo VP5/Feature Set D):** H.264 decode
completo até Level 4.1, bitrate máximo 45 Mbps na tabela NVIDIA,
resolução de decoder até ~4032×4080; MPEG/VC-1 também. **Sem H.265,
VP8/VP9, AV1 e sem NVENC** (encode HW só Kepler+). HDMI 1.4a 1080p60.
Driver Windows final Fermi: 391.35. Banda de memória 8,0–14,4 GB/s.
**HD 2500 (Ivy Bridge GT1, Quick Sync v2):** H.264 decode+encode HW;
HEVC só Skylake/QSV v5. Se o monitor está só na GT 610, a iGPU pode
ficar desativada e o QSV some — precisa iGPU Multi-Monitor no BIOS.
**Conclusão: H.264 é obrigatório na prática.** H.265/AV1/VP9 caem em
software no i3-3220: mais CPU, latência e instabilidade.
Fontes: https://docs.nvidia.com/video-technologies/video-codec-sdk/13.0/nvdec-video-decoder-api-prog-guide/index.html ·
https://jellyfin.org/docs/general/administration/hardware-acceleration/intel/ ·
https://en.wikipedia.org/wiki/Nvidia_PureVideo

Caminhos Windows, em ordem: FFmpeg + **D3D11VA mantendo frame na GPU**
(`-hwaccel d3d11va -hwaccel_output_format d3d11`; sem o formato de
saída, copyback pra RAM pode matar o ganho — medido 7× mais lento num
teste Iris Xe, mecanismo vale aqui); Media Foundation + DXGI Device
Manager (NV12, confirmar IMFDXGIBuffer, senão caiu pra software
silencioso); DXVA2 legado D3D9; QSV via DXVA2/D3D11VA filho.
scrcpy: `--hwdec=auto|d3d11va|disabled`; exigir d3d11va falha em vez
de cair pra software — bom pra diagnosticar.
Fontes: https://learn.microsoft.com/windows/win32/medfound/supporting-dxva-2-0-in-media-foundation ·
https://ffmpeg.org/legal.html (FFmpeg LGPL, build com x264/x265 vira GPL)

## 4. Display virtual e modo desktop

`scrcpy --new-display=1920x1080[/240] [--flex-display]
[--display-ime-policy=local] [--no-vd-destroy-content]
[--start-app=<pacote>] [--no-vd-system-decorations]`
Display Android separado, destruído ao sair; apps nele idem por padrão.
Algumas ROMs mostram launcher, outras tela vazia até abrir app.
Controle de display secundário só Android 10+. É isso que mata a tarja
preta: a imagem nasce 16:9 em vez de espelhar o 20:9.
Fonte: https://github.com/Genymobile/scrcpy/blob/master/doc/virtual-display.md

Display virtual ≠ janelas flutuantes. Freeform/desktop mode depende de
flags (`enable_freeform_support`, `force_desktop_mode_on_external_displays`,
`force_resizable_activities` via `adb shell settings put global`) e do
que a HyperOS expõe; app precisa aceitar resize. Sem saída externa no
F3, o display virtual do scrcpy substitui o monitor.
`DisplayManager.createVirtualDisplay` completo é privilegiado; o scrcpy
usa o privilégio shell do ADB. MediaProjection é o caminho com
consentimento do usuário.

**iDroid** (tiann, GPL-3.0-or-later): iOS/iPadOS/macOS sem modificação
em app comum arm64, sem root — WIP assumido, firmware da Apple sob
licença da Apple (zona cinzenta fora de hardware Apple), ~50 GB livres,
GPU só lista curta de Adreno, app criptografado da App Store não roda.
iDroid + scrcpy new-display é plausível, ninguém provou o combo;
performance é o gargalo. https://github.com/tiann/idroid

## 5. Input: SDK × UHID × AOA × OTG

- **SDK** (padrão): injeta evento pela API Android, mouse absoluto,
  teclado ~ASCII, permite pinça Ctrl+clique. Xiaomi pode exigir
  "Depuração USB (configurações de segurança)" + reiniciar.
- **UHID** (`-K -M`): teclado/mouse HID virtuais de kernel (/dev/uhid,
  Android 8+), o Android enxerga como físicos — efeito de hub USB sem
  root e sem OTG. Todos os caracteres/IME, desliga teclado na tela,
  funciona por TCP, sem o problema AOA/Windows. Mouse captura o
  ponteiro (Alt/Super alterna). **Recomendado pro desktop.**
- **AOA** (Android Open Accessory v2): HID direto por USB control
  transfers (requests 54–57), sem servidor/ADB — mas só USB, troca o
  modo USB (conflita com ADB/tethering) e **no Windows pode só
  funcionar em OTG, não durante o espelhamento** (ADB já abriu o USB).
- **OTG** (`scrcpy --otg`): PC vira teclado/mouse HID, sem depuração
  USB, **sem vídeo nem áudio**.
Fontes: https://github.com/Genymobile/scrcpy/blob/master/doc/keyboard.md ·
https://github.com/Genymobile/scrcpy/blob/master/doc/mouse.md ·
https://github.com/Genymobile/scrcpy/blob/master/doc/otg.md ·
https://source.android.com/docs/core/interaction/accessories/protocol

## 6. Áudio e clipboard

Áudio: Android 11+ (12+ direto; 11 exige tela desbloqueada ao iniciar;
≤10 desativa). Codecs opus (padrão)/aac/flac/raw, 128 kbps, buffer
alvo 50 ms + saída 10 ms. `--audio-dup` (som nos dois) Android 13+,
fonte playback, app pode recusar captura.
Fonte: https://github.com/Genymobile/scrcpy/blob/master/doc/audio.md
Clipboard texto sincroniza automático Android→PC; Ctrl+C/X/V encaminha
com sync PC→Android antes de colar; MOD+C/X/V alternativo (Android 7+);
MOD+Shift+V injeta como teclas. Alerta oficial: colado vira clipboard
do Android, qualquer app lê — nada de senha por esse caminho.
Fonte: https://github.com/Genymobile/scrcpy/blob/master/doc/control.md

## 7. Latência e frame pacing

Declarado pelo scrcpy: **35–70 ms, 30–120 fps, ~1 s até 1ª imagem**,
sem buffer de vídeo por padrão, pacote com limite conhecido (otimização
que cortou 1 quadro). Não é garantia pra este conjunto.
Orçamento estimado (engenharia, não medição) 1080p60 H.264 USB monitor
60 Hz: captura/composição 4–17 ms, encode HW sem B-frame 5–10 ms,
transporte 1–3 ms (keyframe de 200 KB a 35 MB/s = ~5,7 ms sozinho),
decode HW 2–6 ms, conversão/apresentação 1–4 ms, espera VSync 0–16,7
(média 8,3), DWM em janela 0–16,7 extras. Total imagem ~25–70 ms,
realista 35–70; input de volta +2–10; **input-to-photon ~40–85 ms**.
Regras: cada quadro em fila a 60 fps = +16,7 ms; zero B-frame/lookahead;
buffer de jitter 0–1 quadro descartando atrasado (latest-frame-wins);
mailbox > FIFO com fila; immediate = menor latência com tearing.
120 Hz no POCO não vira 120 Hz em monitor 60 Hz: cap 60 reduz encode,
banda e jitter. Bitrate: 8 Mbps ≈ 2,5–2,9% do USB prático; 16 Mbps
≈ 5%; teto útil ~16 Mbps — acima, keyframe/fila pioram sem ganho.
Fontes: https://github.com/Genymobile/scrcpy ·
https://github.com/Genymobile/scrcpy/pull/646

## 8. Alternativas (direção A e base pra construir)

| Solução | O que faz | Transporte | Licença/preço | Limite |
|---|---|---|---|---|
| spacedesk | monitor virtual estendido de verdade no Windows, touch/stylus | USB AOA/tethering, Wi-Fi | proprietário, grátis privado | fechado, latência pior, driver gráfico de terceiro |
| Sunshine+Moonlight | stream de jogo baixa latência, captura display existente | IP (USB tethering; ADB só TCP não serve p/ UDP) | GPL-3.0 | monitor virtual precisa driver à parte |
| Apollo+Artemis | fork com display virtual embutido (SudoVDA/IddCx) que casa resolução/Hz do cliente | IP/USB tethering | GPL-3.0 | fork de 1 dev, Artemis fora da Play Store |
| Parsec | remoto/jogo | rede, exige internet p/ login | proprietário, Personal grátis 60 fps, Warp US$ 8,33/mês | conta obrigatória, multi-monitor pago |
| Deskreen CE | espelha no navegador (WebRTC) | rede local | AGPL-3.0 | Electron+WebRTC = latência maior |
| Weylus | espelha + mesa digitalizadora | rede local, navegador | AGPL-3.0+ | sem criptografia, melhor no Linux |

Links: https://github.com/SunshineStream/Sunshine ·
https://github.com/moonlight-stream/moonlight-android ·
https://github.com/ClassicOldSong/Apollo ·
https://github.com/VirtualDrivers/Virtual-Display-Driver ·
https://parsec.app/pricing · https://github.com/pavlobu/deskreen ·
https://github.com/H-M-H/Weylus · https://www.spacedesk.net/download/

Base pra construir próprio: monitor virtual de verdade no Windows exige
driver **IddCx** (UMDF, Session 0) — app Rust comum não cria monitor;
ou usa pronto (Virtual Display Driver, SudoVDA, spacedesk) ou escreve
IDD em C++/WDK assinado. Rust Windows: crate `windows` (Microsoft,
MIT/Apache-2.0) p/ Desktop Duplication/WGC, WASAPI, SendInput; `winit`
só janela/evento; `ffmpeg-next` wrapper, licença é a do build FFmpeg.
USB tethering RNDIS dá IP pros dois lados; `adb forward/reverse` só TCP;
gnirehtet faz reverse tethering sem root via VPN+ADB.
Fontes: https://learn.microsoft.com/windows-hardware/drivers/display/indirect-display-driver-model-overview ·
https://github.com/microsoft/windows-rs

## 9. Recomendação fechada pra este hardware

1. H.264 High, sem B-frame, GOP curto/intra-refresh, cap rígido.
2. Desktop: `--new-display=1920x1080/240 --flex-display
   --display-ime-policy=local --no-vd-destroy-content -K -M
   --video-codec=h264 --max-fps=60 -b16M --hwdec=d3d11va`
   (se vazio, `--start-app=<launcher>`).
3. Espelho: nativo 16 Mbps/60; engasgou, `--max-size=1920 -b12M`;
   diagnóstico `--max-size=1600 -b8M`.
4. Decode D3D11VA frame na GPU; fallback DXVA2; QSV só com iGPU ativa.
5. Apresentação latest-frame/mailbox, no máximo 1 quadro em voo.
6. Cabo direto na placa-mãe, sem hub barato; Wi-Fi só conveniência
   (Wi-Fi 6 do F3 mediu 884 Mbps iperf3 em review, mas jitter/fila do
   roteador pioram pacing — cabo ganha em latência estável).
7. Meta honesta: 35–70 ms imagem, 40–85 ms input-to-photon. Abaixo de
   ~30 ms total pede monitor alta taxa e caminho sem DWM/fila: não é
   promessa realista com GT 610 + monitor 60 Hz.
8. Direção A hoje: spacedesk USB (instala e vira monitor) ou
   Apollo+Artemis com USB tethering (qualidade/latência).
9. Produto próprio: fork Apache-2.0 do scrcpy (direção B) ou GPL
   Sunshine/Moonlight (direção A). Deskreen/Weylus só aceitando AGPL.
   Parsec/spacedesk fechados: referência de UX, não base.

## 10. O que o oficial não tem (nosso fork/launcher)

Preset automático por aparelho, HUD de latência por etapa
(encode/transporte/decode/apresentação), estatística de pacing
(descartados/idade do quadro), mouse raw coalescido WM_INPUT→UHID,
sonda DXVA antes de abrir, bitrate adaptativo pelo cabo, modo iMac de
1 clique com reconexão. Detalhe em FORK-SCRCPY.md e TECNOLOGIAS-IMAC.md.
Reescrever cliente em Rust sozinho ganha quase nada: gargalo é encode
MediaCodec, decode GT 610/i3 e USB; ganho real é configuração certa +
essas camadas. Ver RELATORIO-GANHO.md.

## 11. Limites e o que só o teste no aparelho confirma

- Nada medido no POCO/Windows do Mateus: latência real, freeform na
  HyperOS dele, launcher no display virtual, D3D11VA no driver Fermi
  391.35, iGPU ativa junto da GT 610.
- Preços/licenças conferidos 2026-12-26 nas páginas oficiais/repos.
- UHID não é hub USB físico; pro Android o efeito é o mesmo.
- iDroid/macOS: experimento, não desktop utilizável comprovado.
