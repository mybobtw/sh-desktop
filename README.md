# DesktopIcons_x64

設定 Windows 桌面與外觀的小工具，提供 GUI 與 CLI：

- 桌面圖示：電腦、使用者的文件、網路、資源回收筒、控制台。
- 檔案副檔名顯示。
- Windows 11 經典右鍵選單。
- 桌面捷徑：顯示桌面、網路和共用中心、裝置和印表機、列印管理、檔案總管、命令提示字元（可建在目前使用者或所有使用者桌面）。
- Windows 11 工作列：圖示對齊、合併按鈕、較小圖示、工作檢視、繼續。
- 檔案總管：磁碟機代號位置（在磁碟區標籤之前或之後；所有支援的 Windows 版本）。

異動紀錄見 [docs/CHANGELOG.md](docs/CHANGELOG.md)。

## GUI

不帶參數直接執行 `DesktopIcons_x64.exe`。

視窗固定以 100 DPI 繪製，大小為 550×538 像素。限制：在高 DPI 螢幕（150%、200% 等）不會放大，看起來會比較小。

視窗為自繪介面（深色、無系統標題列）：拖曳頂端標題列空白處可移動，右上角為最小化與關閉。勾選項右側的狀態標籤以琥珀色表示「待套用」。

| 按鍵 | 動作 |
| --- | --- |
| `Tab`、`Shift+Tab` | 移動焦點（頁籤、內容、按鈕） |
| `Ctrl+Tab` | 切換到下一個頁籤 |
| `←`、`→` | 焦點在頁籤上時切換頁籤 |
| `Space`、`Enter` | 執行焦點所在的控制項 |
| `↑`、`↓` | 焦點在下拉選單上時變更選項 |
| `Alt+↓`、`F4` | 展開下拉選單 |
| 選單展開時 `↑`、`↓`、`Home`、`End` | 移動反白；`Enter`、`Space` 選取，`Esc` 取消，`Tab` 選取並移到下一個控制項 |
| `Esc` | 關閉視窗（不套用） |

| 頁籤 | 內容 |
| --- | --- |
| 桌面圖示 | 5 個桌面圖示、副檔名、經典右鍵選單（勾選 = 啟用／顯示） |
| 桌面捷徑 | 6 個桌面捷徑；頂端可選「目前使用者」或「所有使用者」 |
| 工作列／檔案總管 | 6 個工作列下拉選單（僅 Windows 11），以及「磁碟機代號位置」下拉選單（所有支援的 Windows 版本） |

- 每項右側的狀態標籤顯示目前狀態：「顯示中／已隱藏」「已設定／預設未設定」，勾選與目前不同時加「待套用」。
- 視窗底部摘要列顯示兩個範圍各自已啟用的桌面捷徑數（N/6）；都為 0 時註明「尚未啟用任何捷徑」。
- 「全選」「取消全選」只作用在目前頁籤的勾選項（下拉選單不受影響）；「工作列／檔案總管」頁籤上這兩個按鈕停用。
- 「套用」寫入設定；「確定」套用後關閉；「取消」直接關閉。
- 變更經典右鍵選單、工作列或磁碟機代號位置後，會詢問是否立即重新啟動檔案總管（開啟中的資料夾視窗會關閉）。
- 寫入「所有使用者」桌面被拒時，跳出「權限不足」視窗，請以系統管理員身分重新執行。

### 單一執行個體

同一登入工作階段內只能同時執行一個（GUI 與 CLI 共用），只有 `--help`、`-h`、`-?`、`/?`、`--version`、`-v` 不受限。

- 重複開啟 GUI：跳出「程式已在執行中，請勿重複開啟。」，按確定後帶出原視窗並結束。
- 已有執行中的 GUI 或 CLI 時執行其他 CLI 指令：stderr 輸出 `Another instance of DesktopIcons_x64 is already running. Close it and try again.`，exit code 4。

## CLI

```
DesktopIcons_x64.exe [options]
```

### 參數

| 參數 | 說明 |
| --- | --- |
| （無參數） | 開啟 GUI |
| `--status`、`-s` | 顯示所有項目目前狀態。單獨使用，或與其他參數同時使用 |
| `--show <items>` | 顯示／啟用指定項目（逗號分隔，見「項目」） |
| `--hide <items>` | 隱藏／停用指定項目（逗號分隔） |
| `--set <name=value,...>` | 設定下拉式選項（逗號分隔，見「工作列選項」與「檔案總管選項」） |
| `--scope <user\|all>` | 桌面捷徑的範圍：`user` 目前使用者（預設）、`all` 所有使用者（`C:\Users\Public\Desktop`，需系統管理員）。只影響桌面捷徑項目與其狀態顯示 |
| `--version`、`-v` | 顯示產品版本（建置時間，格式 `年.月.日-時:分:秒`，例如 `2026.12.17-16:10:05`） |
| `--quiet`、`-q` | 變更後不顯示提示（如重啟檔案總管）。錯誤訊息與 `--status` 輸出不受影響 |
| `--help`、`-h`、`-?`、`/?` | 顯示用法 |

規則：

- 參數與值不分大小寫，參數順序不限。
- 所有參數先完整解析、驗證，才開始寫入。任何一個值不合法，整行都不會執行（輸出錯誤與用法，exit code 1），不會出現部分生效。
- 沒有任何參數會變更設定時（空參數以外，例如只有 `-q`），等同 `--status`。
- 帶有 `--show`、`--hide`、`--set` 時，變更後**不會**自動列出狀態；要看結果請加 `-s`。
- 同一項目同時出現在 `--show` 與 `--hide`，以後出現者為準。
- 本系統不適用的項目（如 Win10 上的 `classicmenu`、未安裝列印管理時的 `printmgmt`）會略過並在 stderr 輸出 `<name>: not available on this system, skipped`，其餘項目照常處理。

### 項目（`--show` / `--hide`）

| 名稱 | 對應 | 說明 |
| --- | --- | --- |
| `computer` | 電腦 桌面圖示 | `HideDesktopIcons\NewStartPanel`，0 顯示、1 隱藏 |
| `docs` | 使用者的文件 桌面圖示 | 同上 |
| `network` | 網路 桌面圖示 | 同上 |
| `recycle` | 資源回收筒 桌面圖示 | 同上 |
| `control` | 控制台 桌面圖示 | 同上 |
| `ext` | 檔案副檔名 | `Explorer\Advanced\HideFileExt`，0 顯示、1 隱藏。已開啟的資料夾需按 F5 更新 |
| `classicmenu` | Win11 經典右鍵選單 | 顯示 = 建立 `HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32`（預設值為空）；隱藏 = 刪除整個 CLSID 機碼。需重啟檔案總管或登出才生效。僅 Windows 11 |
| `showdesktop` | 桌面捷徑：顯示桌面 | `explorer.exe shell:::{3080F90D-D7AD-11D9-BD98-0000947B0257}`（系統的「顯示桌面」） |
| `netcenter` | 桌面捷徑：網路和共用中心 | `control.exe /name Microsoft.NetworkAndSharingCenter` |
| `devices` | 桌面捷徑：裝置和印表機 | `control.exe printers` |
| `printmgmt` | 桌面捷徑：列印管理 | `printmanagement.msc`，系統需已安裝 |
| `explorer` | 桌面捷徑：檔案總管 | `explorer.exe` |
| `cmd` | 桌面捷徑：命令提示字元 | `cmd.exe` |
| `all` | 以上全部 | 注意：會連 `ext`、`classicmenu` 一起套用 |

桌面捷徑：`--show` 在桌面建立同名 `.lnk`（如 `命令提示字元.lnk`，已存在則覆寫），`--hide` 刪除該檔（即使不是本工具建立的）。

### 工作列選項（`--set`，僅 Windows 11）

| 名稱 | 可用值 | 對應設定 | 登錄值（`HKCU\...\Explorer\Advanced`） | Windows 預設 |
| --- | --- | --- | --- | --- |
| `align` | `left`、`center` | 工作列圖示對齊 | `TaskbarAl`：0 靠左、1 置中 | `center` |
| `combine` | `always`、`full`、`never` | 合併工作列按鈕並隱藏標籤 | `TaskbarGlomLevel`：0 一律、1 已滿時、2 永不 | `always` |
| `combine-other` | `always`、`full`、`never` | 合併其他工作列上的標籤 | `MMTaskbarGlomLevel`：同上 | `always` |
| `small-icons` | `always`、`full`、`never` | 顯示較小的應用程式圖示 | `IconSizePreference`：0 一律、2 已滿時、1 永不 | `never` |
| `task-view` | `on`、`off` | 工作檢視 | `ShowTaskViewButton`：1 開、0 關 | `on` |
| `resume` | `on`、`off` | 繼續（可用時應用程式顯示徽章通知） | `IsEnabled`（位於 `Explorer\Advanced`）：1 開、0 關 | `on` |

`always` = 一律、`full` = 工作列已滿時、`never` = 永不；`on` = 開啟、`off` = 關閉。`small-icons` 的 0 與 2 取自網路資料，本機只驗證過 1（永不）。寫入後會廣播 `TraySettings` 設定變更，但仍建議重啟檔案總管或登出。

`resume` 的 `IsEnabled` 取自網路資料，本機只確認 0 = 關閉與設定畫面一致，1 = 開啟未驗證。

### 檔案總管選項（`--set`，所有支援的 Windows 版本）

| 名稱 | 可用值 | 對應設定 | 登錄值（`Software\Microsoft\Windows\CurrentVersion\Explorer\ShowDriveLettersFirst`） |
| --- | --- | --- | --- |
| `drive-letters` | `after`、`before`、`network-first`、`hidden` | 磁碟機代號位置 | 0 標籤之後、4 標籤之前、1 僅網路磁碟機在前、2 不顯示 |

- 讀取順序：`HKCU` > `HKLM` > 預設（0，標籤之後）。
- 本工具只寫入 `HKCU`（不需系統管理員），不會修改 `HKLM`。`HKCU` 的值會覆蓋 `HKLM`。
- 變更後需重新啟動檔案總管或登出才會完全生效。

### Windows 預設值（還原用）

| 項目 | 預設 |
| --- | --- |
| `computer`、`docs`、`network`、`control` | 隱藏 |
| `recycle` | 顯示 |
| `ext` | 隱藏 |
| `classicmenu` | 停用（Win11 新式選單） |
| 桌面捷徑 | 無 |
| 工作列 | `align=center`、`combine=always`、`combine-other=always`、`small-icons=never`、`task-view=on`、`resume=on` |
| 檔案總管 | `drive-letters=after`（`HKLM` 另有設定時以其為準；本工具寫過 `HKCU` 後以 `HKCU` 為準） |

### 狀態輸出（`--status`）

```
computer     shown  configured
docs         shown  configured
network      shown  configured
recycle      shown  configured
control      shown  configured
ext          shown  configured
classicmenu  shown  configured
showdesktop  hidden shortcut
netcenter    hidden shortcut
devices      hidden shortcut
printmgmt    hidden shortcut
explorer     hidden shortcut
cmd          hidden shortcut
align         left
combine       never
combine-other never
small-icons   never
task-view     off
resume        off
drive-letters before
shortcuts enabled: user=0/6 all-users=0/6 (none enabled)
```

- 第一欄為項目名；第二欄 `shown` / `hidden`；第三欄：
  - `configured`：登錄值已存在（曾設定過）。
  - `default`：登錄值不存在，使用 Windows 預設。
  - `shortcut`：桌面捷徑項目（`shown` 表示捷徑檔存在）。
  - `unavailable`：本系統不適用。
- 工作列六行為目前值（不適用時顯示 `unavailable`）；`drive-letters` 行為磁碟機代號位置的目前值。
- 最後一行為兩個範圍已啟用的桌面捷徑數（`--scope` 只影響捷徑項目的前面各行）；兩者皆為 0 時加註 `(none enabled)`。

### exit code

| exit code | 意義 |
| --- | --- |
| 0 | 成功 |
| 1 | 參數錯誤（未知項目、值不合法、缺少參數值） |
| 2 | 環境檢查失敗（見「系統需求」） |
| 3 | 寫入所有使用者桌面被拒（需系統管理員） |
| 4 | 已有另一個執行個體（不做任何變更） |

### 使用範例

```powershell
# 查看目前狀態
DesktopIcons_x64.exe --status

# 桌面圖示：顯示電腦與控制台
DesktopIcons_x64.exe --show computer,control

# 桌面圖示：隱藏資源回收筒
DesktopIcons_x64.exe --hide recycle

# 顯示檔案副檔名
DesktopIcons_x64.exe --show ext

# 啟用 Win11 經典右鍵選單（之後重啟檔案總管）
DesktopIcons_x64.exe --show classicmenu

# 在目前使用者桌面建立命令提示字元與檔案總管捷徑
DesktopIcons_x64.exe --show cmd,explorer

# 在所有使用者桌面建立捷徑（需系統管理員）
DesktopIcons_x64.exe --scope all --show showdesktop,netcenter,devices,printmgmt,explorer,cmd

# 查看所有使用者桌面的捷徑狀態
DesktopIcons_x64.exe --scope all --status

# 刪除目前使用者桌面的所有捷徑
DesktopIcons_x64.exe --hide showdesktop,netcenter,devices,printmgmt,explorer,cmd

# 工作列：置中、永不合併
DesktopIcons_x64.exe --set align=center,combine=never

# 工作列：還原 Windows 預設
DesktopIcons_x64.exe --set align=center,combine=always,combine-other=always,small-icons=never

# 工作列：顯示工作檢視、關閉繼續
DesktopIcons_x64.exe --set task-view=on,resume=off

# 檔案總管：磁碟機代號放在磁碟區標籤前面（所有支援的 Windows 版本）
DesktopIcons_x64.exe --set drive-letters=before

# 檔案總管：磁碟機代號放在磁碟區標籤後面
DesktopIcons_x64.exe --set drive-letters=after

# 全部顯示（桌面圖示、副檔名、經典右鍵選單、桌面捷徑），工作列照 Windows 預設值，不顯示提示
DesktopIcons_x64.exe --show all --set align=center,combine=always,combine-other=always,small-icons=never -q

# 同上，但工作列維持靠左、永不合併
DesktopIcons_x64.exe --show all --set align=left,combine=never,combine-other=never,small-icons=never -q

# 只顯示桌面圖示與桌面捷徑（不含副檔名與經典右鍵選單）
DesktopIcons_x64.exe --show computer,docs,network,recycle,control,showdesktop,netcenter,devices,printmgmt,explorer,cmd -q

# 變更後立即列出結果
DesktopIcons_x64.exe --show computer -q -s

# 在批次檔中檢查結果
DesktopIcons_x64.exe --show all -q
if errorlevel 3 echo 需要系統管理員權限
```

錯誤範例：

```powershell
DesktopIcons_x64.exe --set align=lift        # Unknown setting or value: align=lift（應為 left 或 center），exit 1，不會寫入任何設定
DesktopIcons_x64.exe --show nosuch           # Unknown item: nosuch，exit 1
```

## 系統需求

- Windows 10 1607 以上、Windows 11，或 Windows Server 2016、2019、2022、2025（需桌面環境，不支援 Server Core）。
- 64 位元。
- .NET Framework 4.6.2 以上（上述系統皆已內建）。
- 啟動時自動檢查：作業系統版本、64 位元、非 Server Core、.NET Framework 版本、HKCU 可寫入。任一不符則不執行：GUI 跳出錯誤視窗並附安裝網址，CLI 於 stderr 輸出英文訊息、exit code 2。
- 桌面圖示、副檔名、桌面捷徑（目前使用者範圍）、工作列與檔案總管設定寫入 `HKCU` 或使用者桌面，不需系統管理員；寫入「所有使用者」桌面需要。
- `classicmenu` 與工作列選項僅 Windows 11（build 22000 以上）可用。

## 版本

產品版本為建置當下的時間，格式 `年.月.日-時:分:秒`（例如 `2026.12.17-16:10:05`），寫入 exe 的「產品版本」：檔案總管右鍵 > 內容 > 詳細資料可見，或執行 `DesktopIcons_x64.exe --version`。每次建置自動更新。

## 建置

```bat
dotnet build -c Release
```

目標 `net462`（.NET Framework 4.6.2）、x64。輸出只有一份：`build\DesktopIcons_x64.exe`（約 90 KB，單一檔案，不需另裝執行階段；`obj\` 為建置中間檔）。
