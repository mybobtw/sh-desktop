// 執行檔自身資訊、即時 SHA-256 計算（純 Rust FIPS 180-4）與離線 Authenticode 數位簽章查詢。
// 注意：WinVerifyTrust 明確設定 WTD_REVOCATION_CHECK_NONE 與 WTD_CACHE_ONLY_URL_RETRIEVAL，
// 確保本程式在檢查簽章時絕不發起任何背景網路連線。

use crate::cli::BUILD_VERSION;
use crate::win32::*;
use std::ffi::c_void;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::ptr;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SignatureState {
    Valid,
    Untrusted,
    NotSigned,
    Invalid,
    Unknown,
}

#[derive(Clone)]
pub struct SelfFileInfo {
    pub file_name: String,
    pub version: &'static str,
    pub arch: &'static str,
    pub size_bytes: u64,
    pub sha256: String,
    pub sig_state: SignatureState,
    pub sig_label_zh: String,
    pub sig_label_en: String,
    pub signer: Option<String>,
}

impl SelfFileInfo {
    pub fn inspect_current_exe() -> Self {
        let exe_path = std::env::current_exe().ok();
        let file_name = exe_path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("DesktopIcons_x64.exe")
            .to_string();

        let size_bytes = exe_path
            .as_ref()
            .and_then(|p| std::fs::metadata(p).ok())
            .map(|m| m.len())
            .unwrap_or(0);

        let sha256 = exe_path
            .as_deref()
            .and_then(compute_file_sha256)
            .unwrap_or_else(|| "unavailable".to_string());

        let (sig_state, sig_label_zh, sig_label_en, signer) = exe_path
            .as_deref()
            .map(inspect_authenticode)
            .unwrap_or_else(|| {
                (
                    SignatureState::Unknown,
                    "無法讀取執行檔路徑".to_string(),
                    "Unknown".to_string(),
                    None,
                )
            });

        Self {
            file_name,
            version: BUILD_VERSION,
            arch: if cfg!(target_pointer_width = "64") { "x64" } else { "x86" },
            size_bytes,
            sha256,
            sig_state,
            sig_label_zh,
            sig_label_en,
            signer,
        }
    }

    pub fn size_display(&self) -> String {
        let kb = self.size_bytes as f64 / 1024.0;
        format!("{kb:.1} KB, {} bytes", self.size_bytes)
    }

    pub fn summary_line_zh(&self) -> String {
        format!(
            "{}｜版本 {}｜{}｜{:.1} KB",
            self.file_name,
            self.version,
            self.arch,
            self.size_bytes as f64 / 1024.0
        )
    }

    pub fn sig_display_zh(&self) -> String {
        match &self.signer {
            Some(s) if !s.is_empty() => format!("{}｜簽章者：{}", self.sig_label_zh, s),
            _ => self.sig_label_zh.clone(),
        }
    }

    pub fn sig_display_en(&self) -> String {
        match &self.signer {
            Some(s) if !s.is_empty() => format!("{} (Signer: {})", self.sig_label_en, s),
            _ => self.sig_label_en.clone(),
        }
    }
}

// ---- 純 Rust SHA-256（FIPS 180-4，零外部相依） ----

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

struct Sha256 {
    state: [u32; 8],
    total_len: u64,
    buf: [u8; 64],
    buf_len: usize,
}

impl Sha256 {
    fn new() -> Self {
        Self {
            state: [
                0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
                0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
            ],
            total_len: 0,
            buf: [0; 64],
            buf_len: 0,
        }
    }

    fn compress(state: &mut [u32; 8], block: &[u8; 64]) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut h] = *state;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = h
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);

            h = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }

        state[0] = state[0].wrapping_add(a);
        state[1] = state[1].wrapping_add(b);
        state[2] = state[2].wrapping_add(c);
        state[3] = state[3].wrapping_add(d);
        state[4] = state[4].wrapping_add(e);
        state[5] = state[5].wrapping_add(f);
        state[6] = state[6].wrapping_add(g);
        state[7] = state[7].wrapping_add(h);
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total_len = self.total_len.wrapping_add(data.len() as u64);
        if self.buf_len > 0 {
            let take = (64 - self.buf_len).min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                Self::compress(&mut self.state, &block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let mut block = [0u8; 64];
            block.copy_from_slice(&data[..64]);
            Self::compress(&mut self.state, &block);
            data = &data[64..];
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    fn finalize_hex(mut self) -> String {
        let bit_len = self.total_len.wrapping_mul(8);
        self.buf[self.buf_len] = 0x80;
        self.buf_len += 1;
        if self.buf_len > 56 {
            self.buf[self.buf_len..64].fill(0);
            let block = self.buf;
            Self::compress(&mut self.state, &block);
            self.buf_len = 0;
        }
        self.buf[self.buf_len..56].fill(0);
        self.buf[56..64].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buf;
        Self::compress(&mut self.state, &block);

        let mut out = String::with_capacity(64);
        for word in self.state {
            use std::fmt::Write;
            let _ = write!(&mut out, "{word:08x}");
        }
        out
    }
}

#[cfg(test)]
pub fn sha256_bytes(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    hasher.finalize_hex()
}

pub fn compute_file_sha256(path: &Path) -> Option<String> {
    let mut f = File::open(path).ok()?;
    let mut hasher = Sha256::new();
    let mut chunk = [0u8; 32768];
    loop {
        let n = f.read(&mut chunk).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&chunk[..n]);
    }
    Some(hasher.finalize_hex())
}

// ---- 離線 Authenticode 簽章檢查（動態載入 wintrust.dll / crypt32.dll） ----

const WTD_UI_NONE: DWORD = 2;
const WTD_REVOKE_NONE: DWORD = 0;
const WTD_CHOICE_FILE: DWORD = 1;
const WTD_STATEACTION_VERIFY: DWORD = 1;
const WTD_STATEACTION_CLOSE: DWORD = 2;
const WTD_REVOCATION_CHECK_NONE: DWORD = 0x0000_0010;
const WTD_CACHE_ONLY_URL_RETRIEVAL: DWORD = 0x0000_1000;

const WINTRUST_ACTION_GENERIC_VERIFY_V2: GUID = GUID {
    data1: 0x00AA_C56B,
    data2: 0xCD44,
    data3: 0x11D0,
    data4: [0x8C, 0xC2, 0x00, 0xC0, 0x4F, 0xC2, 0x95, 0xEE],
};

#[repr(C)]
struct WINTRUST_FILE_INFO {
    cb_struct: DWORD,
    pcwsz_file_path: *const u16,
    h_file: HANDLE,
    pg_known_subject: *const GUID,
}

#[repr(C)]
struct WINTRUST_DATA {
    cb_struct: DWORD,
    p_policy_callback_data: *mut c_void,
    p_sip_client_data: *mut c_void,
    dw_ui_choice: DWORD,
    fdw_revocation_checks: DWORD,
    dw_union_choice: DWORD,
    p_file: *mut WINTRUST_FILE_INFO,
    dw_state_action: DWORD,
    h_wvt_state_data: HANDLE,
    pwsz_url_reference: *const u16,
    dw_prov_flags: DWORD,
    dw_ui_context: DWORD,
    p_signature_settings: *mut c_void,
}

fn inspect_authenticode(path: &Path) -> (SignatureState, String, String, Option<String>) {
    let path_str = path.to_string_lossy();
    let wpath = to_wide(&path_str);

    unsafe {
        let wt_mod = LoadLibraryW(to_wide("wintrust.dll").as_ptr());
        if wt_mod.is_null() {
            return (
                SignatureState::Unknown,
                "無法載入 wintrust.dll".to_string(),
                "Unknown (wintrust.dll unavailable)".to_string(),
                None,
            );
        }
        let proc = GetProcAddress(wt_mod, b"WinVerifyTrust\0".as_ptr());
        if proc.is_null() {
            FreeLibrary(wt_mod);
            return (
                SignatureState::Unknown,
                "無法查詢簽章狀態".to_string(),
                "Unknown".to_string(),
                None,
            );
        }
        let win_verify_trust: unsafe extern "system" fn(
            HWND,
            *mut GUID,
            *mut c_void,
        ) -> LONG = std::mem::transmute(proc);

        let mut file_info = WINTRUST_FILE_INFO {
            cb_struct: std::mem::size_of::<WINTRUST_FILE_INFO>() as DWORD,
            pcwsz_file_path: wpath.as_ptr(),
            h_file: ptr::null_mut(),
            pg_known_subject: ptr::null(),
        };
        let mut data = WINTRUST_DATA {
            cb_struct: std::mem::size_of::<WINTRUST_DATA>() as DWORD,
            p_policy_callback_data: ptr::null_mut(),
            p_sip_client_data: ptr::null_mut(),
            dw_ui_choice: WTD_UI_NONE,
            fdw_revocation_checks: WTD_REVOKE_NONE,
            dw_union_choice: WTD_CHOICE_FILE,
            p_file: &mut file_info,
            dw_state_action: WTD_STATEACTION_VERIFY,
            h_wvt_state_data: ptr::null_mut(),
            pwsz_url_reference: ptr::null(),
            dw_prov_flags: WTD_REVOCATION_CHECK_NONE | WTD_CACHE_ONLY_URL_RETRIEVAL,
            dw_ui_context: 0,
            p_signature_settings: ptr::null_mut(),
        };
        let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        let status = win_verify_trust(
            usize::MAX as HWND, // INVALID_HANDLE_VALUE
            &mut action,
            &mut data as *mut WINTRUST_DATA as *mut c_void,
        ) as u32;

        // 釋放 WinVerifyTrust 內部狀態資源
        data.dw_state_action = WTD_STATEACTION_CLOSE;
        let _ = win_verify_trust(
            usize::MAX as HWND,
            &mut action,
            &mut data as *mut WINTRUST_DATA as *mut c_void,
        );
        FreeLibrary(wt_mod);

        const TRUST_E_NOSIGNATURE: u32 = 0x800B_0100;
        const TRUST_E_SUBJECT_NOT_TRUSTED: u32 = 0x800B_0004;
        const CERT_E_UNTRUSTEDROOT: u32 = 0x800B_0109;
        const CERT_E_CHAINING: u32 = 0x800B_010A;
        const TRUST_E_BAD_DIGEST: u32 = 0x8009_6010;
        const TRUST_E_EXPLICIT_DISTRUST: u32 = 0x800B_0111;

        let signer = if status != TRUST_E_NOSIGNATURE {
            extract_signer_name(&wpath)
        } else {
            None
        };

        match status {
            0 => (
                SignatureState::Valid,
                "已簽章（有效受信任）".to_string(),
                "Valid".to_string(),
                signer,
            ),
            TRUST_E_NOSIGNATURE => (
                SignatureState::NotSigned,
                "未簽章（NotSigned）".to_string(),
                "NotSigned".to_string(),
                None,
            ),
            CERT_E_UNTRUSTEDROOT | CERT_E_CHAINING | TRUST_E_SUBJECT_NOT_TRUSTED => (
                SignatureState::Untrusted,
                "已簽章（自簽／未受信任根憑證）".to_string(),
                "Signed (UntrustedRoot)".to_string(),
                signer,
            ),
            TRUST_E_BAD_DIGEST | TRUST_E_EXPLICIT_DISTRUST => (
                SignatureState::Invalid,
                format!("簽章無效（0x{status:08X}）"),
                format!("Invalid (0x{status:08X})"),
                signer,
            ),
            _ => (
                SignatureState::Unknown,
                format!("簽章狀態異常（0x{status:08X}）"),
                format!("Status 0x{status:08X}"),
                signer,
            ),
        }
    }
}

fn extract_signer_name(wpath: &[u16]) -> Option<String> {
    const CERT_QUERY_OBJECT_FILE: DWORD = 1;
    const CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED: DWORD = 1 << 10;
    const CERT_QUERY_FORMAT_FLAG_BINARY: DWORD = 1 << 1;
    const CERT_NAME_SIMPLE_DISPLAY_TYPE: DWORD = 4;

    unsafe {
        let c32 = LoadLibraryW(to_wide("crypt32.dll").as_ptr());
        if c32.is_null() {
            return None;
        }
        let p_query = GetProcAddress(c32, b"CryptQueryObject\0".as_ptr());
        let p_enum = GetProcAddress(c32, b"CertEnumCertificatesInStore\0".as_ptr());
        let p_name = GetProcAddress(c32, b"CertGetNameStringW\0".as_ptr());
        let p_free_ctx = GetProcAddress(c32, b"CertFreeCertificateContext\0".as_ptr());
        let p_close_store = GetProcAddress(c32, b"CertCloseStore\0".as_ptr());
        let p_close_msg = GetProcAddress(c32, b"CryptMsgClose\0".as_ptr());

        if p_query.is_null()
            || p_enum.is_null()
            || p_name.is_null()
            || p_free_ctx.is_null()
            || p_close_store.is_null()
            || p_close_msg.is_null()
        {
            FreeLibrary(c32);
            return None;
        }

        let crypt_query: unsafe extern "system" fn(
            DWORD,
            *const c_void,
            DWORD,
            DWORD,
            DWORD,
            *mut DWORD,
            *mut DWORD,
            *mut DWORD,
            *mut HANDLE,
            *mut HANDLE,
            *mut *const c_void,
        ) -> BOOL = std::mem::transmute(p_query);
        let cert_enum: unsafe extern "system" fn(HANDLE, *const c_void) -> *const c_void =
            std::mem::transmute(p_enum);
        let cert_name: unsafe extern "system" fn(
            *const c_void,
            DWORD,
            DWORD,
            *mut c_void,
            *mut u16,
            DWORD,
        ) -> DWORD = std::mem::transmute(p_name);
        let cert_free: unsafe extern "system" fn(*const c_void) -> BOOL =
            std::mem::transmute(p_free_ctx);
        let close_store: unsafe extern "system" fn(HANDLE, DWORD) -> BOOL =
            std::mem::transmute(p_close_store);
        let close_msg: unsafe extern "system" fn(HANDLE) -> BOOL =
            std::mem::transmute(p_close_msg);

        let mut store: HANDLE = ptr::null_mut();
        let mut msg: HANDLE = ptr::null_mut();
        let ok = crypt_query(
            CERT_QUERY_OBJECT_FILE,
            wpath.as_ptr() as *const c_void,
            CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED,
            CERT_QUERY_FORMAT_FLAG_BINARY,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
            &mut store,
            &mut msg,
            ptr::null_mut(),
        );

        let mut result = None;
        if ok != 0 && !store.is_null() {
            let ctx = cert_enum(store, ptr::null());
            if !ctx.is_null() {
                let mut buf = [0u16; 256];
                let n = cert_name(
                    ctx,
                    CERT_NAME_SIMPLE_DISPLAY_TYPE,
                    0,
                    ptr::null_mut(),
                    buf.as_mut_ptr(),
                    buf.len() as DWORD,
                );
                if n > 1 {
                    let s = String::from_utf16_lossy(&buf[..(n as usize - 1)]);
                    if !s.trim().is_empty() {
                        result = Some(s);
                    }
                }
                cert_free(ctx);
            }
        }
        if !store.is_null() {
            close_store(store, 0);
        }
        if !msg.is_null() {
            close_msg(msg);
        }
        FreeLibrary(c32);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sha256_nist_vectors() {
        assert_eq!(
            sha256_bytes(b""),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert_eq!(
            sha256_bytes(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(
            sha256_bytes(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }
}
