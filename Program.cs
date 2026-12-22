using System.Runtime.InteropServices;
using Microsoft.Win32;

var problem = Env.Check();
if (problem != null)
{
    if (args.Length > 0) { Console.Error.WriteLine("Environment check failed: " + problem.En); return 2; }
    MainForm.DetachConsole();
    MessageBox.Show(problem.Zh, "環境檢查失敗", MessageBoxButtons.OK, MessageBoxIcon.Error);
    return 2;
}
// 單一執行個體（GUI 與 CLI 共用）；只查詢說明或版本的指令不受限
Mutex? mutex = null;
bool infoOnly = args.Any(a => a.ToLowerInvariant() is "--help" or "-h" or "-?" or "/?" or "--version" or "-v");
if (!infoOnly && !SingleInstance.TryAcquire(out mutex))
{
    if (args.Length > 0) { Console.Error.WriteLine("Another instance of DesktopIcons_x64 is already running. Close it and try again."); return 4; }
    MainForm.DetachConsole();
    Application.EnableVisualStyles();
    MessageBox.Show("程式已在執行中，請勿重複開啟。", "桌面圖示設定", MessageBoxButtons.OK, MessageBoxIcon.Information);
    SingleInstance.ShowExisting();
    return 4;
}
using var held = mutex; // 持有到程序結束
if (args.Length > 0) return MainForm.Cli(args);
MainForm.DetachConsole();
Application.EnableVisualStyles();
Application.SetCompatibleTextRenderingDefault(false);
Application.Run(new MainForm());
return 0;

namespace System.Runtime.CompilerServices { static class IsExternalInit { } } // record 所需（net462 無）

// 啟動前環境檢查；不符合則不執行。回傳 null 表示通過
record Problem(string En, string Zh);

static class Env
{
    const int MinBuild = 14393;      // Windows 10 1607 / Server 2016
    const int MinNetRelease = 394802; // .NET Framework 4.6.2

    public static Problem? Check()
    {
        using var nt = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(@"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
        if (!int.TryParse(nt?.GetValue("CurrentBuildNumber") as string, out int build) || build < MinBuild)
            return new Problem($"Windows 10 1607 (build {MinBuild}) / Server 2016 or later is required (found build {build}).",
                    $"需要 Windows 10 1607（build {MinBuild}）/ Server 2016 以上，目前 build 為 {build}。\n請升級作業系統。");
        if (!Environment.Is64BitOperatingSystem)
            return new Problem("A 64-bit Windows is required.", "需要 64 位元 Windows。");
        if (nt?.GetValue("InstallationType") as string == "Server Core")
            return new Problem("Server Core has no desktop shell. Install the Desktop Experience edition.",
                    "Server Core 沒有桌面環境，無法使用。請改用「桌面體驗」版本。");
        using var net = Microsoft.Win32.Registry.LocalMachine.OpenSubKey(@"SOFTWARE\Microsoft\NET Framework Setup\NDP\v4\Full");
        if (!(net?.GetValue("Release") is int rel) || rel < MinNetRelease)
            return new Problem(".NET Framework 4.6.2 or later is required. Install: https://dotnet.microsoft.com/download/dotnet-framework",
                    ".NET Framework 4.6.2 以上為必要元件。\n安裝網址：https://dotnet.microsoft.com/download/dotnet-framework");
        try { using var k = Microsoft.Win32.Registry.CurrentUser.CreateSubKey(@"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced"); }
        catch (Exception e)
        {
            return new Problem("Cannot write HKCU registry: " + e.Message, "無法寫入 HKCU 登錄：" + e.Message);
        }
        return null;
    }
}

static class SingleInstance
{
    [DllImport("user32.dll")] static extern bool IsIconic(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool ShowWindow(IntPtr hwnd, int cmd);
    [DllImport("user32.dll")] static extern IntPtr GetLastActivePopup(IntPtr hwnd);
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr hwnd);

    // 取得具名 mutex；回傳 false 表示已有另一個執行個體
    public static bool TryAcquire(out Mutex? mutex)
    {
        mutex = null;
        try
        {
            mutex = new Mutex(false, @"Local\DesktopIcons_x64");
            if (mutex.WaitOne(0)) return true;
            mutex.Dispose();
            mutex = null;
            return false;
        }
        catch (AbandonedMutexException) { return true; }       // 前一個程序異常結束，視為已取得
        catch (UnauthorizedAccessException) { return false; }  // 另一個執行個體以系統管理員身分執行
    }

    // 還原並帶出既有的主視窗（若它正顯示訊息框，帶出訊息框）
    public static void ShowExisting()
    {
        using var me = System.Diagnostics.Process.GetCurrentProcess();
        foreach (var other in System.Diagnostics.Process.GetProcessesByName(me.ProcessName))
            using (other)
            {
                if (other.Id == me.Id || other.SessionId != me.SessionId) continue;
                var h = other.MainWindowHandle;
                if (h == IntPtr.Zero) continue;
                if (IsIconic(h)) ShowWindow(h, 9); // SW_RESTORE
                SetForegroundWindow(GetLastActivePopup(h));
                return;
            }
    }
}

// ShownVal: 登錄值等於它時為「顯示」；Default: 值不存在時 Windows 的預設（true = 顯示）
// KeyOnly：只看登錄機碼是否存在（Win11 經典右鍵選單）。
// 登錄項目：Path/Value/ShownVal/DefaultShown。桌面捷徑項目：Lnk 不為 null，Target/Args/Icon/Style 描述捷徑
record Item(string Name, string Alias, string Path, string Value, int ShownVal, bool DefaultShown,
    string? Lnk = null, string Target = "", string Args = "", string Icon = "", int Style = 1, bool KeyOnly = false);

// 下拉式選項：登錄 DWORD 值與其可選項。Key 為 null 表示 HKCU\...\Explorer\Advanced；
// MachineFallback：HKCU 沒有值時唯讀參考 HKLM 同一路徑（寫入一律只寫 HKCU）
record Opt(string Label, string Cli, int Val);
record Choice(string Name, string Alias, string ValueName, int Default, Opt[] Opts,
    string? Key = null, bool Win11Only = true, bool MachineFallback = false);

partial class MainForm : Form
{
    const string IconKey = @"Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel";
    // Win11 經典右鍵選單：HKCU 下建立此 CLSID 的 InprocServer32（預設值為空）即啟用，刪除整個 CLSID 機碼即還原
    const string ClassicKey = @"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
    const string AdvKey = @"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    const string ExplorerKey = @"Software\Microsoft\Windows\CurrentVersion\Explorer";
    static readonly Item[] Items =
    {
        new("電腦(M)", "computer", IconKey, "{20D04FE0-3AEA-1069-A2D8-08002B30309D}", 0, false),
        new("使用者的文件(U)", "docs", IconKey, "{59031a47-3f72-44a7-89c5-5595fe6b30ee}", 0, false),
        new("網路(N)", "network", IconKey, "{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}", 0, false),
        new("資源回收筒(R)", "recycle", IconKey, "{645FF040-5081-101B-9F08-00AA002F954E}", 0, true),
        new("控制台(O)", "control", IconKey, "{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}", 0, false),
        new("顯示檔案副檔名(E)", "ext", AdvKey, "HideFileExt", 0, false),
        new("經典右鍵選單(Win11)", "classicmenu", ClassicKey + @"\InprocServer32", "", 0, false, KeyOnly: true),
        Lnk("顯示桌面(D)", "showdesktop", "顯示桌面.lnk", @"%SystemRoot%\explorer.exe",
            "shell:::{3080F90D-D7AD-11D9-BD98-0000947B0257}", @"%SystemRoot%\explorer.exe,-103"),
        Lnk("網路和共用中心(C)", "netcenter", "網路和共用中心.lnk", @"%SystemRoot%\System32\control.exe", "/name Microsoft.NetworkAndSharingCenter", @"%SystemRoot%\System32\netcenter.dll,-1"),
        Lnk("裝置和印表機(P)", "devices", "裝置和印表機.lnk", @"%SystemRoot%\System32\control.exe", "printers", @"%SystemRoot%\System32\DeviceCenter.dll,-1"),
        Lnk("列印管理(T)", "printmgmt", "列印管理.lnk", @"%SystemRoot%\System32\printmanagement.msc", ""),
        Lnk("檔案總管(F)", "explorer", "檔案總管.lnk", @"%SystemRoot%\explorer.exe", ""),
        Lnk("命令提示字元(L)", "cmd", "命令提示字元.lnk", @"%SystemRoot%\System32\cmd.exe", ""),
    };
    static Item Lnk(string name, string alias, string file, string target, string args, string icon = "", int style = 1) =>
        new(name, alias, "", "", 0, false, file, target, args, icon, style);
    static readonly Opt[] OnOff = { new("開啟", "on", 1), new("關閉", "off", 0) };
    static readonly Opt[] Glom = { new("一律", "always", 0), new("工作列已滿時", "full", 1), new("永不", "never", 2) };
    // Windows 11 工作列設定。small-icons 的值 0/2 依網路資料（elevenforum），本機只驗證過 1 = 永不
    static readonly Choice[] Choices =
    {
        new("工作列圖示對齊", "align", "TaskbarAl", 1, new Opt[] { new("靠左", "left", 0), new("置中", "center", 1) }),
        new("合併工作列按鈕並隱藏標籤", "combine", "TaskbarGlomLevel", 0, Glom),
        new("合併其他工作列上的標籤", "combine-other", "MMTaskbarGlomLevel", 0, Glom),
        new("顯示較小的應用程式圖示", "small-icons", "IconSizePreference", 1, new Opt[] { new("一律", "always", 0), new("工作列已滿時", "full", 2), new("永不", "never", 1) }),
        // 工作列項目
        new("工作檢視", "task-view", "ShowTaskViewButton", 1, OnOff),
        new("繼續", "resume", "IsEnabled", 1, OnOff),
        // 檔案總管（所有支援的 Windows 版本）
        new("磁碟機代號位置", "drive-letters", "ShowDriveLettersFirst", 0,
            new Opt[] { new("標籤之後", "after", 0), new("標籤之前", "before", 4), new("僅網路磁碟機在前", "network-first", 1), new("不顯示", "hidden", 2) },
            ExplorerKey, Win11Only: false, MachineFallback: true),
    };
    static bool TaskbarAvailable => Environment.OSVersion.Version.Build >= 22000;
    static bool ChoiceAvailable(Choice c) => !c.Win11Only || TaskbarAvailable;
    static int ChoiceVal(Choice c)
    {
        using var k = Registry.CurrentUser.OpenSubKey(c.Key ?? AdvKey);
        if (k?.GetValue(c.ValueName) is int v) return v;
        if (c.MachineFallback)
        {
            using var m = Registry.LocalMachine.OpenSubKey(c.Key ?? AdvKey);
            if (m?.GetValue(c.ValueName) is int mv) return mv;
        }
        return c.Default;
    }
    static Opt CurOpt(Choice c) { int v = ChoiceVal(c); return c.Opts.FirstOrDefault(o => o.Val == v) ?? c.Opts.First(o => o.Val == c.Default); }
    static void SetChoice(Choice c, int v) { using var k = Registry.CurrentUser.CreateSubKey(c.Key ?? AdvKey); k.SetValue(c.ValueName, v, RegistryValueKind.DWord); }
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern nint SendMessageTimeout(nint h, int msg, nint w, string l, int f, int t, out nint r);
    static void NotifyTaskbar() => SendMessageTimeout((nint)0xFFFF, 0x1A, 0, "TraySettings", 2, 3000, out _); // WM_SETTINGCHANGE
    [DllImport("shell32.dll")] static extern void SHChangeNotify(int e, int f, nint a, nint b);
    [DllImport("kernel32.dll")] static extern bool FreeConsole();
    public static void DetachConsole() => FreeConsole(); // GUI 模式不佔用主控台

    const string Usage =
        "Usage: DesktopIcons_x64.exe [options]\n" +
        "  (no options)        Open the GUI\n" +
        "  --status, -s        Show current state of all items\n" +
        "  --show <items>      Show items (comma-separated)\n" +
        "  --hide <items>      Hide items (comma-separated)\n" +
        "  --set <name=value>  Set an option (comma-separated, see below)\n" +
        "  --version, -v       Show the product version\n" +
        "  --quiet, -q         Suppress hints after a change (errors and --status output are still shown)\n" +
        "  --scope <user|all>  Desktop shortcut scope: current user (default) or all users (needs admin)\n" +
        "  --help, -h, -?, /?  Show this help\n" +
        "\n" +
        "Desktop icon items:\n" +
        "  computer            This PC desktop icon\n" +
        "  docs                User's Files desktop icon\n" +
        "  network             Network desktop icon\n" +
        "  recycle             Recycle Bin desktop icon\n" +
        "  control             Control Panel desktop icon\n" +
        "  ext                 File name extensions (press F5 in open folders to refresh)\n" +
        "  classicmenu         Classic right-click menu on Windows 11 (restart Explorer or sign out to apply)\n" +
        "\n" +
        "Desktop shortcut items (.lnk on the desktop; see --scope):\n" +
        "  showdesktop         Show desktop\n" +
        "  netcenter           Network and Sharing Center\n" +
        "  devices             Devices and Printers\n" +
        "  printmgmt           Print Management (if installed)\n" +
        "  explorer            File Explorer\n" +
        "  cmd                 Command Prompt\n" +
        "\n" +
        "Taskbar options for --set (Windows 11):\n" +
        "  align=left|center                   Taskbar icon alignment\n" +
        "  combine=always|full|never           Combine taskbar buttons and hide labels\n" +
        "  combine-other=always|full|never     Same, for other taskbars\n" +
        "  small-icons=always|full|never       Show smaller taskbar buttons\n" +
        "  task-view=on|off                    Task View button\n" +
        "  resume=on|off                       Resume badge notifications\n" +
        "\n" +
        "File Explorer options for --set (all supported Windows):\n" +
        "  drive-letters=after|before|network-first|hidden\n" +
        "                                      Drive letter position relative to the volume label\n" +
        "\n" +
        "Other:\n" +
        "  all                 All items above\n" +
        "\n" +
        "Examples:\n" +
        "  DesktopIcons_x64.exe --show cmd,explorer\n" +
        "  DesktopIcons_x64.exe --scope all --show devices\n" +
        "  DesktopIcons_x64.exe --set align=center,combine=never\n" +
        "  DesktopIcons_x64.exe --status";

    // 捷徑範圍：false = 目前使用者桌面；true = 所有使用者桌面（C:\Users\Public\Desktop，需系統管理員）
    static bool AllUsers;
    static string LnkPath(Item it, bool all) => System.IO.Path.Combine(Environment.GetFolderPath(
        all ? Environment.SpecialFolder.CommonDesktopDirectory : Environment.SpecialFolder.DesktopDirectory), it.Lnk!);
    static string LnkPath(Item it) => LnkPath(it, AllUsers);
    static int LnkTotal => Items.Count(x => x.Lnk != null);
    static int LnkCount(bool all) => Items.Count(x => x.Lnk != null && File.Exists(LnkPath(x, all)));
    // 捷徑目標在本系統不存在（如未安裝列印管理）則不可用
    static bool Available(Item it) => it.Lnk != null ? File.Exists(Environment.ExpandEnvironmentVariables(it.Target))
        : !it.KeyOnly || Environment.OSVersion.Version.Build >= 22000; // 經典右鍵選單僅 Win11 適用

    static object? Raw(Item it) { using var k = Registry.CurrentUser.OpenSubKey(it.Path); return k?.GetValue(it.Value); }
    static bool Has(Item it) => it.Lnk != null ? File.Exists(LnkPath(it)) : Raw(it) != null;
    static bool Shown(Item it) => it.KeyOnly ? Raw(it) is string : it.Lnk != null ? File.Exists(LnkPath(it)) : Raw(it) is { } v ? Convert.ToInt32(v) == it.ShownVal : it.DefaultShown;

    static void Set(Item it, bool show)
    {
        if (it.KeyOnly)
        {
            if (show) { using var ck = Registry.CurrentUser.CreateSubKey(it.Path); ck.SetValue("", "", RegistryValueKind.String); }
            else Registry.CurrentUser.DeleteSubKeyTree(ClassicKey, false);
            return;
        }
        if (it.Lnk != null)
        {
            string path = LnkPath(it);
            if (!show) { if (File.Exists(path)) File.Delete(path); return; }
            if (!Available(it)) return;
            dynamic sh = Activator.CreateInstance(Type.GetTypeFromProgID("WScript.Shell")!)!;
            dynamic l = sh.CreateShortcut(path);
            l.TargetPath = Environment.ExpandEnvironmentVariables(it.Target);
            l.Arguments = it.Args;
            l.WindowStyle = it.Style;
            string icon = Environment.ExpandEnvironmentVariables(it.Icon);
            if (icon != "" && File.Exists(icon.Substring(0, icon.LastIndexOf(',')))) l.IconLocation = icon; // 圖示檔不存在就用目標預設圖示
            l.Save();
            return;
        }
        using var k = Registry.CurrentUser.CreateSubKey(it.Path);
        k.SetValue(it.Value, show ? it.ShownVal : 1 - it.ShownVal, RegistryValueKind.DWord);
    }
    static void Notify() => SHChangeNotify(0x08000000, 0, 0, 0); // SHCNE_ASSOCCHANGED

    // 無參數開 GUI；有參數走 CLI。exit code: 0 成功, 1 參數錯誤
    public static int Cli(string[] a)
    {
        var want = new Dictionary<int, bool>();
        bool status = false, quiet = false;
        var sets = new Dictionary<Choice, int>();
        for (int n = 0; n < a.Length; n++)
        {
            string o = a[n].ToLowerInvariant();
            if (o is "--help" or "-h" or "-?" or "/?") { Console.WriteLine(Usage); return 0; }
            if (o is "--version" or "-v")
            {
                var ver = (System.Reflection.AssemblyInformationalVersionAttribute)Attribute.GetCustomAttribute(
                    System.Reflection.Assembly.GetExecutingAssembly(), typeof(System.Reflection.AssemblyInformationalVersionAttribute))!;
                Console.WriteLine("DesktopIcons_x64 " + ver.InformationalVersion);
                return 0;
            }
            if (o is "--status" or "-s") { status = true; continue; }
            if (o is "--quiet" or "-q") { quiet = true; continue; }
            if (o == "--set" && n + 1 < a.Length)
            {
                foreach (var pair in a[++n].ToLowerInvariant().Split(','))
                {
                    var kv = pair.Split('=');
                    var c = Choices.FirstOrDefault(x => x.Alias == kv[0]);
                    var op = kv.Length == 2 ? c?.Opts.FirstOrDefault(x => x.Cli == kv[1]) : null;
                    if (c == null || op == null) { Console.WriteLine($"Unknown setting or value: {pair}\n\n{Usage}"); return 1; }
                    sets[c] = op.Val;
                }
                continue;
            }
            if (o == "--scope" && n + 1 < a.Length)
            {
                string v = a[++n].ToLowerInvariant();
                if (v is not ("user" or "all")) { Console.WriteLine(Usage); return 1; }
                AllUsers = v == "all";
                continue;
            }
            if (o is not ("--show" or "--hide") || n + 1 >= a.Length) { Console.WriteLine(Usage); return 1; }
            foreach (var t in a[++n].ToLowerInvariant().Split(','))
            {
                int[] idx = t == "all" ? Enumerable.Range(0, Items.Length).ToArray() : new[] { Array.FindIndex(Items, x => x.Alias == t) };
                if (idx[0] < 0) { Console.WriteLine($"Unknown item: {t}\n\n{Usage}"); return 1; }
                foreach (int i in idx) want[i] = o == "--show";
            }
        }
        foreach (var kv in want)
        {
            if (kv.Value && !Available(Items[kv.Key])) { Console.Error.WriteLine($"{Items[kv.Key].Alias}: not available on this system, skipped"); continue; }
            try { Set(Items[kv.Key], kv.Value); }
            catch (UnauthorizedAccessException)
            {
                Console.Error.WriteLine("Access denied writing to the all-users desktop. Administrator rights are required for --scope all. Run from an elevated prompt.");
                return 3;
            }
            catch (System.Runtime.InteropServices.COMException e) when (AllUsers)
            {
                Console.Error.WriteLine("Cannot write to the all-users desktop (administrator rights may be required): " + e.Message);
                return 3;
            }
        }
        bool choiceChanged = false;
        foreach (var kv in sets)
        {
            if (!ChoiceAvailable(kv.Key)) { Console.Error.WriteLine($"{kv.Key.Alias}: not available on this system, skipped"); continue; }
            SetChoice(kv.Key, kv.Value);
            choiceChanged = true;
        }
        if (want.Count > 0 || choiceChanged) Notify();
        if (choiceChanged) NotifyTaskbar();
        if (!quiet && (choiceChanged || want.ContainsKey(Array.FindIndex(Items, x => x.KeyOnly))))
            Console.WriteLine("Restart Explorer (or sign out) for the change to take effect.");
        bool noChange = want.Count == 0 && sets.Count == 0;
        if (status || noChange)
            foreach (var it in Items) Console.WriteLine($"{it.Alias,-12} {(Shown(it) ? "shown" : "hidden"),-6} {(!Available(it) ? "unavailable" : it.Lnk != null ? "shortcut" : Has(it) ? "configured" : "default")}");
        if (status || noChange)
            foreach (var c in Choices) Console.WriteLine($"{c.Alias,-13} {(ChoiceAvailable(c) ? CurOpt(c).Cli : "unavailable")}");
        if (status || noChange)
            Console.WriteLine($"shortcuts enabled: user={LnkCount(false)}/{LnkTotal} all-users={LnkCount(true)}/{LnkTotal}" +
                (LnkCount(false) + LnkCount(true) == 0 ? " (none enabled)" : ""));
        return 0;
    }
}
