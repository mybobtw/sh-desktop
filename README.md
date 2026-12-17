# DesktopIcons_x64

設定 Windows 桌面圖示（電腦、使用者的文件、網路、資源回收筒、控制台）、檔案副檔名顯示，以及桌面捷徑（顯示桌面、網路和共用中心、裝置和印表機、列印管理、檔案總管、命令提示字元）。

- GUI：直接執行，分「桌面圖示」「桌面捷徑」「工作列」三個頁籤（捷徑頁籤可選「目前使用者」或「所有使用者」，底部顯示各範圍已啟用的捷徑數），勾選後按「套用」；有「全選」「取消全選」按鈕。
- CLI：加參數執行，用法見下。
- 寫入 `HKCU` 登錄值，不需系統管理員權限。

## CLI 參數

```
DesktopIcons_x64.exe [options]
```

| 參數 | 說明 |
| --- | --- |
| （無參數） | 開啟 GUI |
| `--status`、`-s` | 顯示所有項目目前狀態 |
| `--show <items>` | 顯示指定項目（以逗號分隔） |
| `--hide <items>` | 隱藏指定項目（以逗號分隔） |
| `--set <name=value,...>` | 設定 Windows 11 工作列選項，見下表 |
| `--quiet`、`-q` | 變更後不顯示提示訊息（例如重啟檔案總管的提示）；錯誤訊息與 `--status` 輸出仍會顯示 |
| `--scope <user\|all>` | 桌面捷徑的範圍：`user` 目前使用者（預設）、`all` 所有使用者（`C:\Users\Public\Desktop`，通常需系統管理員）。只影響桌面捷徑項目 |
| `--help`、`-h`、`-?`、`/?` | 顯示用法 |

### 項目（items）

| 名稱 | 對應 |
| --- | --- |
| `computer` | 電腦 桌面圖示 |
| `docs` | 使用者的文件 桌面圖示 |
| `network` | 網路 桌面圖示 |
| `recycle` | 資源回收筒 桌面圖示 |
| `control` | 控制台 桌面圖示 |
| `ext` | 檔案副檔名（已開啟的資料夾需按 F5 更新） |
| `classicmenu` | Windows 11 經典（Win10 樣式）右鍵選單。建立／刪除 `HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}`；需重新啟動檔案總管或登出才生效。僅 Windows 11 適用 |
| `showdesktop` | 桌面捷徑：顯示桌面 |
| `netcenter` | 桌面捷徑：網路和共用中心 |
| `devices` | 桌面捷徑：裝置和印表機 |
| `printmgmt` | 桌面捷徑：列印管理（系統需已安裝 `printmanagement.msc`） |
| `explorer` | 桌面捷徑：檔案總管 |
| `cmd` | 桌面捷徑：命令提示字元 |
| `all` | 以上全部 |

桌面捷徑項目：`--show` 在目前使用者桌面建立同名 `.lnk`（例如 `命令提示字元.lnk`），`--hide` 刪除該檔。目標不存在時略過並輸出 `not available on this system, skipped`。

### 工作列選項（`--set`，僅 Windows 11）

| 名稱 | 值 | 對應設定 | 登錄值（`HKCU\...\Explorer\Advanced`） |
| --- | --- | --- | --- |
| `align` | `left`、`center` | 工作列圖示對齊 | `TaskbarAl`（0 靠左、1 置中） |
| `combine` | `always`、`full`、`never` | 合併工作列按鈕並隱藏標籤 | `TaskbarGlomLevel`（0 一律、1 已滿時、2 永不） |
| `combine-other` | `always`、`full`、`never` | 合併其他工作列上的標籤 | `MMTaskbarGlomLevel`（同上） |
| `small-icons` | `always`、`full`、`never` | 顯示較小的應用程式圖示 | `IconSizePreference`（0 一律、2 已滿時、1 永不） |

`--status` 會列出這四項目前的值。變更後需重新啟動檔案總管或登出才完全生效。`small-icons` 的 0 與 2 取自網路資料，本機只驗證過 1（永不）。

### 範例

```powershell
# 查看目前狀態
DesktopIcons_x64.exe --status

# 顯示電腦與控制台
DesktopIcons_x64.exe --show computer,control

# 隱藏資源回收筒
DesktopIcons_x64.exe --hide recycle

# 顯示副檔名
DesktopIcons_x64.exe --show ext

# 在所有使用者桌面建立命令提示字元捷徑（需系統管理員）
DesktopIcons_x64.exe --scope all --show cmd

# 啟用 Win11 經典右鍵選單（之後重啟檔案總管）
DesktopIcons_x64.exe --show classicmenu

# 工作列：置中、永不合併
DesktopIcons_x64.exe --set align=center,combine=never

# 全部顯示
DesktopIcons_x64.exe --show all
```

`--status` 最後一行會列出各範圍已啟用的捷徑數，例如 `shortcuts enabled: user=0/6 all-users=4/6`；兩者皆為 0 時加註 `(none enabled)`。

`--show` 與 `--hide` 可同時使用，也可搭配 `--status`；只給 `--show` 或 `--hide` 時，變更後會自動列出狀態。

### 輸出與 exit code

狀態輸出格式：`<item>  shown|hidden  configured|default|shortcut|unavailable`。`configured` 表示登錄值已存在，`default` 表示尚未設定、使用 Windows 預設；`shortcut` 為桌面捷徑項目，`unavailable` 表示本系統不適用或無該捷徑目標。

| exit code | 意義 |
| --- | --- |
| 0 | 成功 |
| 1 | 參數錯誤 |
| 2 | 環境檢查失敗 |
| 3 | 寫入所有使用者桌面被拒（需系統管理員） |

## 系統需求

- Windows 10 1607 以上、Windows 11，或 Windows Server 2016、2019、2022、2025（需桌面環境，不支援 Server Core）。
- 64 位元。
- .NET Framework 4.6.2 以上（上述系統皆已內建）。
- 啟動時會自動檢查，不符合則不執行。

## 建置

```powershell
dotnet build -c Release
```

目標 `net462`（.NET Framework 4.6.2）、x64。執行檔約 50 KB。
