# 異動紀錄

日期：2026-12-17

## 專案

- 新增 `DesktopIcons_x64.csproj`、`Program.cs`：以 C#（`net8.0-windows`、x64、WinForms）改寫原 `桌面顯示_本機-控制台_圖示.cmd`。
- 新增 `.gitignore`、`README.md`，初始化 git 並推送至 GitHub（private）：`mybobtw/sh-desktop`。

## 功能

| 項目 | 說明 |
| --- | --- |
| 桌面圖示設定 | 電腦、使用者的文件、網路、資源回收筒、控制台。寫入 `HKCU\...\Explorer\HideDesktopIcons\NewStartPanel`，`0` 顯示、`1` 隱藏。 |
| 副檔名顯示 | 寫入 `HKCU\...\Explorer\Advanced\HideFileExt`，`0` 顯示、`1` 隱藏。 |
| 狀態判斷 | GUI 狀態標籤顯示「顯示中／已隱藏」，以及「已設定（登錄值存在）／預設未設定」，勾選與目前狀態不同時加「待套用」。 |
| 預設值修正 | 登錄值不存在時，資源回收筒預設為顯示，其餘為隱藏。 |
| CLI | `--status`、`--show <items>`、`--hide <items>`、`--help`（`-h`、`-?`、`/?`）。項目：`computer docs network recycle control ext all`。訊息為英文，每個參數一行。 |
| 圖示與 logo | 依 `user.svg` 重繪為 `user.ico`（16～256px）與 `logo.png`，用於 exe 圖示、視窗圖示、視窗頂端 logo。 |

## UI

- GUI 維持正體中文，字型 14px。
- 標題列、狀態標籤、確定／套用／取消按鈕使用不同色彩。

## 行為修正

- 輸出類型由 `WinExe` 改為 `Exe`，讓 `cmd` 等待 CLI 結束，提示字元才會正常回來。
- 無參數開 GUI 時呼叫 `FreeConsole()` 脫離主控台。

## 已知限制

- 已開啟的資料夾視窗需按 F5 才會反映副檔名變更。
- 雙擊 exe 時主控台視窗可能閃現（未實測）。
- 未實作：排程、系統匣駐留、開機自動啟動、環境檢查、數位簽章。
- AGENTS.md 規定 MSVC；本專案為 C#，使用 .NET SDK 建置。

## 縮小執行檔

- 目標框架由 `net8.0-windows`（自含單檔，約 68 MB）改為 `net462`，執行檔約 46 KB。
- 目標系統皆內建 .NET Framework 4.6.2 以上：Windows 10 1607+、Windows 11、Server 2016、2019、2022、2025。
- 程式碼配合調整：以 `Application.EnableVisualStyles()` 取代 `ApplicationConfiguration.Initialize()`；補 `IsExternalInit`；DPI 改由 `app.manifest` 宣告。
- 不相容：Windows 10 1607 之前的版本。

## 啟動環境檢查

啟動時（GUI 與 CLI 皆然）先檢查，任一項不符即不執行：

| 檢查 | 條件 |
| --- | --- |
| 作業系統版本 | build >= 14393（Windows 10 1607 / Server 2016） |
| 位元 | 64 位元 Windows |
| 桌面環境 | 非 Server Core |
| .NET Framework | Release >= 394802（4.6.2） |
| 登錄權限 | 可寫入 HKCU |

- GUI：跳出錯誤視窗，列出缺少的項目與安裝網址。
- CLI：英文訊息輸出到 stderr，exit code 為 2。
- 限制：若 .NET Framework 完全缺少或低於 4.0，程式在 CLR 載入階段就無法啟動，檢查碼不會執行。

## 桌面捷徑與頁籤

- 新增桌面捷徑項目：顯示桌面、網路和共用中心、裝置和印表機、列印管理、檔案總管、命令提示字元。以 `WScript.Shell` 建立／刪除目前使用者桌面上的 `.lnk`。
- 目標：`powershell.exe`（呼叫 `Shell.Application.ToggleDesktop()`）、`control.exe /name Microsoft.NetworkAndSharingCenter`、`control.exe printers`、`printmanagement.msc`、`explorer.exe`、`cmd.exe`。
- 目標不存在（如未安裝列印管理）時，GUI 該項停用並顯示「此系統未安裝」；CLI 略過並提示。
- GUI 改為兩個頁籤「桌面圖示」「桌面捷徑」，頁籤各用不同色彩；視窗高度 470px。
- `csproj` 加入 `Microsoft.CSharp` 參考（`dynamic` COM 呼叫所需）。
- 已知限制：捷徑圖示多為 `control.exe` 預設圖示；「顯示桌面」捷徑會短暫啟動 PowerShell，實際切換桌面的效果未實測。

## 桌面捷徑：所有使用者與啟用檢查

- 捷徑頁籤新增範圍選項：「目前使用者」（`%USERPROFILE%\Desktop`）、「所有使用者」（`C:\Users\Public\Desktop`）。切換範圍時，勾選與狀態標籤會改為該範圍的實際情況。
- GUI 底部新增摘要列，顯示兩個範圍各自已啟用的捷徑數（N/6），都為 0 時註明「尚未啟用任何捷徑」。
- CLI 新增 `--scope user|all`；`--status` 末行輸出 `shortcuts enabled: user=N/6 all-users=M/6`。
- 寫入所有使用者桌面被拒（`UnauthorizedAccessException`）時，GUI 跳出權限不足視窗，CLI 輸出錯誤、exit code 3。
- 不預先判斷是否為系統管理員，而是直接嘗試寫入並處理失敗：本機測試中 `IsInRole(Administrator)` 與實際寫入權限結果不一致，故以實際寫入結果為準。

## Win11 經典右鍵選單

- 新增項目「經典右鍵選單(Win11)」（CLI 名 `classicmenu`），放在「桌面圖示」頁籤。
- 等同 `reg add "HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32" /f /ve`：啟用時建立該機碼（預設值為空），停用時刪除整個 CLSID 機碼。
- 狀態以機碼是否存在判斷；只在 Windows 11（build >= 22000）可用，其他系統該項停用並顯示「僅 Windows 11 適用」，CLI 顯示 `unavailable`。
- 變更後需重新啟動檔案總管或登出才生效：GUI 套用後詢問是否立即重啟檔案總管；CLI 僅提示，不自動重啟。
- `--show all` 與「全選」現在也包含此項。

## 其他異動（補記）

- 改名：專案與執行檔由 `DesktopIcons` 改為 `DesktopIcons_x64`（`DesktopIcons_x64.csproj`、`DesktopIcons_x64.exe`）。
- 「全選」「取消全選」按鈕：只作用在目前所在頁籤的項目，已停用（不適用）的項目略過。
- 圖示修正：「裝置和印表機」改用 `DeviceCenter.dll,-1`、「網路和共用中心」改用 `netcenter.dll,-1`（取自登錄中這兩個項目註冊的圖示）；圖示檔不存在時退回目標程式預設圖示。
- CLI 說明（`/?`）改為英文，每個參數與項目各一行，並分成「Desktop icon items」「Desktop shortcut items」「Other」三組，附範例。
- 狀態輸出改為英文：`shown|hidden` 加 `configured|default|shortcut|unavailable`。
- 輸出類型為 `Exe`（主控台子系統），GUI 模式啟動時呼叫 `FreeConsole()`。
- 注意：舊名稱的 `DesktopIcons.exe` 不含捷徑功能，不要與新檔混用。
- 發佈：GitHub Release 以時間戳記 `YYYYMMDD_HHMMSS` 為版本號，附 `DesktopIcons_x64.exe`；exe 尚未數位簽章。

## 靜默選項

- 新增 `--quiet`、`-q`：變更後不輸出提示（如「Restart Explorer ...」）。錯誤訊息（stderr）與明確要求的 `--status` 輸出不受影響。

## Windows 11 工作列選項

- GUI 新增「工作列」頁籤（下拉選單）：工作列圖示對齊、合併工作列按鈕並隱藏標籤、合併其他工作列上的標籤、顯示較小的應用程式圖示。
- CLI 新增 `--set align=...,combine=...,combine-other=...,small-icons=...`；`--status` 末段列出四項目前值。
- 登錄值：`TaskbarAl`、`TaskbarGlomLevel`、`MMTaskbarGlomLevel`、`IconSizePreference`（`HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced`）。值不存在時採 Windows 預設（置中、一律合併、較小圖示永不）。
- 僅 Windows 11（build >= 22000）可用；其他系統停用並提示，CLI 略過。
- 寫入後廣播 `WM_SETTINGCHANGE`（`TraySettings`），並提示重新啟動檔案總管；GUI 與經典右鍵選單共用同一個重啟詢問。
- 限制：`IconSizePreference` 的 0（一律）與 2（已滿時）取自網路資料，未在本機驗證；本機驗證過的是 1（永不）與其餘三個值（對照目前設定畫面）。
- 提示訊息統一為 `Restart Explorer (or sign out) for the change to take effect.`

## 文件補充

- `README.md` 重寫：GUI 說明、CLI 全部參數表、項目表、工作列選項表（含登錄值與預設值）、Windows 預設值對照、`--status` 輸出格式、exit code、使用範例與錯誤範例、系統需求。
- 更正舊敘述：變更後不會自動列出狀態（需加 `-s`）；各設定不再一律「不需系統管理員」，寫入所有使用者桌面需要。
- 補述 CLI 規則：參數先整體驗證再寫入，任一值不合法則整行不執行；不適用項目略過並於 stderr 提示。

## 工作列：搜尋、工作檢視、小工具、繼續

- 「工作列」頁籤與 `--set` 新增四項：`search`（隱藏／僅搜尋圖示／搜尋方塊／搜尋圖示和標籤）、`task-view`、`widgets`、`resume`（皆 `on|off`）。頁籤列高改為 36px，頁籤高度與視窗高度加大（視窗 550px）。
- 登錄值：`Search\SearchboxTaskbarMode`（0 到 3）、`Explorer\Advanced\ShowTaskViewButton`、`TaskbarDa`、`IsEnabled`（繼續）。`Choice` 記錄新增 `Key` 欄位以支援不同登錄機碼。
- 實測：`search`（`SearchboxTaskbarMode`）與 `widgets`（`TaskbarDa`）寫入被 Windows 拒絕（`UnauthorizedAccessException`）；`task-view`、`resume` 可寫入。程式不繞過此保護。
  - CLI：該項輸出 `write blocked by Windows (protected setting)...`，其餘項目照常寫入，最後 exit code 4。
  - GUI：跳出視窗列出被擋項目，可選擇開啟 `ms-settings:taskbar`。
- 修正：`OnOff` 靜態欄位宣告在 `Choices` 之後，導致初始化順序錯誤而使程式啟動即例外，已調整順序。
- 預設值：`search=box` 為推測、未確認；`resume` 的 `IsEnabled` 來源為網路資料，本機只確認 0 = 關閉。
- 新增 exit code 4。

## 單一輸出路徑

- `DesktopIcons_x64.csproj` 設定 `OutputPath=publish\`，並關閉附加目標框架／RID 子資料夾，所有組態建置後 exe 只會出現在 `publish\DesktopIcons_x64.exe`（`obj\` 為中間檔，不再有 `bin\`）。
- 設定 `GenerateSupportedRuntime=false`，不再產生 `DesktopIcons_x64.exe.config`，輸出資料夾只有 exe。
- 不需再手動複製 exe。

## 移除工作列「搜尋」「小工具」

- 移除 `search`、`widgets`：`SearchboxTaskbarMode`、`TaskbarDa` 受 Windows 保護，一般程式寫入會被拒，本工具無法可靠提供，故取消。
- GUI「工作列」頁籤改為 6 個下拉選單；`--set` 保留 `align`、`combine`、`combine-other`、`small-icons`、`task-view`、`resume`。
- 若使用 `--set search=...` 或 `widgets=...`，現在會視為未知設定（exit code 1）。
- 以上設定請在「設定 > 個人化 > 工作列」手動變更。

### 補充：相關程式碼一併移除

- 移除 `search`、`widgets` 專用的程式碼：`Choice.Key` 欄位（只有搜尋使用不同機碼）、CLI 與 GUI 的「受 Windows 保護、寫入被拒」處理、exit code 4、開啟 `ms-settings:taskbar` 的詢問視窗。
- 因此前述「工作列：搜尋、工作檢視、小工具、繼續」一節中，與 `search`、`widgets`、exit code 4、被拒處理相關的描述已不適用；當時 exit code 為 0 到 3（之後新增 4，見「自繪介面」相關紀錄）。

## 產品版本

- `DesktopIcons_x64.csproj` 設定 `InformationalVersion` 為建置時間，格式 `年.月.日-時:分:秒`（如 `2026.12.17-16:10:05`），顯示於 exe 檔案內容的「產品版本」；每次建置自動更新。
- 設定 `IncludeSourceRevisionInInformationalVersion=false`，避免 SDK 在版號後附加 commit 雜湊。
- 新增 CLI `--version`、`-v` 顯示產品版本。
- 檔案版本（File version）與組件版本（`AssemblyVersion`）維持預設，因其必須是數字格式，無法使用此版號。
- GitHub Release 的標籤仍沿用 `YYYYMMDD_HHMMSS`，與產品版本分開。

## 已知行為：啟動時可能閃一下黑視窗

- 輸出類型為 `Exe`（主控台子系統），目的是讓 `cmd`／PowerShell 會等待 CLI 結束、提示字元不會錯位。
- 代價：雙擊或以捷徑開啟 GUI 時，Windows 會先建立主控台視窗，程式隨即 `FreeConsole()`，因此可能閃一下黑視窗。
- 曾試改為 `WinExe` 並附加父主控台，可消除閃現，但 CLI 的提示字元會先於輸出出現且多一個提示行，已還原為現行作法。
- 要避免閃現：用 `start` 開啟，或建立捷徑並將「執行」設為「最小化」。

## 輸出資料夾改為 build\

- `OutputPath` 由 `publish\` 改為 `build\`，`.gitignore` 同步改為忽略 `build/`。建置結果：`build\DesktopIcons_x64.exe`。
- 舊的 `publish\`、`bin\` 資料夾已移除。先前紀錄中的 `publish\` 路徑以本節為準。

## 自繪介面

- GUI 改為全自繪：單一無邊框分層視窗、深海軍藍卡片與暖琥珀光暈，GDI+ 繪圖，滑鼠與鍵盤自行做命中測試。程式碼在 `Gui.cs`。功能、CLI 輸出與登錄寫入邏輯不變。
- `app.manifest` 改為 Per-Monitor V2 DPI 感知。
- 限制：自繪控制項不支援螢幕閱讀器；未在 Windows Server 2016 與多螢幕混合 DPI 環境實測。

## 「顯示桌面」捷徑不再使用 PowerShell

- `showdesktop` 改為 `explorer.exe shell:::{3080F90D-D7AD-11D9-BD98-0000947B0257}`，圖示 `explorer.exe,-103`，一般視窗樣式。
- 先前建立的捷徑仍保留舊的 PowerShell 目標，需執行 `--show showdesktop` 重新建立才會更新。

## 文字清晰度

- 原因：繪製文字時仍套用 `PixelOffsetMode.Half`（字形偏移半個像素）、文字起點為小數座標、灰階反鋸齒偏淡。
- 修正：文字改用預設像素偏移、起點取整數；深色底用 ClearType，彩色底（選中頁籤、按鈕、狀態標籤）用灰階反鋸齒以避免色邊。

## 單一執行個體

- 以具名 mutex `Local\DesktopIcons_x64` 限制同一登入工作階段只能執行一個（GUI 與 CLI）；說明與版本指令除外。
- 重複開啟 GUI 會提示並帶出原視窗；重複執行 CLI 於 stderr 提示、exit code 4、不做任何變更。

## 固定 100 DPI

- 介面固定以 100 DPI（比例 100/96）繪製，跨螢幕或變更顯示縮放時不改變比例；程序仍為 Per-Monitor V2，Windows 不會做點陣拉伸。
- 外圍留白由 12 加大為 14（邏輯像素），光暈不再被裁掉 1px；矩形與文字起點對齊整數像素。視窗大小 550×538 像素。
- 限制：高 DPI 螢幕上不會放大。

## 磁碟機代號位置

- 新增 `--set drive-letters=after|before|network-first|hidden` 與 GUI「磁碟機代號位置」下拉選單，適用所有支援的 Windows 版本。
- 登錄值 `ShowDriveLettersFirst`（`Software\Microsoft\Windows\CurrentVersion\Explorer`）：讀取順序 HKCU > HKLM > 0；只寫入 HKCU。
- 第三個頁籤改名為「工作列／檔案總管」。
- 優先順序實測（Windows 11 build 26300，HKLM = 4，以 `SHGetFileInfoW` 讀取 C: 顯示名稱，每次新程序）：HKCU 不存在或 4 時代號在前；0、1 時代號在後；2 時不顯示代號。確認 HKCU 覆蓋 HKLM。
- 未實測：重新啟動檔案總管後的畫面、網路磁碟機、其他 Windows 版本。

---

日期：2026-12-26

## Rust 原生 64 位元全面重寫

- 全面改寫為 **Rust（`x86_64-pc-windows-msvc`）** 原生 64 位元應用程式，移除舊 C# 原始碼（`DesktopIcons_x64.csproj`、`Program.cs`、`Gui.cs`）。
- **零外部相依與靜態 CRT**：無任何第三方 crate，並透過 `.cargo/config.toml` 啟用 `+crt-static`，消除 `VCRUNTIME140.dll` 與 .NET Framework 相依，僅依賴 Windows 系統內建 DLL（單檔約 405 KB）。
- **模組化架構**：拆分為 `src/win32.rs`、`src/gdip.rs`、`src/env.rs`、`src/settings.rs`、`src/schedule.rs`、`src/cli.rs`、`src/gui.rs`、`src/main.rs`，並以 `build.rs` 與 `build.cmd` 自動編譯內嵌資源。
- **RAII 資源管理**：所有 GDI+（`Bitmap`、`Graphics`、`Pen`、`Brush`、`Font`、`FontFamily`、`Path`、`StringFormat`）、`DIBSection`、Registry Handle 與 COM 介面皆以 Rust `Drop` 完整封裝，確保無記憶體洩漏。
- **原生 COM 捷徑建立**：以原生 `IShellLinkW` + `IPersistFile` 取代 `WScript.Shell`，同時修正圖示路徑不含逗號索引時的防呆處理。
- **Per-Monitor V2 動態 DPI 縮放**：取消原版固定 100 DPI 限制，改為透過 `GetDpiForWindow` 與 `WM_DPICHANGED` 隨螢幕縮放自動重建繪圖資源並重排重繪。
- **自動化排程、系統匣駐留與開機自動啟動**：
  - GUI 新增第 4 頁籤「排程／系統」（翠綠色視覺區隔），支援「每日」或「每週」指定時間自動套用設定快照，並提供「立即執行」按鈕與標題列即時時鐘。
  - 排程啟用時，關閉視窗改為縮小至系統匣（`Shell_NotifyIconW`）背景待命，右鍵選單提供「顯示視窗」「立即套用排程設定」「結束程式」。
  - 支援設定隨 Windows 開機自動啟動（`HKCU\...\Run` 帶 `--tray` 參數），啟動後直接隱藏至系統匣待命。
  - 單一執行個體防呆升級：重複開啟 GUI 時透過自訂視窗訊息（`RegisterWindowMessageW`）喚醒並還原既有主視窗（包含隱藏於系統匣中的視窗）。
- **環境檢查強化**：啟動時檢查 OS Build ≥ 14393、64 位元架構、非 Server Core、`gdiplus.dll` 可用性與 `HKCU` 寫入權限，失敗時於提示視窗提供修復指令；純查詢 `--version` / `--help` 不受寫入權限限制。
- **版本號與授權**：
  - `build.rs` 自動將建置時間戳記 `YYYYMMDD_HHMMSS` 寫入 `VERSIONINFO` 的「檔案版本（`FileVersion`）」與「產品版本（`ProductVersion`）」，輸出檔名維持固定 `build\DesktopIcons_x64.exe`。
  - 根目錄新增 MIT `LICENSE` 檔案，並更新 `.gitignore`（涵蓋 Rust `target/`、MSVC 與 `build/`）。
- **版權頁籤**：
  - GUI 新增第 5 個頁籤「版權」（玫瑰粉視覺區隔），融合使用說明、可點擊之推廣網站（`https://web.ija.one`）與專案網址（`https://github.com/mybobtw`）、`Copyright (c) 2026 mybobtw`、建置版本與完整 `MIT License` 原文。
  - 授權條文捲動區支援**滑鼠拖曳捲軸滑塊與點擊軌道**、滑鼠滾輪（`WM_MOUSEWHEEL`）以及鍵盤（`↑`/`↓`/`PageUp`/`PageDown`/`Home`/`End`）捲動；超連結懸停切換手形游標並以預設瀏覽器開啟。
- **佈景主題即時切換與統一 XML 設定檔**：
  - 新增 `src/theme.rs` 與右上角「佈景主題」下拉選單，預設採用「**清爽辦公（淺）**」（`#F4F6F9` 主背景、`#FFFFFF` 面板、`#CBD5E1` 邊框、`#1E293B` 主文字、`#475569` 輔助文字、`#2563EB` 主強調色），另提供「深海琥珀（深）」「柔霧護眼（淺）」「極夜石板（深）」共 4 種主題，切換後立即重建底圖並更新全介面色彩無須重啟。
  - 新增 `src/config.rs`，將應用程式所有設定（佈景主題、捷徑範圍、排程頻率／時間、開機自動啟動狀態、上次執行紀錄、所有項目與工作列選項快照）統一儲存於與執行檔同目錄之 `DesktopIcons_x64.xml`（採用安全原子寫入），GUI 與 CLI 變更皆同步保存。
- **安全性稽核、簽章資訊與 SHA-256**：
  - 新增 `docs/SECURITY_AUDIT.md`，記錄完整木馬行為靜態安全稽核結果（確認無任何木馬、後門或背景網路行為）、檔案資訊、簽章狀態（`NotSigned`）與 `SHA-256` 雜湊值。
  - 強化 `.gitignore`，全面封鎖憑證、私鑰與機敏檔案（`*.pfx`、`*.p12`、`*.pem`、`*.key`、`.env`、`*secret*`、`*credential*` 等）避免上傳至任何公開網路。
  - 更新 `build.cmd`（標準 CRLF 純英文註解），建置完成自動產出 `build\DesktopIcons_x64.exe.sha256` 並支援透過本機環境變數 `CODESIGN_THUMBPRINT` 進行本機憑證庫 Authenticode 簽章。
- **程式內建即時檔案資訊、數位簽章狀態與 SHA-256 顯示**：
  - 新增 `src/fileinfo.rs`：純 Rust FIPS 180-4 SHA-256 即時雜湊計算、檔案版本／大小／架構查詢，以及離線 `WinVerifyTrust` + `CryptQueryObject` 數位簽章狀態與簽章者查詢（禁用網路吊銷檢查以維持零背景網路連線）。
  - GUI「版權」頁籤新增顯示「檔案資訊」「數位簽章狀態（依狀態分色）」與「完整 64 碼 SHA-256（含『複製 SHA-256』一鍵複製按鈕）」。
  - CLI `--version` / `-v` 與新增的 `--info` / `-i` 同步輸出版本、檔案大小與架構、簽章狀態、即時 SHA-256 與授權資訊。
- **Authenticode 程式碼數位簽章**：
  - 於本機 Windows 個人憑證庫（`Cert:\CurrentUser\My`）建立專案專屬自簽程式碼簽章憑證 `CN=DesktopIcons_x64 (self-signed)`（不匯出、不上傳任何憑證或私鑰），並以 `signtool.exe` 完成 SHA-256 數位簽章及 DigiCert RFC 3161 時間戳記；`build.cmd` 同步支援自動查找本機憑證庫完成簽章。

