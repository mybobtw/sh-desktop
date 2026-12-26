# 專案資料與提示詞紀錄

## 專案資料

| 項目 | 內容 |
| --- | --- |
| 名稱 | `DesktopIcons_x64`（資料夾 `sh-desktop_ag`） |
| 用途 | Windows 桌面圖示、副檔名、經典右鍵選單、桌面捷徑、工作列、磁碟機代號位置、自動化排程、系統匣常駐與佈景主題設定（GUI + CLI） |
| 語言／目標 | **Rust（2021 edition）**、`x86_64-pc-windows-msvc`（64 位元原生、靜態 CRT、零外部 crate） |
| 原始碼 | `src/main.rs`、`src/win32.rs`、`src/gdip.rs`、`src/env.rs`、`src/settings.rs`、`src/schedule.rs`、`src/config.rs`、`src/theme.rs`、`src/fileinfo.rs`、`src/cli.rs`、`src/gui.rs` |
| 建置組態 | `Cargo.toml`、`build.rs`、`build.cmd`、`.cargo/config.toml`、`app.manifest` |
| 圖示與資源 | `user.svg`、`user.ico`、`logo.png` |
| 建置產出 | `build.cmd` → `build\DesktopIcons_x64.exe`（單一執行檔，免安裝 `.NET` 與 `VC++ Redistributable`） |
| 設定檔 | `DesktopIcons_x64.xml`（與執行檔位於同一目錄，統一儲存佈景主題、捷徑範圍、排程參數、開機自啟狀態與設定快照） |
| 版本號格式 | `VERSIONINFO` 內嵌「檔案版本」與「產品版本」皆為建置時間戳記 `YYYYMMDD_HHMMSS`（輸出檔名固定不含版本號） |
| 授權 | `MIT License`（根目錄 `LICENSE`、`Copyright (c) 2026 mybobtw`） |
| GitHub | `mybobtw/sh-desktop`（`main` 分支與 GitHub Releases） |
| 文件 | [README.md](../README.md)（使用與建置說明）、[CHANGELOG.md](CHANGELOG.md)（異動紀錄）、[SECURITY_AUDIT.md](SECURITY_AUDIT.md)（安全稽核與簽章／SHA-256）、[PROMPTS.md](PROMPTS.md)（本文件） |

開發規範與限制：

- 所有說明、註解與文件一律使用正體中文；程式碼、終端機指令、識別碼與錯誤訊息維持英文原樣。
- 除根目錄 `README.md` 與 `LICENSE` 外，所有 Markdown（`.md`）文件集中存放於 `docs\`。
- 建置腳本（`build.cmd`）採純批次指令，不依賴 PowerShell。
- 所有應用程式自身設定集中儲存於執行檔同目錄的 `.xml`（`DesktopIcons_x64.xml`）。

---

## UI / UX 提示詞與設計規格（完整留存）

編號對應下方「完整提示詞」清單。

### 1. 專案固定 UI/UX 規範

- 具備完整圖形化使用者介面（GUI）。
- 介面中的**標籤（Label）、頁籤（Tab）與按鈕（Button）**必須採用不同色彩配置進行視覺區隔，提升操作辨識度。
- 介面全域字型大小統一設定為 `14px`（中文介面字型 `Microsoft JhengHei UI`；數字、時間與等寬文字採 `Cascadia Mono`，fallback `Consolas`）。
- 雙緩衝抗閃爍繪圖（GDI+ `SmoothingModeAntiAlias`、`UpdateLayeredWindow`、`WM_ERASEBKGND` 回傳 `1`），所有 GDI+ 與 DIB 資源皆以 RAII（Rust `Drop`）完整釋放。
- 支援 **Per-Monitor V2 動態 DPI 縮放**（`GetDpiForWindow` / `WM_DPICHANGED` 自動重算尺寸與重繪）。
- 單一執行個體防呆（具名 Mutex `Local\DesktopIcons_x64`），重複開啟時彈窗提醒並喚醒既有視窗（含系統匣隱藏狀態）。

### 2. 全自繪深色視覺與繪圖基礎規格

- **#63（2026-12-22 14:27）**

  ```text
  UI 視覺與繪圖規格（方案 A：全自繪 + Hit-Test）
  - 單一無邊框分層視窗（`WS_POPUP | WS_CLIPCHILDREN`、`WS_EX_LAYERED`、`UpdateLayeredWindow`），四周預留 `12px` 畫外圍暖琥珀黃半透明光暈。
  - 背景：深海軍藍 `RGB(15, 30, 54)`（`#0F1E36`）微幅漸層、`16px` 圓角、`1px` 邊框 `ARGB(31, 255, 255, 255)`。
  - 配色：主數字/強調 `RGB(255, 209, 102)`（`#FFD166`）、輔助文字 `RGB(203, 213, 225)`（`#CBD5E1`）、折線圖 `RGB(96, 165, 250)`（`#60A5FA`）。
  - 字型：中文標籤/按鈕/說明用 `Microsoft JhengHei UI` `14px`；容量/數值/耗時/座標軸用等寬 `Cascadia Mono`（fallback `Consolas`）`14px`，主摘要釋放容量特例 `24px` 粗體。
  - 繪圖：GDI+ `SmoothingModeAntiAlias`、三層 Bitmap 快取（底圖快取、影格緩衝、單次輸出）、`WM_ERASEBKGND` 回傳 `1`、`SetTimer`（`50ms`–`100ms`）節流、Per-Monitor DPI Aware v2、`WM_DPICHANGED` / `WM_SIZE` 重排、RAII 釋放所有 GDI+ 資源。
  - 互動：自繪 CheckBox/按鈕/折線圖按鈕（`DrawCurve`）+ Hit-Test + 鍵盤（`Tab`/`Space`/`Enter`）+ 拖曳（`WM_NCHITTEST`）+ 系統匣（`Shell_NotifyIconW`，右鍵「顯示視窗 / 立即清理 / 結束」）。
  ```
- **#64（2026-12-22 14:27）** `只套外觀`（註：後續 #78 依全域規範已完整補齊自動化排程、系統匣駐留與開機自動啟動，並將此深色風格收錄為「深海琥珀（深）」主題）。

### 3. 主題配色切換選單與 UI 視覺優化規格（現行預設）

- **#81（2026-12-26 21:48）**

  ```text
  請在不更動現有商業邏輯與核心功能的前提下，針對此應用程式進行 UI 視覺優化與美化，並加入「主題配色切換選單」，讓使用者可即時切換舒適耐看的配色。

  主題選單功能要求：
  - 於介面右上角工具列或設定區新增下拉式選單（標題：「佈景主題」），預設選用「清爽辦公（淺）」。
  - 切換後即時更新所有視窗背景、卡片、文字、邊框與按鈕色彩，無須重啟程式。
  - 將使用者選擇的主題名稱儲存於設定檔（如 XML），下次啟動時自動套用。

  主題配色規格（Hex）：
   清爽辦公（淺，預設）
     - 主背景：#F4F6F9｜卡片／面板：#FFFFFF｜邊框：#CBD5E1
     - 主要文字：#1E293B｜輔助文字：#475569｜主強調色：#2563EB
  ```
- **#82（2026-12-26 21:50）** `所有的設定皆儲入 .xml`
- **#83（2026-12-26 21:53）** `xml 必需與程式放在同一目錄`

#### 內建 4 套佈景主題對照（`src/theme.rs`）

| 主題名稱 | 類型 | 主背景 | 卡片／面板 | 邊框 | 主要文字 | 輔助文字 | 主強調色 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **清爽辦公（淺）**（預設） | 淺色 | `#F4F6F9` | `#FFFFFF` | `#CBD5E1` | `#1E293B` | `#475569` | `#2563EB` |
| **深海琥珀（深）** | 深色 | `#0F1E36` | 半透明深藍 | `ARGB(31,255,255,255)` | `#F8FAFC` | `#CBD5E1` | `#FFD166` |
| **柔霧護眼（淺）** | 淺色 | `#F3F1EB` | `#FCFBF8` | `#D6CFC2` | `#292524` | `#57534E` | `#0F766E` |
| **極夜石板（深）** | 深色 | `#111827` | `#1F2937` | `#374151` | `#F1F5F9` | `#CBD5E1` | `#38BDF8` |

### 4. 版權頁籤（MIT License）與捲軸互動規格

- **#79（2026-12-26 21:36）** `加頁韱"版權"：mit license`
- **#80（2026-12-26 21:42）** `根據此圖，及MIT license，相互調合後，重新加入到版權頁中、還有版權頁中的scoll 要能用滑鼠拖曳`
  - 參考圖元素整合：
    - **使用說明**：`所有檔案依 MIT License 自由使用、修改與散佈，歡迎推廣，形式不限。`
    - **推廣網站**：可點擊超連結 `https://web.ija.one`（右側並列顯示建置版本 `YYYYMMDD_HHMMSS`）。
    - **專案網址**：可點擊超連結 `https://github.com/mybobtw`。
    - **開源授權**：`MIT License` 徽章 + `，Copyright (c) 2026 mybobtw`。
    - **檔案資訊**：即時顯示執行檔名稱、版本號、架構（`x64`）與大小（KB）。
    - **數位簽章**：透過離線 `WinVerifyTrust` / `CryptQueryObject` 即時顯示簽章狀態（有效受信任／自簽未受信任／未簽章／無效）與簽章者名稱。
    - **SHA-256**：即時以純 Rust FIPS 180-4 計算並完整顯示 64 碼雜湊值，右側附「複製 SHA-256」一鍵複製按鈕（複製後顯示「已複製 ✓」）。
    - 超連結懸停自動切換手形游標（`IDC_HAND`），點擊以 `ShellExecuteW` 開啟系統預設瀏覽器。
  - 下方 `MIT License` 完整條文捲動區：
    - 直接內嵌根目錄 `LICENSE` 完整條文並依視窗寬度與 DPI 自動斷字折行（14px 等寬字型）。
    - 右側捲軸支援**滑鼠按住滑塊拖曳**（`SetCapture` 追蹤）、**點擊軌道直接跳轉並無縫拖曳**、**滑鼠滾輪（`WM_MOUSEWHEEL`）**與**鍵盤（`↑`/`↓`/`PageUp`/`PageDown`/`Home`/`End`）**。

### 5. 5 個頁籤、版面、清晰度與視窗互動規格

- **#6（2026-12-17 12:31）** `D:\AI-Prg\sh-desktop\user.svg，設成 icon and logo`
- **#21（2026-12-17 13:32）** `要有"全選"，"取消生選"的按鈕`
- **#25（2026-12-17 14:09）** `這兩個的icon，不對，請修正對應的icon`
- **#28（2026-12-17 14:18）** `看不出來有捷徑部份`
- **#29（2026-12-17 14:23）** `全選、取消全選，只針對當下所在的頁韱有作用`
- **#59–#60（2026-12-17 16:06–16:09）** 主控台閃現取捨：維持 `Exe` 子系統（GUI 啟動後呼叫 `FreeConsole()`）以確保 CLI 同步等待與退出碼正確。
- **#67（2026-12-22 14:43）** `文字不清晰、不可同時執行程式，要防呆及提醒`（修正文字像素偏移為 `PixelOffsetMode.None`、座標對齊整數像素、分流 `ClearTypeGridFit` 與 `AntiAliasGridFit`）。
- **#68–#69（2026-12-22 14:45–14:46）** 舊版曾固定 `100 DPI`；於 **#78（2026-12-26）** 經使用者確認改為支援 **Per-Monitor V2 動態 DPI 縮放**。
- **#9–#10（2026-12-17 12:38–12:39）** CLI 訊息與說明維持英文且每個參數折行；GUI 維持正體中文。

#### 5 頁籤版面配置（邏輯尺寸 `640 × 516`，外圍留白 `14px`）

- **標題列（高 `48px`）**：Logo + 標題「桌面圖示設定」+ 即時時鐘（`HH:MM:SS`）+ 拖曳區 +「佈景主題」下拉選單 + 最小化／關閉按鈕。
- **頁籤列（5 格，每格 `112 × 32px`，間距 `10px`）**：
  1. `桌面圖示`（5 桌面圖示 + 副檔名 + Win11 經典右鍵選單）
  2. `桌面捷徑`（目前使用者／所有使用者範圍切換 + 6 項 `.lnk` 捷徑）
  3. `工作列/總管`（Win11 工作列 6 項下拉 + 磁碟機代號位置下拉）
  4. `排程／系統`（啟用排程自動套用、開機自動啟動、每日／每週頻率、星期、時間 `HH:MM` 微調鈕、立即執行與排程狀態卡）
  5. `版權`（使用說明、可點擊推廣／專案連結、`MIT License` 徽章與版權宣告 + 可滑鼠拖曳捲動之完整條文）
- **底部區域**：摘要膠囊列（個人／公用捷徑統計 + 排程狀態）+ 5 色區隔按鈕（全選、取消全選、確定、套用、取消）。

---

## 完整提示詞

依時間排序（UTC+8），原文照錄，含錯字。附件與截圖未收錄。

### 2026-12-17

1. `12:23` 分析
2. `12:25` 這BAT是設定，要顯示那些圖示，你可以改寫？用 C# 改寫
3. `12:28` 要支援 CLI 設定
4. `12:28` 要能判斷目前那些項目已作用，那些目前是沒有作用，而可以設定
5. `12:30` 要判斷是否執行過
6. `12:31` D:\AI-Prg\sh-desktop\user.svg，設成 icon and logo
7. `12:34` 要能設定副檔名功能
8. `12:36` 執行完畢後，沒有出現 C:\
9. `12:38` 訊息要改為全英文，且每個參數都要折行
10. `12:39` 只有CLI改成英文穴可
11. `12:41` 推送到 GitHub
12. `12:42` 將異動過的項目寫入文檔
13. `12:44` 刪除無用檔案
14. `12:47` 這程式要能在 windows 10 ,11 and windows server 2016,2019,2022,2025 執行
15. `12:49` 保留原始碼、執行檔等必要的檔案，其餘沒有必要的檔案請刪除
16. `12:51` 執行檔那麼大，不能小一點？
17. `12:52` 執行時檢測環境是否符合需求，不符合就不執行
18. `13:16` DesktopIcons change to DesktopIcons_x64
19. `13:25` 參數的用法，寫入readme
20. `13:26` commit 並推送到 GitHub
21. `13:32` 要有"全選"，"取消生選"的按鈕
22. `13:33` commit 並推送到 GitHub
23. `13:33` 建立 GitHub Release 附上 exe
24. `14:03` 還要顯示在桌面的捷徑：顯示桌面、網路和共用中心、裝置和印表機、列印管理、檔案總管、命令提示字元
25. `14:09` 這兩個的icon，不對，請修正對應的icon
26. `14:12` "桌面捷徑"內的各項，要能在 windows for all user，並檢查是否有啟用任一功能
27. `14:16` 捷徑的功能 ... 在CLI下也要能用
28. `14:18` 看不出來有捷徑部份
29. `14:23` 全選、取消全選，只針對當下所在的頁韱有作用
30. `14:25` commit 並推送到 GitHub
31. `14:25` 建立新的 Release 附上最新 exe
32. `14:27`

   ```text
   rem 重現右鍵選單 in Win 11
   reg add "HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32" /f /ve
   這個也要加入
   ```
33. `14:29` 異動部份，寫入 .md
34. `14:30` 推送到 GitHub
35. `14:34` 如何不要顯示過程
36. `14:35` commit 並推送到 GitHub
37. `14:47` 加入這四個功能
38. `14:49` 推送到 GitHub
39. `14:52` 桌面圖示、桌面捷徑都全要顯示，工作列照著預設值，CLI要如何寫？
40. `14:53`

   ```text
   DesktopIcons_x64.exe --show all --set align=center,combine=lift,combine-other=never,small-icons=never -q
   這樣？
   ```
41. `14:54` DesktopIcons_x64.exe --show all --set align=left,combine=never,combine-other=never,small-icons=never -q
42. `14:54` DesktopIcons_x64.exe --show all --set align=lift,combine=never,combine-other=never,small-icons=never -q
43. `14:55` 異動部份寫入文檔，還有各參數、使用範例皆要寫入文檔
44. `15:08` 推送
45. `15:42` 這四個選項也要加入
46. `15:45` commit 並推送
47. `15:46` 為何編譯後的EXE，會在不同路徑？
48. `15:47` 改成單一輸出
49. `15:51` 推送
50. `15:52` 關於工作列部份，參數要如何下
51. `15:59` 那把那兩項給取消，
52. `16:01` 推送
53. `16:02` 移除的那兩項，程式碼不保留
54. `16:03` commit 並推送
55. `16:03` 建立新的 Release 附上最新 exe
56. `16:04` 刪除舊的 Release
57. `16:04` 產品版本，以"年.月.日-時:分:秒"做為版號
58. `16:05` 推送
59. `16:06` 為何執行程式時，會閃一下黑視窗
60. `16:09` 為避免副作用，那還是還原原來的作法
61. `16:11` 推送

### 2026-12-22

62. `14:25` 編譯後的程式改放到 \build
63. `14:27`

   ```text
   UI 視覺與繪圖規格（方案 A：全自繪 + Hit-Test）
   - 單一無邊框分層視窗（`WS_POPUP | WS_CLIPCHILDREN`、`WS_EX_LAYERED`、`UpdateLayeredWindow`），四周預留 `12px` 畫外圍暖琥珀黃半透明光暈。
   - 背景：深海軍藍 `RGB(15, 30, 54)`（`#0F1E36`）微幅漸層、`16px` 圓角、`1px` 邊框 `ARGB(31, 255, 255, 255)`。
   - 配色：主數字/強調 `RGB(255, 209, 102)`（`#FFD166`）、輔助文字 `RGB(203, 213, 225)`（`#CBD5E1`）、折線圖 `RGB(96, 165, 250)`（`#60A5FA`）。
   - 字型：中文標籤/按鈕/說明用 `Microsoft JhengHei UI` `14px`；容量/數值/耗時/座標軸用等寬 `Cascadia Mono`（fallback `Consolas`）`14px`，主摘要釋放容量特例 `24px` 粗體。
   - 繪圖：GDI+ `SmoothingModeAntiAlias`、三層 Bitmap 快取（底圖快取、影格緩衝、單次輸出）、`WM_ERASEBKGND` 回傳 `1`、`SetTimer`（`50ms`–`100ms`）節流、Per-Monitor DPI Aware v2、`WM_DPICHANGED` / `WM_SIZE` 重排、RAII 釋放所有 GDI+ 資源。
   - 互動：自繪 CheckBox/按鈕/折線圖按鈕（`DrawCurve`）+ Hit-Test + 鍵盤（`Tab`/`Space`/`Enter`）+ 拖曳（`WM_NCHITTEST`）+ 系統匣（`Shell_NotifyIconW`，右鍵「顯示視窗 / 立即清理 / 結束」）。
   ```
64. `14:27` 只套外觀
65. `14:40` 建置的過程式，不得使用使用 powershell 任一功能和指令
66. `14:41` 也改掉
67. `14:43` 文字不清晰、不可同時執行程式，要防呆及提醒
68. `14:45` 目前 DPI ？
69. `14:46` set 100 dpi 且不可破壞UI，必要時自行調整邊框大小
70. `14:55` 加進工具
71. `14:55` 在檔案總管中的磁碟機代號，修改放在 volume label 前面，可行嗎？
72. `15:04` 刪除無用檔案
73. `15:05` commit 並推送
74. `15:05` 刪除舊的 Release
75. `15:05` 建立新 Release
76. `15:07` commit and push github , release

### 2026-12-26

77. `21:16` 分析
78. `21:18` 依照全域開發規範以 Rust 重寫為原生 64 位元應用程式（確認項目：直接於現行目錄移除舊 C# 原始碼改寫為 Rust、新增「排程／系統」頁籤並實作排程／系統匣／開機自啟、改為 Per-Monitor V2 動態 DPI 縮放、先本地建置檢查再決定推送）
79. `21:36` 加頁韱"版權"：mit license
80. `21:42` 根據此圖，及MIT license，相互調合後，重新加入到版權頁中、還有版權頁中的scoll 要能用滑鼠拖曳（附參考圖：含使用說明、推廣網站 `https://web.ija.one`、專案網址 `https://github.com/mybobtw`、開源授權 `MIT License, Copyright (c) 2026 mybobtw` 與右上角「佈景主題」參考排版）
81. `21:48`

   ```text
   請在不更動現有商業邏輯與核心功能的前提下，針對此應用程式進行 UI 視覺優化與美化，並加入「主題配色切換選單」，讓使用者可即時切換舒適耐看的配色。

   主題選單功能要求：
   - 於介面右上角工具列或設定區新增下拉式選單（標題：「佈景主題」），預設選用「清爽辦公（淺）」。
   - 切換後即時更新所有視窗背景、卡片、文字、邊框與按鈕色彩，無須重啟程式。
   - 將使用者選擇的主題名稱儲存於設定檔（如 XML），下次啟動時自動套用。

   主題配色規格（Hex）：
    清爽辦公（淺，預設）
      - 主背景：#F4F6F9｜卡片／面板：#FFFFFF｜邊框：#CBD5E1
      - 主要文字：#1E293B｜輔助文字：#475569｜主強調色：#2563EB
   ```
82. `21:50` 所有的設定皆儲入 .xml
83. `21:53` xml 必需與程式放在同一目錄
84. `21:56` upload github (mybobtw\sh-desktop) and release
85. `22:00` commit
86. `22:06` 刪除不必要的檔案
87. `22:11` 請確定相關資料寫入 .md，特別是 UI/UX 的提示詞要完整
88. `22:12` commit , push github , releae
89. `22:15`

   ```text
   .加入簽章資訊、檔案資訊及SHA-256
   .不得將憑證及機敏文件上傳至 github 或任一公開網路中
   .檢查是否有木馬行為？
   .原始碼統一放入 \src、文件統一放入 \docs、編譯後的執行檔統一放入 \build
   .更新及說明等相關文件，並寫入 .md
   .刪除不必要的檔案
   .commit and push github , release
   ```
90. `22:26` 程式有加入簽章資訊？
91. `22:27` 同時在程式 GUI「版權」頁籤（或 CLI）加入顯示「數位簽章狀態、檔案資訊與即時計算之 SHA-256」。
92. `22:35` Signature
