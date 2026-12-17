# DesktopIcons_x64

設定 Windows 桌面圖示（電腦、使用者的文件、網路、資源回收筒、控制台）與檔案副檔名顯示。

- GUI：直接執行，勾選後按「套用」。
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
| `all` | 以上全部 |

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

# 全部顯示
DesktopIcons_x64.exe --show all
```

`--show` 與 `--hide` 可同時使用，也可搭配 `--status`；只給 `--show` 或 `--hide` 時，變更後會自動列出狀態。

### 輸出與 exit code

狀態輸出格式：`<item>  shown|hidden  configured|default`。`configured` 表示登錄值已存在，`default` 表示尚未設定、使用 Windows 預設。

| exit code | 意義 |
| --- | --- |
| 0 | 成功 |
| 1 | 參數錯誤 |
| 2 | 環境檢查失敗 |

## 系統需求

- Windows 10 1607 以上、Windows 11，或 Windows Server 2016、2019、2022、2025（需桌面環境，不支援 Server Core）。
- 64 位元。
- .NET Framework 4.6.2 以上（上述系統皆已內建）。
- 啟動時會自動檢查，不符合則不執行。

## 建置

```powershell
dotnet build -c Release
```

目標 `net462`（.NET Framework 4.6.2）、x64。執行檔約 49 KB。
