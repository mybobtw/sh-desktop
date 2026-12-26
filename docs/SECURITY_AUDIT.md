# 安全性稽核、檔案資訊、簽章資訊與 SHA-256 紀錄

稽核日期：2026-12-26

---

## 一、 最新發佈檔案資訊與 SHA-256

| 欄位 | 內容 |
| --- | --- |
| 檔案名稱 | `DesktopIcons_x64.exe`（位於 `build\`） |
| 檔案描述（`FileDescription`） | Windows 桌面圖示、捷徑、工作列與排程設定工具 |
| 檔案版本（`FileVersion`） | `20261226_223025` |
| 產品版本（`ProductVersion`） | `20261226_223025` |
| 原始檔名（`OriginalFilename`） | `DesktopIcons_x64.exe` |
| 目標架構 | Windows x64（PE32+，`Machine: 0x8664`） |
| 檔案大小 | `483,144 bytes`（約 `471.8 KB`） |
| 編譯方式 | Rust（`x86_64-pc-windows-msvc`）、靜態 CRT（`+crt-static`）、零第三方 crate |
| 授權 | `MIT License`（`Copyright (c) 2026 mybobtw`） |
| **SHA-256** | `cab3fe8628e0e0a2fdabc6a65d2c540f4a9838a88ef1f3d1ead306010074ef7d` |
| 校驗檔案 | `build\DesktopIcons_x64.exe.sha256` |

### 雜湊值驗證指令（Windows）

```bat
certutil -hashfile DesktopIcons_x64.exe SHA256
```

比對輸出是否完全相符：`cab3fe8628e0e0a2fdabc6a65d2c540f4a9838a88ef1f3d1ead306010074ef7d`（不分大小寫）；亦可直接執行 `DesktopIcons_x64.exe --info` 或於 GUI「版權」頁籤查看即時計算結果。

---

## 二、 數位簽章資訊與憑證安全規範

### 目前簽章狀態

| 項目 | 狀態 |
| --- | --- |
| Authenticode 狀態 | 已簽章（自簽程式碼簽章，SHA-256） |
| 簽章者主體（Signer） | `CN=DesktopIcons_x64 (self-signed)`（RSA 2048，僅存於本機 `CurrentUser\My`） |
| 時間戳記伺服器（Timestamp） | `CN=DigiCert SHA256 RSA4096 Timestamp Responder 2026 1, O="DigiCert, Inc.", C=US`（RFC 3161 SHA-256） |
| 簽章檢核指令 | `DesktopIcons_x64.exe --info` 或 `signtool.exe verify /pa DesktopIcons_x64.exe` |

### 憑證與機敏資料零外洩原則

- **嚴禁將任何憑證、私鑰或機敏檔案存放於專案資料夾，或上傳至 GitHub 及任何公開網路**。
- `.gitignore` 已強制忽略所有憑證、金鑰與機敏檔案格式：`*.pfx`、`*.p12`、`*.cer`、`*.crt`、`*.der`、`*.pem`、`*.key`、`*.pvk`、`*.spc`、`*.snk`、`*.jks`、`*.keystore`、`.env`、`.env.*`、`*secret*`、`*credential*`、`*.token` 與執行期設定檔 `DesktopIcons_x64.xml`。
- 若日後需於本機進行 Authenticode 簽章，請將程式碼簽章憑證匯入本機 Windows 憑證庫（`CurrentUser\My`），並透過環境變數指定憑證指紋（不寫入檔案）：

```bat
set CODESIGN_THUMBPRINT=<YOUR_CERT_SHA1_THUMBPRINT>
build.cmd
```

`build.cmd` 偵測到 `CODESIGN_THUMBPRINT` 時會自動呼叫 Windows SDK `signtool.exe`（SHA-256 + RFC 3161 時間戳記）簽章並重新計算 `.sha256`。

---

## 三、 木馬行為靜態安全稽核報告

已針對所有原始碼檔案（`src\*.rs`、`build.rs`、`build.cmd`、`Cargo.toml`、`app.manifest`）進行逐項靜態安全稽核，結論：**未發現任何木馬、後門、網路回連、側錄竊資或隱蔽持久化行為**。

### 1. 網路與外部連線檢查：**通過（零背景網路行為）**
- 專案未連結任何網路系統庫（無 `ws2_32.dll`、`winhttp.dll`、`wininet.dll`、`urlmon.dll`），程式執行期間**不會建立任何網路連線、DNS 查詢、遠端下載或資料回傳**。
- 原始碼中僅有兩筆明文公開網址（`src/gui.rs`）：`https://web.ija.one` 與 `https://github.com/mybobtw`，僅顯示於「版權」頁籤，並僅在使用者親自點擊超連結時透過 `ShellExecuteW("open", url)` 交由系統預設瀏覽器開啟。

### 2. 惡意技術指標檢查：**通過（0 命中）**
- **行程／DLL 注入**：無 `CreateRemoteThread`、`VirtualAllocEx`、`WriteProcessMemory`、`OpenProcess`、`NtCreateThreadEx`。
- **鍵盤／螢幕／剪貼簿側錄**：無全域鉤子（`SetWindowsHookEx`）、無背景按鍵監聽（`GetAsyncKeyState`）、無剪貼簿竊取或螢幕擷取。
- **動態載入 DLL（`LoadLibraryW`）**：
  - `src/env.rs`：啟動環境檢查載入系統內建 `gdiplus.dll` 驗證存在性，隨即 `FreeLibrary` 釋放。
  - `src/fileinfo.rs`：離線載入系統內建 `wintrust.dll`（`WinVerifyTrust`，明確設定 `WTD_REVOCATION_CHECK_NONE | WTD_CACHE_ONLY_URL_RETRIEVAL` 確保**絕不觸發網路連線**）與 `crypt32.dll`（僅讀取簽章者名稱），查詢後立即完整釋放所有 Handle 與 DLL。
- **COM 物件呼叫（`CoCreateInstance`）**：僅 `src/win32.rs` 具現化標準 `CLSID_SHELL_LINK`（`IShellLinkW` + `IPersistFile`），僅用於在使用者指定時於桌面建立 `.lnk` 捷徑，操作完成即以 RAII 釋放。

### 3. 子行程執行檢查：**通過（完全受控且需使用者確認）**
- **執行期**：僅 `src/settings.rs`（`restart_explorer()`）會執行 `cmd.exe /c taskkill /f /im explorer.exe & start explorer.exe`，且**必須由使用者在變更經典右鍵選單／工作列／磁碟機代號後，於彈出的確認視窗明確點擊「是」才會執行**；CLI 模式與排程背景模式皆**不會**自動執行。
- **編譯期**：僅 `build.rs` 呼叫本機 Windows SDK `rc.exe` 編譯資源檔。

### 4. 登錄檔與檔案系統存取白名單：**通過（最小權限原則）**
- **權限層級**：`app.manifest` 宣告 `requestedExecutionLevel level="asInvoker"`，預設以一般標準使用者權限運作，不嘗試提權或繞過 UAC。
- **登錄檔寫入路徑（全數限於 `HKCU`）**：
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel`（桌面圖示）
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced`（副檔名與 Win11 工作列選項）
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer`（`ShowDriveLettersFirst` 磁碟機代號位置）
  - `HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}`（Win11 經典右鍵選單）
  - `HKCU\Software\Microsoft\Windows\CurrentVersion\Run\DesktopIcons_x64`（**僅在使用者明確勾選「隨 Windows 開機自動啟動」並套用時寫入，取消勾選即刪除**）
- **檔案系統讀寫範圍**：
  - 使用者桌面或公用桌面之指定 6 項 `.lnk` 捷徑檔（僅依使用者指令建立或刪除）。
  - 執行檔同目錄設定檔 `DesktopIcons_x64.xml`（純明文 UTF-8 XML，儲存主題、排程與快照）。

### 5. DLL 相依性與供應鏈檢查：**通過（零外部套件）**
- `Cargo.toml` 無任何第三方依賴 crate，無供應鏈投毒風險。
- `dumpbin /dependents build\DesktopIcons_x64.exe` 僅相依 10 個 Windows 系統原生 DLL：`KERNEL32.dll`、`USER32.dll`、`GDI32.dll`、`ADVAPI32.dll`、`SHELL32.dll`、`ole32.dll`、`SHLWAPI.dll`、`gdiplus.dll`、`ntdll.dll`、`api-ms-win-core-synch-l1-2-0.dll`。

> **防毒軟體啟發式提醒說明**：因目前執行檔尚未附帶商業 CA 數位簽章，且具備選用之開機自動啟動（`HKCU\...\Run`）與重啟 `explorer.exe` 功能，少數防毒引擎或 Windows SmartScreen 可能出現「未知發行者」提示；可比對本文件與 GitHub Release 的 `SHA-256` 雜湊值，或自行由公開原始碼透過 `build.cmd` 重現編譯驗證。

---

## 四、 專案目錄結構規範

| 目錄／路徑 | 用途 |
| --- | --- |
| `src\` | 所有 Rust 應用程式原始碼（11 支 `.rs` 模組） |
| `docs\` | 所有專案說明、異動、提示詞與安全稽核 `.md` 文件（根目錄僅保留必要之 `README.md` 與 `LICENSE`） |
| `build\` | 編譯產出執行檔 `DesktopIcons_x64.exe`、校驗檔 `DesktopIcons_x64.exe.sha256`（以及執行時同目錄產生之 `DesktopIcons_x64.xml`） |
