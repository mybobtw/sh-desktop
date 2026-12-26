# DesktopIcons_x64

以 **Rust（原生 64 位元 Win32 + GDI+，零外部相依）** 撰寫的 Windows 桌面與外觀設定工具，同時提供全自繪 GUI、CLI、自動化排程、系統匣常駐與開機自動啟動：

- 桌面圖示：電腦、使用者的文件、網路、資源回收筒、控制台。
- 檔案副檔名顯示。
- Windows 11 經典右鍵選單。
- 桌面捷徑：顯示桌面、網路和共用中心、裝置和印表機、列印管理、檔案總管、命令提示字元（使用原生 COM `IShellLinkW` 建立，可選目前使用者或所有使用者桌面）。
- Windows 11 工作列：圖示對齊、合併按鈕、較小圖示、工作檢視、繼續。
- 檔案總管：磁碟機代號位置（所有支援的 Windows 版本）。
- 自動化排程與系統整合：支援「每日」或「每週」指定時間自動套用設定、排程啟用時關閉視窗縮小至系統匣待命、支援隨 Windows 開機自動啟動並隱藏至系統匣。

異動紀錄見 [docs/CHANGELOG.md](docs/CHANGELOG.md)，專案資料與完整 UI/UX 提示詞紀錄見 [docs/PROMPTS.md](docs/PROMPTS.md)，安全性與木馬稽核／簽章／SHA-256 紀錄見 [docs/SECURITY_AUDIT.md](docs/SECURITY_AUDIT.md)。

## GUI

不帶參數直接執行 `DesktopIcons_x64.exe`（或帶 `--tray` 直接隱藏於系統匣待命）。

- 全自繪無邊框分層視窗（`WS_EX_LAYERED` + `UpdateLayeredWindow`），採用圓角卡片與 14px 全域字型（中文 `Microsoft JhengHei UI`、數字與時間等寬 `Cascadia Mono` / `Consolas`）。
- **佈景主題即時切換**：介面右上角工具列提供「佈景主題」下拉選單，預設套用「**清爽辦公（淺）**」（主背景 `#F4F6F9`、卡片 `#FFFFFF`、邊框 `#CBD5E1`、主文字 `#1E293B`、輔助文字 `#475569`、主強調色 `#2563EB`），並內建「深海琥珀（深）」「柔霧護眼（淺）」「極夜石板（深）」共 4 種耐看配色，切換立即生效無須重啟。
- 完整支援 **Per-Monitor V2 動態 DPI 縮放**，跨螢幕或調整縮放比時自動重建繪圖資源並重排重繪。
- 拖曳標題列空白處可移動視窗，右上角提供佈景主題選單、最小化與關閉按鈕，頂端左側即時顯示目前時間。

| 按鍵 | 動作 |
| --- | --- |
| `Tab`、`Shift+Tab` | 移動焦點（頁籤、內容、按鈕） |
| `Ctrl+Tab` | 切換到下一個頁籤 |
| `←`、`→` | 焦點在頁籤上時切換頁籤 |
| `Space`、`Enter` | 執行焦點所在的控制項 |
| `↑`、`↓` | 焦點在下拉選單上時變更選項 |
| `Alt+↓`、`F4` | 展開下拉選單 |
| 選單展開時 `↑`、`↓`、`Home`、`End` | 移動反白；`Enter`、`Space` 選取，`Esc` 取消，`Tab` 選取並移到下一個控制項 |
| `Esc` | 關閉視窗（排程啟用時改為縮小至系統匣） |

| 頁籤 | 色彩 | 內容 |
| --- | --- | --- |
| 桌面圖示 | 暖琥珀黃 | 5 個桌面圖示、副檔名、經典右鍵選單（勾選 = 啟用／顯示） |
| 桌面捷徑 | 青藍色 | 6 個桌面捷徑；頂端可選「目前使用者」或「所有使用者」 |
| 工作列/總管 | 淡紫色 | 6 個工作列下拉選單（僅 Windows 11），以及「磁碟機代號位置」下拉選單 |
| 排程／系統 | 翠綠色 | 啟用每日／每週指定時間自動套用、開機自動啟動、立即執行測試與狀態摘要 |
| 版權 | 玫瑰粉 | 使用說明、可點擊推廣／專案網址、`MIT License` 授權、**即時檔案資訊／數位簽章狀態／完整 SHA-256（含一鍵複製按鈕）**與可滑鼠拖曳捲動之完整條款 |

### 排程、系統匣、開機自動啟動與 XML 設定檔

- **統一 XML 設定檔（與執行檔同目錄）**：所有應用程式自身設定（佈景主題、桌面捷徑範圍、排程頻率／星期／時間、開機自動啟動旗標、上次執行紀錄，以及所有桌面／捷徑／工作列設定快照）皆統一儲存於與 `DesktopIcons_x64.exe` 同一目錄的 `DesktopIcons_x64.xml`（下次啟動自動套用）。
- 在「排程／系統」頁籤勾選「啟用排程自動套用」後，可設定「每日」或「每週（星期日～星期六）」與指定時間（`HH:MM`）。
- 按下「套用」或「確定」時，會將目前勾選與下拉選項同步儲存為排程快照至 `DesktopIcons_x64.xml`；到達指定時間將自動於背景靜默套用，不干擾前景作業。
- **系統匣駐留**：排程啟用時，關閉視窗將自動縮小至系統匣待命；點擊系統匣圖示可重新顯示視窗，右鍵選單提供「顯示視窗」「立即套用排程設定」「結束程式」。
- **開機自動啟動**：勾選後寫入 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`（`DesktopIcons_x64` = `"<exe>" --tray`），開機登入後直接隱藏至系統匣待命。

### 單一執行個體

同一登入工作階段內以具名 Mutex `Local\DesktopIcons_x64` 限制只能同時執行一個（GUI 與 CLI 共用）；`--help`、`-h`、`-?`、`/?`、`--version`、`-v` 不受限。

- 重複開啟 GUI：彈出「程式已在執行中，請勿重複開啟。」，確定後會喚醒原視窗（即使原視窗正隱藏於系統匣中）並結束新程序。
- 已有執行中程序時執行其他 CLI 指令：stderr 輸出 `Another instance of DesktopIcons_x64 is already running. Close it and try again.`，exit code 4。

## CLI

```
DesktopIcons_x64.exe [options]
```

### 參數

| 參數 | 說明 |
| --- | --- |
| （無參數） | 開啟 GUI |
| `--tray` | 直接於系統匣背景待命啟動（供開機自動啟動使用） |
| `--status`、`-s` | 顯示所有項目目前狀態與排程摘要。單獨使用，或與其他參數同時使用 |
| `--show <items>` | 顯示／啟用指定項目（逗號分隔，見「項目」） |
| `--hide <items>` | 隱藏／停用指定項目（逗號分隔） |
| `--set <name=value,...>` | 設定下拉式選項（逗號分隔，見「工作列選項」與「檔案總管選項」） |
| `--scope <user\|all>` | 桌面捷徑的範圍：`user` 目前使用者（預設）、`all` 所有使用者（`C:\Users\Public\Desktop`，需系統管理員） |
| `--version`、`-v` | 顯示版本、檔案資訊、數位簽章狀態與即時 SHA-256 |
| `--info`、`-i` | 同上，顯示詳細檔案資訊、數位簽章狀態、授權與即時 SHA-256 |
| `--quiet`、`-q` | 變更後不顯示提示（錯誤訊息與 `--status` 輸出不受影響） |
| `--help`、`-h`、`-?`、`/?` | 顯示用法 |

規則：

- 參數與值不分大小寫，參數順序不限。
- 所有參數先完整解析、驗證，才開始寫入；任一值不合法則整行不執行（exit code 1）。
- 未指定任何變更參數時（例如只輸入 `-q`），等同 `--status`。
- 帶有 `--show`、`--hide`、`--set` 時不會自動列出狀態；需要列出請加上 `-s`。
- 本系統不適用的項目會略過並於 stderr 提示，其餘項目照常處理。

### 項目（`--show` / `--hide`）

| 名稱 | 對應 | 說明 |
| --- | --- | --- |
| `computer` | 電腦 桌面圖示 | `HideDesktopIcons\NewStartPanel`，0 顯示、1 隱藏 |
| `docs` | 使用者的文件 桌面圖示 | 同上 |
| `network` | 網路 桌面圖示 | 同上 |
| `recycle` | 資源回收筒 桌面圖示 | 同上（Windows 預設顯示） |
| `control` | 控制台 桌面圖示 | 同上 |
| `ext` | 檔案副檔名 | `Explorer\Advanced\HideFileExt`，0 顯示、1 隱藏 |
| `classicmenu` | Win11 經典右鍵選單 | `HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32`（僅 Windows 11） |
| `showdesktop` | 桌面捷徑：顯示桌面 | `explorer.exe shell:::{3080F90D-D7AD-11D9-BD98-0000947B0257}` |
| `netcenter` | 桌面捷徑：網路和共用中心 | `control.exe /name Microsoft.NetworkAndSharingCenter` |
| `devices` | 桌面捷徑：裝置和印表機 | `control.exe printers` |
| `printmgmt` | 桌面捷徑：列印管理 | `printmanagement.msc`（系統需已安裝） |
| `explorer` | 桌面捷徑：檔案總管 | `explorer.exe` |
| `cmd` | 桌面捷徑：命令提示字元 | `cmd.exe` |
| `all` | 以上全部 | 包含 `ext` 與 `classicmenu` |

### 工作列選項（`--set`，僅 Windows 11）

| 名稱 | 可用值 | 對應設定 | 登錄值（`HKCU\...\Explorer\Advanced`） |
| --- | --- | --- | --- |
| `align` | `left`、`center` | 工作列圖示對齊 | `TaskbarAl`：0 靠左、1 置中 |
| `combine` | `always`、`full`、`never` | 合併工作列按鈕並隱藏標籤 | `TaskbarGlomLevel`：0 一律、1 已滿時、2 永不 |
| `combine-other` | `always`、`full`、`never` | 合併其他工作列上的標籤 | `MMTaskbarGlomLevel`：同上 |
| `small-icons` | `always`、`full`、`never` | 顯示較小的應用程式圖示 | `IconSizePreference`：0 一律、2 已滿時、1 永不 |
| `task-view` | `on`、`off` | 工作檢視 | `ShowTaskViewButton`：1 開、0 關 |
| `resume` | `on`、`off` | 繼續 | `IsEnabled`：1 開、0 關 |

### 檔案總管選項（`--set`，所有支援的 Windows 版本）

| 名稱 | 可用值 | 對應設定 | 登錄值（`Explorer\ShowDriveLettersFirst`） |
| --- | --- | --- | --- |
| `drive-letters` | `after`、`before`、`network-first`、`hidden` | 磁碟機代號位置 | 0 標籤之後、4 標籤之前、1 僅網路磁碟機在前、2 不顯示 |

### Exit Code

| exit code | 意義 |
| --- | --- |
| 0 | 成功 |
| 1 | 參數錯誤（未知項目、值不合法、缺少參數值） |
| 2 | 環境檢查失敗（見「系統需求」） |
| 3 | 寫入所有使用者桌面被拒或系統寫入失敗（`--scope all` 需系統管理員） |
| 4 | 已有另一個執行個體（不做任何變更） |

### 使用範例

```bat
REM 查看目前狀態
DesktopIcons_x64.exe --status

REM 顯示電腦與控制台圖示
DesktopIcons_x64.exe --show computer,control

REM 在目前使用者桌面建立命令提示字元與檔案總管捷徑
DesktopIcons_x64.exe --show cmd,explorer

REM 在所有使用者桌面建立捷徑（需系統管理員）
DesktopIcons_x64.exe --scope all --show devices,cmd

REM 工作列：靠左、永不合併；檔案總管：磁碟機代號在前
DesktopIcons_x64.exe --set align=left,combine=never,drive-letters=before -q -s
```

## 系統需求

- Windows 10 1607 以上、Windows 11，或 Windows Server 2016、2019、2022、2025（需桌面體驗環境，不支援 Server Core）。
- 64 位元（x64）。
- **免安裝 .NET Framework 與 VC++ Redistributable**：採用靜態 CRT 連結，僅相依 Windows 系統內建 DLL。
- 啟動時自動檢查：作業系統版本、64 位元架構、非 Server Core、`gdiplus.dll` 可用性、`HKCU` 可寫入；任一不符即彈出提示視窗附修復指令（CLI 回傳 exit code 2）。

## 檔案資訊、簽章狀態與 SHA-256

| 項目 | 內容 |
| --- | --- |
| 執行檔 | `build\DesktopIcons_x64.exe`（PE x64，靜態 CRT） |
| 檔案版本／產品版本 | `20261226_223025`（`YYYYMMDD_HHMMSS`，每次建置自動更新） |
| 檔案大小 | `483,144 bytes`（約 `471.8 KB`） |
| 數位簽章 | 已簽章（Authenticode SHA-256，自簽憑證 `CN=DesktopIcons_x64 (self-signed)` + DigiCert RFC 3161 時間戳記；憑證僅存本機憑證庫，絕不上傳公開網路） |
| SHA-256 | `cab3fe8628e0e0a2fdabc6a65d2c540f4a9838a88ef1f3d1ead306010074ef7d` |
| 安全稽核 | 經靜態安全與木馬行為稽核確認無任何木馬、後門或異常網路連線（詳見 [docs/SECURITY_AUDIT.md](docs/SECURITY_AUDIT.md)） |

驗證雜湊值：

```bat
certutil -hashfile DesktopIcons_x64.exe SHA256
```

## 目錄結構與建置

- `src\`：所有 Rust 應用程式原始碼。
- `docs\`：所有專案 `.md` 文件（除根目錄必要之 `README.md` 與 `LICENSE`）。
- `build\`：編譯產出執行檔 `DesktopIcons_x64.exe`、校驗檔 `DesktopIcons_x64.exe.sha256` 與執行期同目錄設定檔 `DesktopIcons_x64.xml`。

需具備 Rust 工具鏈（`x86_64-pc-windows-msvc`）與 Visual Studio Build Tools（含 Windows SDK `rc.exe`）：

```bat
build.cmd
```

若本機 Windows 憑證庫已有程式碼簽章憑證，可透過環境變數指定指紋於本機自動簽章（不儲存任何憑證檔於專案中）：

```bat
set CODESIGN_THUMBPRINT=<YOUR_CERT_SHA1_THUMBPRINT>
build.cmd
```

建置產出：`build\DesktopIcons_x64.exe` 與 `build\DesktopIcons_x64.exe.sha256`。

## 授權

本專案採用 [MIT License](LICENSE) 授權。
