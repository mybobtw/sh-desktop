# DesktopIcons

設定 Windows 桌面圖示（電腦、使用者的文件、網路、資源回收筒、控制台）與檔案副檔名顯示。

- GUI：直接執行，勾選後按「套用」。
- CLI：`DesktopIcons.exe --status | --show <items> | --hide <items>`，`DesktopIcons.exe /?` 看用法。
- 寫入 `HKCU` 登錄值，不需系統管理員權限。

## 建置

```powershell
dotnet build -c Release
```

需要 .NET 8 SDK（目標 `net8.0-windows`、x64）。
