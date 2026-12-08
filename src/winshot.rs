//! Picture of the whole window as Windows shows it (frame and title bar drawn by Windows),
//! with the app's own picture placed in its client area.

use egui::ColorImage;

#[cfg(windows)]
pub fn whole_window(hwnd: isize, client: &ColorImage) -> Option<ColorImage> {
    use windows_sys::Win32::Foundation::{POINT, RECT};
    use windows_sys::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_EXTENDED_FRAME_BOUNDS};
    use windows_sys::Win32::Graphics::Gdi::{
        ClientToScreen, CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GetDC, ReleaseDC, SelectObject,
        BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS,
    };
    use windows_sys::Win32::Storage::Xps::PrintWindow;
    use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;

    let hwnd = hwnd as windows_sys::Win32::Foundation::HWND;
    unsafe {
        let mut wr: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut wr) == 0 {
            return None;
        }
        let w = wr.right - wr.left;
        let h = wr.bottom - wr.top;
        if w <= 0 || h <= 0 {
            return None;
        }
        let screen = GetDC(std::ptr::null_mut());
        let mem = CreateCompatibleDC(screen);
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -h; // top-down
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB;
        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let bmp = CreateDIBSection(mem, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if bmp.is_null() || bits.is_null() {
            DeleteDC(mem);
            ReleaseDC(std::ptr::null_mut(), screen);
            return None;
        }
        let old = SelectObject(mem, bmp);
        let ok = PrintWindow(hwnd, mem, 2 /* PW_RENDERFULLCONTENT */) != 0;
        let n = (w * h) as usize;
        let data = std::slice::from_raw_parts(bits as *const u8, n * 4).to_vec();
        SelectObject(mem, old);
        DeleteObject(bmp);
        DeleteDC(mem);
        ReleaseDC(std::ptr::null_mut(), screen);
        if !ok {
            return None;
        }
        let mut px: Vec<egui::Color32> = data.chunks_exact(4).map(|c| egui::Color32::from_rgb(c[2], c[1], c[0])).collect();

        // the app's own picture goes in the client area
        let mut origin = POINT { x: 0, y: 0 };
        ClientToScreen(hwnd, &mut origin);
        let (cx, cy) = (origin.x - wr.left, origin.y - wr.top);
        let [cw, ch] = client.size;
        for y in 0..ch as i32 {
            let ty = cy + y;
            if ty < 0 || ty >= h {
                continue;
            }
            for x in 0..cw as i32 {
                let tx = cx + x;
                if tx < 0 || tx >= w {
                    continue;
                }
                px[(ty * w + tx) as usize] = client.pixels[(y as usize) * cw + x as usize];
            }
        }

        // keep only the visible frame (Windows adds invisible resize borders)
        let mut vis: RECT = std::mem::zeroed();
        let (mut l, mut t, mut r, mut b) = (0, 0, w, h);
        if DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            &mut vis as *mut RECT as *mut std::ffi::c_void,
            std::mem::size_of::<RECT>() as u32,
        ) == 0
        {
            l = (vis.left - wr.left).clamp(0, w);
            t = (vis.top - wr.top).clamp(0, h);
            r = (vis.right - wr.left).clamp(l, w);
            b = (vis.bottom - wr.top).clamp(t, h);
        }
        let (ow, oh) = ((r - l) as usize, (b - t) as usize);
        if ow == 0 || oh == 0 {
            return None;
        }
        let mut out = Vec::with_capacity(ow * oh);
        for y in t..b {
            for x in l..r {
                out.push(px[(y * w + x) as usize]);
            }
        }
        Some(ColorImage { size: [ow, oh], pixels: out })
    }
}

#[cfg(not(windows))]
pub fn whole_window(_hwnd: isize, _client: &ColorImage) -> Option<ColorImage> {
    None
}
