# 專案資料與提示詞紀錄

## 專案資料

| 項目 | 內容 |
| --- | --- |
| 名稱 | `DesktopIcons_x64`（資料夾 `sh-desktop`） |
| 用途 | Windows 桌面圖示、副檔名、經典右鍵選單、桌面捷徑、工作列、磁碟機代號位置設定（GUI + CLI） |
| 語言／目標 | C#、`net462`、x64 |
| 原始碼 | `Program.cs`、`Gui.cs`、`DesktopIcons_x64.csproj`、`app.manifest` |
| 圖示 | `user.svg`、`user.ico`、`logo.png` |
| 建置 | `dotnet build -c Release` → `build\DesktopIcons_x64.exe` |
| GitHub | `mybobtw/sh-desktop`（private） |
| 文件 | [README.md](../README.md)（GUI、CLI、登錄值、系統需求）、[CHANGELOG.md](CHANGELOG.md)（異動紀錄） |

限制條件：

- 建置與驗證不使用 PowerShell 的任何功能與指令。
- 文件使用正體中文，除 `README.md` 外放在 `docs\`。
- 與 `AGENTS.md` 的落差：使用 C#／.NET SDK（非 MSVC）；未實作排程、系統匣、開機自動啟動、數位簽章。

## UI 提示詞

編號對應下方完整清單。

專案固定規範（`AGENTS.md`）：

- 所有應用程式皆須有完整 GUI。
- 標籤、頁籤、按鈕使用不同色彩。
- 全域字型 `14px`。

### 外觀規格（全自繪）

- #63（12-22 14:27）

  ```text
  UI 視覺與繪圖規格（方案 A：全自繪 + Hit-Test）
  - 單一無邊框分層視窗（`WS_POPUP | WS_CLIPCHILDREN`、`WS_EX_LAYERED`、`UpdateLayeredWindow`），四周預留 `12px` 畫外圍暖琥珀黃半透明光暈。
  - 背景：深海軍藍 `RGB(15, 30, 54)`（`#0F1E36`）微幅漸層、`16px` 圓角、`1px` 邊框 `ARGB(31, 255, 255, 255)`。
  - 配色：主數字/強調 `RGB(255, 209, 102)`（`#FFD166`）、輔助文字 `RGB(203, 213, 225)`（`#CBD5E1`）、折線圖 `RGB(96, 165, 250)`（`#60A5FA`）。
  - 字型：中文標籤/按鈕/說明用 `Microsoft JhengHei UI` `14px`；容量/數值/耗時/座標軸用等寬 `Cascadia Mono`（fallback `Consolas`）`14px`，主摘要釋放容量特例 `24px` 粗體。
  - 繪圖：GDI+ `SmoothingModeAntiAlias`、三層 Bitmap 快取（底圖快取、影格緩衝、單次輸出）、`WM_ERASEBKGND` 回傳 `1`、`SetTimer`（`50ms`–`100ms`）節流、Per-Monitor DPI Aware v2、`WM_DPICHANGED` / `WM_SIZE` 重排、RAII 釋放所有 GDI+ 資源。
  - 互動：自繪 CheckBox/按鈕/折線圖按鈕（`DrawCurve`）+ Hit-Test + 鍵盤（`Tab`/`Space`/`Enter`）+ 拖曳（`WM_NCHITTEST`）+ 系統匣（`Shell_NotifyIconW`，右鍵「顯示視窗 / 立即清理 / 結束」）。
  ```
- #64（12-22 14:27） 只套外觀

### 清晰度與 DPI

- #67（12-22 14:43） 文字不清晰、不可同時執行程式，要防呆及提醒
- #68（12-22 14:45） 目前 DPI ？
- #69（12-22 14:46） set 100 dpi 且不可破壞UI，必要時自行調整邊框大小

### 圖示與 logo

- #6（12-17 12:31） D:\AI-Prg\sh-desktop\user.svg，設成 icon and logo
- #25（12-17 14:09） 這兩個的icon，不對，請修正對應的icon

### 版面、按鈕與頁籤

- #21（12-17 13:32） 要有"全選"，"取消生選"的按鈕
- #28（12-17 14:18） 看不出來有捷徑部份
- #29（12-17 14:23） 全選、取消全選，只針對當下所在的頁韱有作用

### 介面語言

- #9（12-17 12:38） 訊息要改為全英文，且每個參數都要折行
- #10（12-17 12:39） 只有CLI改成英文穴可

### 視窗行為

- #59（12-17 16:06） 為何執行程式時，會閃一下黑視窗
- #60（12-17 16:09） 為避免副作用，那還是還原原來的作法

註：#63 的規格含清理工具的項目（折線圖、釋放容量、系統匣）；依 #64 只套用外觀。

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
