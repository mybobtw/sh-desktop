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
if (args.Length > 0) return MainForm.Cli(args);
MainForm.DetachConsole();
Application.EnableVisualStyles();
Application.SetCompatibleTextRenderingDefault(false);
Application.Run(new MainForm());
return 0;

// ShownVal: 登錄值等於它時為「顯示」；Default: 值不存在時 Windows 的預設（true = 顯示）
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

// KeyOnly：只看登錄機碼是否存在（Win11 經典右鍵選單）。
// 登錄項目：Path/Value/ShownVal/DefaultShown。桌面捷徑項目：Lnk 不為 null，Target/Args/Icon/Style 描述捷徑
record Item(string Name, string Alias, string Path, string Value, int ShownVal, bool DefaultShown,
    string? Lnk = null, string Target = "", string Args = "", string Icon = "", int Style = 1, bool KeyOnly = false);

// 下拉式選項：登錄 DWORD 值（HKCU\...\Explorer\Advanced）與其可選項
record Opt(string Label, string Cli, int Val);
record Choice(string Name, string Alias, string ValueName, int Default, Opt[] Opts, string Key = @"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced");

class MainForm : Form
{
    const string IconKey = @"Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel";
    // Win11 經典右鍵選單：HKCU 下建立此 CLSID 的 InprocServer32（預設值為空）即啟用，刪除整個 CLSID 機碼即還原
    const string ClassicKey = @"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}";
    const string AdvKey = @"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    static readonly Item[] Items =
    {
        new("電腦(M)", "computer", IconKey, "{20D04FE0-3AEA-1069-A2D8-08002B30309D}", 0, false),
        new("使用者的文件(U)", "docs", IconKey, "{59031a47-3f72-44a7-89c5-5595fe6b30ee}", 0, false),
        new("網路(N)", "network", IconKey, "{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}", 0, false),
        new("資源回收筒(R)", "recycle", IconKey, "{645FF040-5081-101B-9F08-00AA002F954E}", 0, true),
        new("控制台(O)", "control", IconKey, "{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}", 0, false),
        new("顯示檔案副檔名(E)", "ext", AdvKey, "HideFileExt", 0, false),
        new("經典右鍵選單(Win11)", "classicmenu", ClassicKey + @"\InprocServer32", "", 0, false, KeyOnly: true),
        Lnk("顯示桌面(D)", "showdesktop", "顯示桌面.lnk", @"%SystemRoot%\System32\WindowsPowerShell\v1.0\powershell.exe",
            "-NoProfile -WindowStyle Hidden -Command \"(New-Object -ComObject Shell.Application).ToggleDesktop()\"", @"%SystemRoot%\explorer.exe,3", 7),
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
        // 工作列項目。search 與 widgets 受 Windows 保護，一般程式可能寫入被拒
        new("搜尋", "search", "SearchboxTaskbarMode", 2, new Opt[] { new("隱藏", "hidden", 0), new("僅搜尋圖示", "icon", 1), new("搜尋方塊", "box", 2), new("搜尋圖示和標籤", "icon-label", 3) },
            @"Software\Microsoft\Windows\CurrentVersion\Search"),
        new("工作檢視", "task-view", "ShowTaskViewButton", 1, OnOff),
        new("小工具", "widgets", "TaskbarDa", 1, OnOff),
        new("繼續", "resume", "IsEnabled", 1, OnOff),
    };
    static bool TaskbarAvailable => Environment.OSVersion.Version.Build >= 22000;
    static int ChoiceVal(Choice c) { using var k = Registry.CurrentUser.OpenSubKey(c.Key); return k?.GetValue(c.ValueName) is int v ? v : c.Default; }
    static Opt CurOpt(Choice c) { int v = ChoiceVal(c); return c.Opts.FirstOrDefault(o => o.Val == v) ?? c.Opts.First(o => o.Val == c.Default); }
    static void SetChoice(Choice c, int v) { using var k = Registry.CurrentUser.CreateSubKey(c.Key); k.SetValue(c.ValueName, v, RegistryValueKind.DWord); }
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern nint SendMessageTimeout(nint h, int msg, nint w, string l, int f, int t, out nint r);
    static void NotifyTaskbar() => SendMessageTimeout((nint)0xFFFF, 0x1A, 0, "TraySettings", 2, 3000, out _); // WM_SETTINGCHANGE
    readonly ComboBox[] combos = new ComboBox[Choices.Length];
    readonly CheckBox[] boxes = new CheckBox[Items.Length];
    readonly Label[] status = new Label[Items.Length];
    readonly Label summary = new Label { Left = 0, Width = 440, Height = 28, TextAlign = ContentAlignment.MiddleCenter, BackColor = Color.DarkSlateBlue, ForeColor = Color.White };

    [DllImport("shell32.dll")] static extern void SHChangeNotify(int e, int f, nint a, nint b);
    [DllImport("kernel32.dll")] static extern bool FreeConsole();
    public static void DetachConsole() => FreeConsole(); // GUI 模式不佔用主控台

    const string Usage =
        "Usage: DesktopIcons_x64.exe [options]\n" +
        "  (no options)        Open the GUI\n" +
        "  --status, -s        Show current state of all items\n" +
        "  --show <items>      Show items (comma-separated)\n" +
        "  --hide <items>      Hide items (comma-separated)\n" +
        "  --set <name=value>  Set a Windows 11 taskbar option (comma-separated, see below)\n" +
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
        "  search=hidden|icon|box|icon-label   Taskbar search (may be blocked by Windows)\n" +
        "  task-view=on|off                    Task View button\n" +
        "  widgets=on|off                      Widgets button (may be blocked by Windows)\n" +
        "  resume=on|off                       Resume badge notifications\n" +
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
        bool taskbarChanged = false;
        int blocked = 0;
        foreach (var kv in sets)
        {
            if (!TaskbarAvailable) { Console.Error.WriteLine($"{kv.Key.Alias}: not available on this system, skipped"); continue; }
            try { SetChoice(kv.Key, kv.Value); taskbarChanged = true; }
            catch (Exception e) when (e is UnauthorizedAccessException || e is System.Security.SecurityException)
            {
                blocked++;
                Console.Error.WriteLine($"{kv.Key.Alias}: write blocked by Windows (protected setting). Change it in Settings > Personalization > Taskbar (ms-settings:taskbar).");
            }
        }
        if (want.Count > 0 || taskbarChanged) Notify();
        if (taskbarChanged) NotifyTaskbar();
        if (!quiet && (taskbarChanged || want.ContainsKey(Array.FindIndex(Items, x => x.KeyOnly))))
            Console.WriteLine("Restart Explorer (or sign out) for the change to take effect.");
        bool noChange = want.Count == 0 && sets.Count == 0;
        if (blocked > 0) return 4;
        if (status || noChange)
            foreach (var it in Items) Console.WriteLine($"{it.Alias,-12} {(Shown(it) ? "shown" : "hidden"),-6} {(!Available(it) ? "unavailable" : it.Lnk != null ? "shortcut" : Has(it) ? "configured" : "default")}");
        if (status || noChange)
            foreach (var c in Choices) Console.WriteLine($"{c.Alias,-13} {(TaskbarAvailable ? CurOpt(c).Cli : "unavailable")}");
        if (status || noChange)
            Console.WriteLine($"shortcuts enabled: user={LnkCount(false)}/{LnkTotal} all-users={LnkCount(true)}/{LnkTotal}" +
                (LnkCount(false) + LnkCount(true) == 0 ? " (none enabled)" : ""));
        return 0;
    }

    void RefreshStatus()
    {
        for (int i = 0; i < Items.Length; i++)
        {
            bool on = Shown(Items[i]), want = boxes[i].Checked;
            if (!Available(Items[i])) { status[i].Text = Items[i].KeyOnly ? "僅 Windows 11 適用" : "此系統未安裝"; status[i].BackColor = Color.Gray; boxes[i].Enabled = false; continue; }
            status[i].Text = Items[i].KeyOnly ? (on ? "經典選單" : "Win11 預設選單")
                : Items[i].Lnk != null ? (on ? "桌面已有捷徑" : "桌面無捷徑")
                : (on ? "顯示中" : "已隱藏") + (Has(Items[i]) ? "·已設定" : "·預設未設定");
            status[i].BackColor = on ? Color.SeaGreen : Color.Gray;
            if (on != want) status[i].Text += "·待套用";
        }
        int u = LnkCount(false), a = LnkCount(true);
        summary.Text = $"桌面捷徑：目前使用者 {u}/{LnkTotal}．所有使用者 {a}/{LnkTotal}" + (u + a == 0 ? "．尚未啟用任何捷徑" : "");
    }

    public MainForm()
    {
        Text = "桌面圖示設定";
        // 英文版 Server 可能沒有微軟正黑體，依序回退
        string face = new[] { "Microsoft JhengHei UI", "Microsoft JhengHei", "Segoe UI" }
            .FirstOrDefault(n => System.Drawing.FontFamily.Families.Any(f => f.Name == n)) ?? SystemFonts.MessageBoxFont!.Name;
        Font = new Font(face, 14f, GraphicsUnit.Pixel);
        ClientSize = new Size(440, 550);
        FormBorderStyle = FormBorderStyle.FixedDialog;
        MaximizeBox = false;
        StartPosition = FormStartPosition.CenterScreen;

        Controls.Add(new Label
        {
            Text = "勾選要顯示的項目", Left = 0, Top = 0, Width = 440, Height = 36,
            TextAlign = ContentAlignment.MiddleCenter,
            BackColor = Color.SteelBlue, ForeColor = Color.White,
        });

        var asm = System.Reflection.Assembly.GetExecutingAssembly();
        using (var ico = asm.GetManifestResourceStream("user.ico")!) Icon = new Icon(ico);
        using (var png = asm.GetManifestResourceStream("logo.png")!)
        {
            var logo = new PictureBox { Image = new Bitmap(new Bitmap(png)), SizeMode = PictureBoxSizeMode.Zoom, Left = 8, Top = 4, Width = 28, Height = 28, BackColor = Color.SteelBlue };
            Controls.Add(logo);
            logo.BringToFront();
        }

        // 兩個頁籤：桌面圖示（含副檔名）、桌面捷徑；頁籤各用不同色彩
        var tabs = new TabControl { Left = 0, Top = 40, Width = 440, Height = 370, DrawMode = TabDrawMode.OwnerDrawFixed, ItemSize = new Size(125, 32), SizeMode = TabSizeMode.Fixed };
        var pages = new[] { new TabPage("桌面圖示"), new TabPage("桌面捷徑"), new TabPage("工作列") };
        var tabBack = new[] { Color.Goldenrod, Color.SaddleBrown, Color.DarkOliveGreen };
        var tabFore = new[] { Color.Black, Color.White, Color.White };
        tabs.TabPages.AddRange(pages);
        tabs.DrawItem += (_, e) =>
        {
            using var b = new SolidBrush(tabBack[e.Index]);
            e.Graphics.FillRectangle(b, e.Bounds);
            var f = (e.State & DrawItemState.Selected) != 0 ? new Font(Font, FontStyle.Bold) : Font;
            TextRenderer.DrawText(e.Graphics, pages[e.Index].Text, f, e.Bounds, tabFore[e.Index], TextFormatFlags.HorizontalCenter | TextFormatFlags.VerticalCenter);
        };
        Controls.Add(tabs);

        // 捷徑頁籤頂端：範圍選擇
        var rbUser = new RadioButton { Text = "目前使用者", Left = 30, Top = 12, Width = 130, Checked = true };
        var rbAll = new RadioButton { Text = "所有使用者（需系統管理員）", Left = 160, Top = 12, Width = 260 };
        pages[1].Controls.Add(rbUser);
        pages[1].Controls.Add(rbAll);
        EventHandler scopeChanged = (_, _) =>
        {
            AllUsers = rbAll.Checked;
            for (int i = 0; i < Items.Length; i++) if (Items[i].Lnk != null) boxes[i].Checked = Shown(Items[i]);
            RefreshStatus();
        };
        rbUser.CheckedChanged += scopeChanged;

        int[] row = { 0, 0 };
        for (int i = 0; i < Items.Length; i++)
        {
            int t = Items[i].Lnk != null ? 1 : 0, y = (t == 1 ? 50 : 14) + row[t]++ * 40;
            boxes[i] = new CheckBox { Text = Items[i].Name, Left = 30, Top = y, Width = 160, Checked = Shown(Items[i]) };
            status[i] = new Label { Left = 180, Top = y - 2, Width = 230, Height = 28, TextAlign = ContentAlignment.MiddleCenter, ForeColor = Color.White };
            boxes[i].CheckedChanged += (_, _) => RefreshStatus();
            pages[t].Controls.Add(boxes[i]);
            pages[t].Controls.Add(status[i]);
        }
        for (int j = 0; j < Choices.Length; j++)
        {
            var c = Choices[j];
            int y = 12 + j * 36;
            pages[2].Controls.Add(new Label { Text = c.Name, Left = 20, Top = y, Width = 230, Height = 28, TextAlign = ContentAlignment.MiddleLeft });
            combos[j] = new ComboBox { Left = 255, Top = y, Width = 160, DropDownStyle = ComboBoxStyle.DropDownList, Enabled = TaskbarAvailable };
            foreach (var op in c.Opts) combos[j].Items.Add(op.Label);
            combos[j].SelectedIndex = Array.IndexOf(c.Opts, CurOpt(c));
            pages[2].Controls.Add(combos[j]);
        }
        pages[2].Controls.Add(new Label
        {
            Text = TaskbarAvailable ? "變更後需重新啟動檔案總管才會完全生效" : "工作列選項僅 Windows 11 適用",
            Left = 20, Top = 12 + Choices.Length * 36, Width = 400, Height = 28, ForeColor = Color.DimGray,
        });
        summary.Top = 414;
        Controls.Add(summary);
        RefreshStatus();

        Button Btn(string t, int x, int y, Color c, EventHandler h)
        {
            var b = new Button { Text = t, Left = x, Top = y, Width = 100, Height = 36, FlatStyle = FlatStyle.Flat, BackColor = c, ForeColor = Color.White };
            b.FlatAppearance.BorderSize = 0;
            b.Click += h;
            Controls.Add(b);
            return b;
        }
        Btn("全選", 40, 450, Color.Teal, (_, _) => { foreach (var c in tabs.SelectedTab.Controls.OfType<CheckBox>()) if (c.Enabled) c.Checked = true; });
        Btn("取消全選", 170, 450, Color.MediumPurple, (_, _) => { foreach (var c in tabs.SelectedTab.Controls.OfType<CheckBox>()) if (c.Enabled) c.Checked = false; });
        Btn("確定", 40, 500, Color.SeaGreen, (_, _) => { if (Apply()) Close(); });
        Btn("套用", 170, 500, Color.DarkOrange, (_, _) => Apply());
        Btn("取消", 300, 500, Color.Firebrick, (_, _) => Close());
    }

    bool Apply()
    {
        bool classicChanged = false, taskbarChanged = false;
        var blockedNames = new List<string>();
        try
        {
            for (int i = 0; i < Items.Length; i++)
                if ((Items[i].Lnk == null && !Items[i].KeyOnly) || (boxes[i].Enabled && boxes[i].Checked != Shown(Items[i])))
                {
                    if (Items[i].KeyOnly) classicChanged = true;
                    Set(Items[i], boxes[i].Checked);
                }
        }
        catch (Exception e) when (e is UnauthorizedAccessException || (AllUsers && e is System.Runtime.InteropServices.COMException))
        {
            MessageBox.Show("寫入「所有使用者」桌面失敗，可能需要系統管理員權限。\n請以系統管理員身分重新執行本程式，或改選「目前使用者」。\n\n" + e.Message, "權限不足", MessageBoxButtons.OK, MessageBoxIcon.Warning);
            RefreshStatus();
            return false;
        }
        for (int j = 0; j < Choices.Length; j++)
        {
            if (!combos[j].Enabled) continue;
            var opt = Choices[j].Opts[combos[j].SelectedIndex];
            if (opt.Val == ChoiceVal(Choices[j])) continue;
            try { SetChoice(Choices[j], opt.Val); taskbarChanged = true; }
            catch (Exception e) when (e is UnauthorizedAccessException || e is System.Security.SecurityException) { blockedNames.Add(Choices[j].Name); }
        }
        if (blockedNames.Count > 0 && MessageBox.Show("以下項目受 Windows 保護，無法由本程式變更：\n\n  " + string.Join("\n  ", blockedNames) +
                "\n\n請改在「設定 > 個人化 > 工作列」變更。現在開啟該頁面嗎？", "無法寫入", MessageBoxButtons.YesNo, MessageBoxIcon.Warning) == DialogResult.Yes)
            System.Diagnostics.Process.Start("ms-settings:taskbar");
        Notify();
        if (taskbarChanged) NotifyTaskbar();
        RefreshStatus();
        if ((classicChanged || taskbarChanged) && MessageBox.Show("經典右鍵選單／工作列的變更需重新啟動檔案總管才會生效。\n現在重新啟動嗎？（開啟中的資料夾視窗會關閉）", "重新啟動檔案總管",
                MessageBoxButtons.YesNo, MessageBoxIcon.Question) == DialogResult.Yes)
            System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo("cmd.exe", "/c taskkill /f /im explorer.exe & start explorer.exe") { CreateNoWindow = true, UseShellExecute = false });
        return true;
    }
}
