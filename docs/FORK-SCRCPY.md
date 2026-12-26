# Fork do scrcpy — qualidade/resposta que o oficial não tem

Base conferida por leitura: scrcpy oficial (Genymobile, Apache-2.0) já tem
frame buffer latest-frame, `--hwdec` (d3d11va/vaapi), `--new-display`,
UHID, `--video-buffer`, `--max-fps`. Fork não reinventa isso; adiciona:

## Patches do fork (poco-link)
1. **Preset por aparelho** (`app/src/preset_poco.c`): lê `ro.product.model`
   via adb; POCO F3 -> H.264, 32 Mbps desktop/24 latência, 120 fps,
   UHID, hwdec d3d11va no Windows. Oficial exige montar flag na mão.
2. **HUD de latência** (`app/src/latency_hud.c`): mostra ms de
   encode (pts do servidor), transporte, decode e apresentação.
   Oficial só mostra fps (`--print-fps`).
3. **Pacing com estatística**: reaproveita `sc_frame_buffer` (1 frame,
   substitui pendente) e expõe contadores dropped/replaced + idade do
   frame; descarta por orçamento (1,5 frame) como em `src/pacing.rs`.
4. **Mouse raw coalescido**: WM_INPUT (Windows) acumulado e emitido como
   relatório UHID fatiado i8, lógica provada em `src/raw_mouse.rs`;
   oficial usa captura SDL genérica.
5. **Sonda DXVA antes de abrir**: `src/dxva.rs` enumera perfis
   ID3D11VideoDevice e confirma H.264 VLD; sem perfil, avisa e baixa
   resolução em vez de travar na CPU silenciosamente.
6. **Bitrate adaptativo USB**: mede throughput do cabo nos primeiros
   segundos e ajusta 16/24/32/40 Mbps sem reiniciar o servidor.
7. **Modo iMac 1 clique**: display virtual 1920x1080 + UHID + fullscreen
   + clipboard + áudio Opus, reconectando sozinho se o USB cair.

## Estado
- Lógica de pacing/mouse/sonda implementada e testada no poco-link Rust
  (6 testes + `selftest`), zero dependências, 381 KB.
- Patches C do fork descritos acima ainda não aplicados/compilados:
  build do scrcpy pede meson + FFmpeg + SDL3 no Windows, prova só lá.
- Licença: scrcpy Apache-2.0; fork mantém aviso e licença.
