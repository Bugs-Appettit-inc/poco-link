//! Sonda DXVA (Windows): a GT 610 decodifica H.264 em hardware?
//! Via D3D11CreateDevice + ID3D11VideoDevice::CheckVideoDecoderProfile
//! com o GUID do perfil H.264 VLD. Zero dependências (FFI COM manual).
//! Fora do Windows: stub honesto (não finge resultado).

#[derive(Debug, Clone)]
pub struct DxvaReport {
    pub platform_windows: bool,
    pub d3d11_device_ok: bool,
    pub h264_vld: Option<bool>,
    pub note: String,
}

#[cfg(not(windows))]
pub fn probe() -> DxvaReport {
    DxvaReport {
        platform_windows: false,
        d3d11_device_ok: false,
        h264_vld: None,
        note: "sonda DXVA só roda no Windows; rode `poco-link dxva` no PC (GT 610/i3)".into(),
    }
}

#[cfg(windows)]
pub fn probe() -> DxvaReport {
    use std::ffi::c_void;
    use std::ptr::null_mut;

    // GUIDs (d3d11.h / dxva.h)
    #[repr(C)]
    struct Guid { d1: u32, d2: u16, d3: u16, d4: [u8; 8] }
    // IID_ID3D11VideoDevice {10EC4D5B-975A-4689-B9E4-D0AA3434343A}
    const IID_VIDEO_DEVICE: Guid = Guid {
        d1: 0x10EC_4D5B, d2: 0x975A, d3: 0x4689,
        d4: [0xB9, 0xE4, 0xD0, 0xAA, 0x34, 0x34, 0x34, 0x3A],
    };
    // D3D11_DECODER_PROFILE_H264_VLD_NOFGT {1B81BE68-A0C7-11D3-B984-00C04F2E73C5}
    const H264_VLD: Guid = Guid {
        d1: 0x1B81_BE68, d2: 0xA0C7, d3: 0x11D3,
        d4: [0xB9, 0x84, 0x00, 0xC0, 0x4F, 0x2E, 0x73, 0xC5],
    };

    #[link(name = "d3d11")]
    extern "system" {
        fn D3D11CreateDevice(
            adapter: *mut c_void, driver_type: u32, software: *mut c_void,
            flags: u32, feature_levels: *const u32, num_levels: u32,
            sdk_version: u32, device: *mut *mut c_void,
            feature_level: *mut u32, context: *mut *mut c_void,
        ) -> i32;
    }

    type QueryInterface = unsafe extern "system" fn(*mut c_void, *const Guid, *mut *mut c_void) -> i32;
    type Release = unsafe extern "system" fn(*mut c_void) -> u32;
    // ID3D11VideoDevice vtable: IUnknown(3) + CreateVideoDecoder(3)
    // + CreateVideoProcessor(4) + CreateVideoProcessorEnumerator(5)
    // + GetVideoDecoderProfileCount(6) + GetVideoDecoderProfile(7)
    // + CheckVideoDecoderFormat(8) + GetVideoDecoderConfigCount(9)
    // + GetVideoDecoderConfig(10) + GetVideoProcessorCaps(11)
    // + CheckVideoProcessorFormat(12) + GetVideoProcessorRateConversionCaps(13)
    // + GetVideoProcessorCustomRate(14) + GetVideoProcessorFilterRange(15)
    // CheckVideoDecoderProfile não existe na vtable pública; o caminho
    // público é enumerar GetVideoDecoderProfile e comparar GUID.
    type GetProfileCount = unsafe extern "system" fn(*mut c_void) -> u32;
    type GetProfile = unsafe extern "system" fn(*mut c_void, u32, *mut Guid) -> i32;

    unsafe {
        let mut device: *mut c_void = null_mut();
        let mut context: *mut c_void = null_mut();
        // D3D_DRIVER_TYPE_HARDWARE=1, D3D11_SDK_VERSION=7
        let hr = D3D11CreateDevice(null_mut(), 1, null_mut(), 0, null_mut(), 0, 7,
                                   &mut device, null_mut(), &mut context);
        if hr < 0 || device.is_null() {
            return DxvaReport { platform_windows: true, d3d11_device_ok: false,
                h264_vld: None, note: format!("D3D11CreateDevice falhou hr=0x{:08X}", hr as u32) };
        }
        let vtbl = *(device as *const *const usize);
        let qi: QueryInterface = std::mem::transmute(*vtbl.add(0));
        let release: Release = std::mem::transmute(*vtbl.add(2));
        let mut vdev: *mut c_void = null_mut();
        let hr = qi(device, &IID_VIDEO_DEVICE, &mut vdev);
        if hr < 0 || vdev.is_null() {
            release(device);
            if !context.is_null() {
                let cv = *(context as *const *const usize);
                let cr: Release = std::mem::transmute(*cv.add(2));
                cr(context);
            }
            return DxvaReport { platform_windows: true, d3d11_device_ok: true,
                h264_vld: Some(false),
                note: "sem ID3D11VideoDevice: decode H.264 vai pra CPU".into() };
        }
        let vvtbl = *(vdev as *const *const usize);
        let count: GetProfileCount = std::mem::transmute(*vvtbl.add(6));
        let get: GetProfile = std::mem::transmute(*vvtbl.add(7));
        let n = count(vdev);
        let mut found = false;
        for i in 0..n {
            let mut g = Guid { d1: 0, d2: 0, d3: 0, d4: [0; 8] };
            if get(vdev, i, &mut g) >= 0
                && g.d1 == H264_VLD.d1 && g.d2 == H264_VLD.d2
                && g.d3 == H264_VLD.d3 && g.d4 == H264_VLD.d4 {
                found = true;
            }
        }
        let vr: Release = std::mem::transmute(*vvtbl.add(2));
        vr(vdev);
        release(device);
        if !context.is_null() {
            let cv = *(context as *const *const usize);
            let cr: Release = std::mem::transmute(*cv.add(2));
            cr(context);
        }
        DxvaReport {
            platform_windows: true, d3d11_device_ok: true, h264_vld: Some(found),
            note: if found {
                format!("DXVA H.264 VLD presente ({n} perfis): decode em hardware na GT 610/iGPU")
            } else {
                format!("sem perfil H.264 VLD ({n} perfis): decode em CPU, baixe resolução/bitrate")
            },
        }
    }
}
