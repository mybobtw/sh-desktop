// GDI+ 與 32bpp DIBSection 的 RAII 封裝，確保所有繪圖資源皆能正確釋放、零記憶體洩漏。

use crate::win32::*;
use std::ffi::c_void;
use std::ptr;

#[derive(Clone, Copy)]
pub struct Color(pub u32);

impl Color {
    pub const fn argb(a: u8, r: u8, g: u8, b: u8) -> Self {
        Self(((a as u32) << 24) | ((r as u32) << 16) | ((g as u32) << 8) | (b as u32))
    }

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self::argb(255, r, g, b)
    }

    pub const fn with_alpha(self, a: u8) -> Self {
        Self((self.0 & 0x00FF_FFFF) | ((a as u32) << 24))
    }

    pub fn fade(self, enabled: bool) -> Self {
        if enabled {
            self
        } else {
            let a = ((self.0 >> 24) as f32 * 0.42) as u8;
            self.with_alpha(a)
        }
    }
}

pub struct GdipToken {
    token: usize,
}

impl GdipToken {
    pub fn startup() -> Result<Self, i32> {
        let input = GdiplusStartupInput {
            gdiplus_version: 1,
            debug_event_callback: ptr::null(),
            suppress_background_thread: 0,
            suppress_external_codecs: 0,
        };
        let mut token = 0usize;
        let st = unsafe { GdiplusStartup(&mut token, &input, ptr::null_mut()) };
        if st == 0 {
            Ok(Self { token })
        } else {
            Err(st)
        }
    }
}

impl Drop for GdipToken {
    fn drop(&mut self) {
        if self.token != 0 {
            unsafe {
                GdiplusShutdown(self.token);
            }
            self.token = 0;
        }
    }
}

pub struct GdipBitmap(pub *mut c_void);

impl GdipBitmap {
    pub fn new_pargb(width: i32, height: i32) -> Option<Self> {
        let mut ptr_img: *mut c_void = ptr::null_mut();
        let st = unsafe {
            GdipCreateBitmapFromScan0(
                width,
                height,
                0,
                PIXEL_FORMAT_32BPP_PARGB,
                ptr::null_mut(),
                &mut ptr_img,
            )
        };
        if st == 0 && !ptr_img.is_null() {
            Some(Self(ptr_img))
        } else {
            None
        }
    }

    pub fn from_bytes(bytes: &[u8]) -> Option<Self> {
        unsafe {
            let stream = SHCreateMemStream(bytes.as_ptr(), bytes.len() as UINT);
            if stream.is_null() {
                return None;
            }
            let mut img: *mut c_void = ptr::null_mut();
            let st = GdipCreateBitmapFromStream(stream, &mut img);
            // 釋放 IStream（IUnknown::Release 位於 vtable 索引 2）
            let vtbl = *(stream as *const *const *const c_void);
            let release: unsafe extern "system" fn(*mut c_void) -> u32 =
                std::mem::transmute(*vtbl.add(2));
            release(stream);
            if st == 0 && !img.is_null() {
                Some(Self(img))
            } else {
                None
            }
        }
    }
}

impl Drop for GdipBitmap {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                GdipDisposeImage(self.0);
            }
            self.0 = ptr::null_mut();
        }
    }
}

pub struct GdipGraphics(pub *mut c_void);

impl GdipGraphics {
    pub fn from_bitmap(bmp: &GdipBitmap) -> Option<Self> {
        let mut g: *mut c_void = ptr::null_mut();
        let st = unsafe { GdipGetImageGraphicsContext(bmp.0, &mut g) };
        if st == 0 && !g.is_null() {
            Some(Self(g))
        } else {
            None
        }
    }

    pub fn set_smoothing(&self, mode: i32) {
        unsafe {
            GdipSetSmoothingMode(self.0, mode);
        }
    }
    pub fn set_pixel_offset(&self, mode: i32) {
        unsafe {
            GdipSetPixelOffsetMode(self.0, mode);
        }
    }
    pub fn set_interpolation(&self, mode: i32) {
        unsafe {
            GdipSetInterpolationMode(self.0, mode);
        }
    }
    pub fn set_compositing(&self, mode: i32) {
        unsafe {
            GdipSetCompositingMode(self.0, mode);
        }
    }
    pub fn set_text_hint(&self, mode: i32) {
        unsafe {
            GdipSetTextRenderingHint(self.0, mode);
        }
    }
    pub fn set_clip_rect(&self, r: RectF) {
        unsafe {
            // CombineModeReplace = 0
            GdipSetClipRect(self.0, r.x, r.y, r.width, r.height, 0);
        }
    }
    pub fn reset_clip(&self) {
        unsafe {
            GdipResetClip(self.0);
        }
    }

    pub fn copy_full_image(&self, bmp: &GdipBitmap, width: i32, height: i32) {
        unsafe {
            GdipDrawImageRectRectI(
                self.0,
                bmp.0,
                0,
                0,
                width,
                height,
                0,
                0,
                width,
                height,
                UNIT_PIXEL,
                ptr::null(),
                ptr::null(),
                ptr::null(),
            );
        }
    }

    pub fn draw_image_rect(&self, bmp: &GdipBitmap, r: RectF) {
        unsafe {
            GdipDrawImageRect(self.0, bmp.0, r.x, r.y, r.width, r.height);
        }
    }

    pub fn fill_round(&self, color: Color, r: RectF, radius: f32) {
        if let (Some(path), Some(brush)) = (GdipPath::round_rect(r, radius), GdipBrush::solid(color)) {
            unsafe {
                GdipFillPath(self.0, brush.0, path.0);
            }
        }
    }

    pub fn fill_gradient_round(&self, top: Color, bottom: Color, r: RectF, radius: f32) {
        let grad_rect = RectF::new(r.x, r.y - 1.0, r.width, r.height + 2.0);
        if let (Some(path), Some(brush)) = (
            GdipPath::round_rect(r, radius),
            GdipBrush::linear_vertical(grad_rect, top, bottom),
        ) {
            unsafe {
                GdipFillPath(self.0, brush.0, path.0);
            }
        }
    }

    pub fn stroke_round(&self, color: Color, width: f32, r: RectF, radius: f32) {
        if let (Some(path), Some(pen)) = (GdipPath::round_rect(r, radius), GdipPen::new(color, width)) {
            unsafe {
                GdipDrawPath(self.0, pen.0, path.0);
            }
        }
    }

    pub fn border_round(&self, color: Color, r: RectF, radius: f32) {
        self.stroke_round(
            color,
            1.0,
            RectF::new(r.x + 0.5, r.y + 0.5, r.width - 1.0, r.height - 1.0),
            radius,
        );
    }

    pub fn fill_rect(&self, color: Color, r: RectF) {
        if let Some(brush) = GdipBrush::solid(color) {
            unsafe {
                GdipFillRectangle(self.0, brush.0, r.x, r.y, r.width, r.height);
            }
        }
    }

    pub fn fill_ellipse(&self, color: Color, r: RectF) {
        if let Some(brush) = GdipBrush::solid(color) {
            unsafe {
                GdipFillEllipse(self.0, brush.0, r.x, r.y, r.width, r.height);
            }
        }
    }

    pub fn draw_ellipse(&self, color: Color, width: f32, r: RectF) {
        if let Some(pen) = GdipPen::new(color, width) {
            unsafe {
                GdipDrawEllipse(self.0, pen.0, r.x, r.y, r.width, r.height);
            }
        }
    }

    pub fn draw_line(&self, color: Color, width: f32, x1: f32, y1: f32, x2: f32, y2: f32) {
        if let Some(pen) = GdipPen::new(color, width) {
            unsafe {
                GdipDrawLine(self.0, pen.0, x1, y1, x2, y2);
            }
        }
    }

    pub fn draw_lines(&self, color: Color, width: f32, round_caps: bool, pts: &[PointF]) {
        if let Some(pen) = GdipPen::new(color, width) {
            if round_caps {
                pen.set_round_caps();
            }
            unsafe {
                GdipDrawLines(self.0, pen.0, pts.as_ptr(), pts.len() as i32);
            }
        }
    }

    pub fn measure_string_width(&self, text: &str, font: &GdipFont, fmt: &GdipStringFormat) -> f32 {
        let w: Vec<u16> = text.encode_utf16().collect();
        if w.is_empty() {
            return 0.0;
        }
        let layout = RectF::new(0.0, 0.0, 4096.0, 256.0);
        let mut bbox = RectF::default();
        unsafe {
            GdipMeasureString(
                self.0,
                w.as_ptr(),
                w.len() as i32,
                font.font,
                &layout,
                fmt.0,
                &mut bbox,
                ptr::null_mut(),
                ptr::null_mut(),
            );
        }
        bbox.width
    }

    pub fn draw_string_at(
        &self,
        text: &str,
        font: &GdipFont,
        fmt: &GdipStringFormat,
        brush: &GdipBrush,
        x: f32,
        y: f32,
    ) {
        let w: Vec<u16> = text.encode_utf16().collect();
        if w.is_empty() {
            return;
        }
        let layout = RectF::new(x, y, 0.0, 0.0);
        unsafe {
            GdipDrawString(
                self.0,
                w.as_ptr(),
                w.len() as i32,
                font.font,
                &layout,
                fmt.0,
                brush.0,
            );
        }
    }
}

impl Drop for GdipGraphics {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                GdipDeleteGraphics(self.0);
            }
            self.0 = ptr::null_mut();
        }
    }
}

pub struct GdipPath(pub *mut c_void);

impl GdipPath {
    pub fn round_rect(r: RectF, radius: f32) -> Option<Self> {
        let d = (radius * 2.0).min(r.width.min(r.height)).max(0.1);
        let mut p: *mut c_void = ptr::null_mut();
        let st = unsafe { GdipCreatePath(0, &mut p) };
        if st != 0 || p.is_null() {
            return None;
        }
        unsafe {
            GdipAddPathArc(p, r.x, r.y, d, d, 180.0, 90.0);
            GdipAddPathArc(p, r.right() - d, r.y, d, d, 270.0, 90.0);
            GdipAddPathArc(p, r.right() - d, r.bottom() - d, d, d, 0.0, 90.0);
            GdipAddPathArc(p, r.x, r.bottom() - d, d, d, 90.0, 90.0);
            GdipClosePathFigure(p);
        }
        Some(Self(p))
    }
}

impl Drop for GdipPath {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                GdipDeletePath(self.0);
            }
            self.0 = ptr::null_mut();
        }
    }
}

pub struct GdipBrush(pub *mut c_void);

impl GdipBrush {
    pub fn solid(c: Color) -> Option<Self> {
        let mut b: *mut c_void = ptr::null_mut();
        let st = unsafe { GdipCreateSolidFill(c.0, &mut b) };
        if st == 0 && !b.is_null() {
            Some(Self(b))
        } else {
            None
        }
    }

    pub fn linear_vertical(rect: RectF, top: Color, bottom: Color) -> Option<Self> {
        let mut b: *mut c_void = ptr::null_mut();
        let st = unsafe {
            GdipCreateLineBrushFromRect(
                &rect,
                top.0,
                bottom.0,
                LINEAR_GRADIENT_MODE_VERTICAL,
                0,
                &mut b,
            )
        };
        if st == 0 && !b.is_null() {
            Some(Self(b))
        } else {
            None
        }
    }
}

impl Drop for GdipBrush {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                GdipDeleteBrush(self.0);
            }
            self.0 = ptr::null_mut();
        }
    }
}

pub struct GdipPen(pub *mut c_void);

impl GdipPen {
    pub fn new(c: Color, width: f32) -> Option<Self> {
        let mut p: *mut c_void = ptr::null_mut();
        let st = unsafe { GdipCreatePen1(c.0, width, UNIT_PIXEL, &mut p) };
        if st == 0 && !p.is_null() {
            Some(Self(p))
        } else {
            None
        }
    }

    pub fn set_round_caps(&self) {
        unsafe {
            GdipSetPenStartCap(self.0, LINE_CAP_ROUND);
            GdipSetPenEndCap(self.0, LINE_CAP_ROUND);
            GdipSetPenLineJoin(self.0, LINE_JOIN_ROUND);
        }
    }
}

impl Drop for GdipPen {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                GdipDeletePen(self.0);
            }
            self.0 = ptr::null_mut();
        }
    }
}

pub struct GdipFontFamily(pub *mut c_void);

impl GdipFontFamily {
    pub fn first_available(names: &[&str]) -> Self {
        for &name in names {
            let w = to_wide(name);
            let mut fam: *mut c_void = ptr::null_mut();
            let st = unsafe { GdipCreateFontFamilyFromName(w.as_ptr(), ptr::null_mut(), &mut fam) };
            if st == 0 && !fam.is_null() {
                return Self(fam);
            }
        }
        let mut fam: *mut c_void = ptr::null_mut();
        unsafe {
            GdipGetGenericFontFamilySansSerif(&mut fam);
        }
        Self(fam)
    }

    pub fn metrics(&self, style: i32) -> (f32, f32, f32) {
        let mut em = 2048u16;
        let mut asc = 1600u16;
        let mut desc = 448u16;
        unsafe {
            GdipGetEmHeight(self.0, style, &mut em);
            GdipGetCellAscent(self.0, style, &mut asc);
            GdipGetCellDescent(self.0, style, &mut desc);
        }
        (em.max(1) as f32, asc as f32, desc as f32)
    }
}

impl Drop for GdipFontFamily {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                GdipDeleteFontFamily(self.0);
            }
            self.0 = ptr::null_mut();
        }
    }
}

pub struct GdipFont {
    pub font: *mut c_void,
    pub ascent_px: f32,
    pub descent_px: f32,
}

impl GdipFont {
    pub fn new(family: &GdipFontFamily, size_px: f32, style: i32) -> Option<Self> {
        let mut f: *mut c_void = ptr::null_mut();
        let st = unsafe { GdipCreateFont(family.0, size_px, style, UNIT_PIXEL, &mut f) };
        if st != 0 || f.is_null() {
            return None;
        }
        let (em, asc, desc) = family.metrics(style);
        Some(Self {
            font: f,
            ascent_px: size_px * asc / em,
            descent_px: size_px * desc / em,
        })
    }
}

impl Drop for GdipFont {
    fn drop(&mut self) {
        if !self.font.is_null() {
            unsafe {
                GdipDeleteFont(self.font);
            }
            self.font = ptr::null_mut();
        }
    }
}

pub struct GdipStringFormat(pub *mut c_void);

impl GdipStringFormat {
    pub fn typographic_nowrap() -> Option<Self> {
        unsafe {
            let mut generic: *mut c_void = ptr::null_mut();
            if GdipStringFormatGetGenericTypographic(&mut generic) != 0 || generic.is_null() {
                return None;
            }
            let mut cloned: *mut c_void = ptr::null_mut();
            let st = GdipCloneStringFormat(generic, &mut cloned);
            GdipDeleteStringFormat(generic);
            if st != 0 || cloned.is_null() {
                return None;
            }
            let mut flags = 0i32;
            GdipGetStringFormatFlags(cloned, &mut flags);
            flags |= STRING_FORMAT_FLAGS_NO_WRAP | STRING_FORMAT_FLAGS_MEASURE_TRAILING_SPACES;
            GdipSetStringFormatFlags(cloned, flags);
            Some(Self(cloned))
        }
    }
}

impl Drop for GdipStringFormat {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                GdipDeleteStringFormat(self.0);
            }
            self.0 = ptr::null_mut();
        }
    }
}

// 32bpp PArgb 影格緩衝（Memory DC + DIBSection + GDI+ Bitmap）
pub struct DibSurface {
    pub dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    pub frame: GdipBitmap,
}

impl DibSurface {
    pub fn new(width: i32, height: i32) -> Option<Self> {
        unsafe {
            let dc = CreateCompatibleDC(ptr::null_mut());
            if dc.is_null() {
                return None;
            }
            let bmi = BITMAPINFO {
                bmi_header: BITMAPINFOHEADER {
                    bi_size: std::mem::size_of::<BITMAPINFOHEADER>() as DWORD,
                    bi_width: width,
                    bi_height: -height, // 由上而下
                    bi_planes: 1,
                    bi_bit_count: 32,
                    ..Default::default()
                },
                bmi_colors: [0],
            };
            let mut bits: *mut c_void = ptr::null_mut();
            let dib = CreateDIBSection(dc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0);
            if dib.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, dib);
            let mut bmp: *mut c_void = ptr::null_mut();
            let st = GdipCreateBitmapFromScan0(
                width,
                height,
                width * 4,
                PIXEL_FORMAT_32BPP_PARGB,
                bits as *mut BYTE,
                &mut bmp,
            );
            if st != 0 || bmp.is_null() {
                SelectObject(dc, old);
                DeleteObject(dib);
                DeleteDC(dc);
                return None;
            }
            Some(Self {
                dc,
                dib,
                old,
                frame: GdipBitmap(bmp),
            })
        }
    }
}

impl Drop for DibSurface {
    fn drop(&mut self) {
        // 先釋放引用 bits 的 GDI+ Bitmap，再刪除 DIBSection 與 DC
        if !self.frame.0.is_null() {
            unsafe {
                GdipDisposeImage(self.frame.0);
            }
            self.frame.0 = ptr::null_mut();
        }
        if !self.dc.is_null() {
            unsafe {
                SelectObject(self.dc, self.old);
                DeleteObject(self.dib);
                DeleteDC(self.dc);
            }
            self.dc = ptr::null_mut();
            self.dib = ptr::null_mut();
            self.old = ptr::null_mut();
        }
    }
}
