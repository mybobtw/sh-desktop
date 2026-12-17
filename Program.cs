using System.Runtime.InteropServices;
using Microsoft.Win32;

if (args.Length > 0) return MainForm.Cli(args);
MainForm.DetachConsole();
ApplicationConfiguration.Initialize();
Application.Run(new MainForm());
return 0;

// ShownVal: 登錄值等於它時為「顯示」；Default: 值不存在時 Windows 的預設（true = 顯示）
record Item(string Name, string Alias, string Path, string Value, int ShownVal, bool DefaultShown);

class MainForm : Form
{
    const string IconKey = @"Software\Microsoft\Windows\CurrentVersion\Explorer\HideDesktopIcons\NewStartPanel";
    const string AdvKey = @"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
    static readonly Item[] Items =
    {
        new("電腦(M)", "computer", IconKey, "{20D04FE0-3AEA-1069-A2D8-08002B30309D}", 0, false),
        new("使用者的文件(U)", "docs", IconKey, "{59031a47-3f72-44a7-89c5-5595fe6b30ee}", 0, false),
        new("網路(N)", "network", IconKey, "{F02C1A0D-BE21-4350-88B0-7367FC96EF3C}", 0, false),
        new("資源回收筒(R)", "recycle", IconKey, "{645FF040-5081-101B-9F08-00AA002F954E}", 0, true),
        new("控制台(O)", "control", IconKey, "{5399E694-6CE5-4D6C-8FCE-1D8870FDCBA0}", 0, false),
        new("顯示檔案副檔名(E)", "ext", AdvKey, "HideFileExt", 0, false),
    };
    readonly CheckBox[] boxes = new CheckBox[Items.Length];
    readonly Label[] status = new Label[Items.Length];

    [DllImport("shell32.dll")] static extern void SHChangeNotify(int e, int f, nint a, nint b);
    [DllImport("kernel32.dll")] static extern bool FreeConsole();
    public static void DetachConsole() => FreeConsole(); // GUI 模式不佔用主控台

    const string Usage =
        "Usage: DesktopIcons.exe [options]\n" +
        "  (no options)        Open the GUI\n" +
        "  --status, -s        Show current state of all items\n" +
        "  --show <items>      Show items (comma-separated)\n" +
        "  --hide <items>      Hide items (comma-separated)\n" +
        "  --help, -h, -?, /?  Show this help\n" +
        "\n" +
        "Items:\n" +
        "  computer            This PC desktop icon\n" +
        "  docs                User's Files desktop icon\n" +
        "  network             Network desktop icon\n" +
        "  recycle             Recycle Bin desktop icon\n" +
        "  control             Control Panel desktop icon\n" +
        "  ext                 File name extensions (press F5 in open folders to refresh)\n" +
        "  all                 All of the above";

    static object? Raw(Item it) { using var k = Registry.CurrentUser.OpenSubKey(it.Path); return k?.GetValue(it.Value); }
    static bool Has(Item it) => Raw(it) != null;
    static bool Shown(Item it) => Raw(it) is { } v ? Convert.ToInt32(v) == it.ShownVal : it.DefaultShown;

    static void Set(Item it, bool show)
    {
        using var k = Registry.CurrentUser.CreateSubKey(it.Path);
        k.SetValue(it.Value, show ? it.ShownVal : 1 - it.ShownVal, RegistryValueKind.DWord);
    }
    static void Notify() => SHChangeNotify(0x08000000, 0, 0, 0); // SHCNE_ASSOCCHANGED

    // 無參數開 GUI；有參數走 CLI。exit code: 0 成功, 1 參數錯誤
    public static int Cli(string[] a)
    {
        var want = new Dictionary<int, bool>();
        bool status = false;
        for (int n = 0; n < a.Length; n++)
        {
            string o = a[n].ToLowerInvariant();
            if (o is "--help" or "-h" or "-?" or "/?") { Console.WriteLine(Usage); return 0; }
            if (o is "--status" or "-s") { status = true; continue; }
            if (o is not ("--show" or "--hide") || n + 1 >= a.Length) { Console.WriteLine(Usage); return 1; }
            foreach (var t in a[++n].ToLowerInvariant().Split(','))
            {
                int[] idx = t == "all" ? Enumerable.Range(0, Items.Length).ToArray() : new[] { Array.FindIndex(Items, x => x.Alias == t) };
                if (idx[0] < 0) { Console.WriteLine($"Unknown item: {t}\n\n{Usage}"); return 1; }
                foreach (int i in idx) want[i] = o == "--show";
            }
        }
        foreach (var (i, show) in want) Set(Items[i], show);
        if (want.Count > 0) Notify();
        if (status || want.Count == 0)
            foreach (var it in Items) Console.WriteLine($"{it.Alias,-9} {(Shown(it) ? "shown" : "hidden"),-6} {(Has(it) ? "configured" : "default")}");
        return 0;
    }

    void RefreshStatus()
    {
        for (int i = 0; i < Items.Length; i++)
        {
            bool on = Shown(Items[i]), want = boxes[i].Checked;
            status[i].Text = (on ? "顯示中" : "已隱藏") + (Has(Items[i]) ? "·已設定" : "·預設未設定");
            status[i].BackColor = on ? Color.SeaGreen : Color.Gray;
            if (on != want) status[i].Text += "·待套用";
        }
    }

    public MainForm()
    {
        Text = "桌面圖示設定";
        Font = new Font("Microsoft JhengHei UI", 14f, GraphicsUnit.Pixel);
        ClientSize = new Size(440, 380);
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
            var logo = new PictureBox { Image = new Bitmap(png), SizeMode = PictureBoxSizeMode.Zoom, Left = 8, Top = 4, Width = 28, Height = 28, BackColor = Color.SteelBlue };
            Controls.Add(logo);
            logo.BringToFront();
        }

        for (int i = 0; i < Items.Length; i++)
        {
            boxes[i] = new CheckBox { Text = Items[i].Name, Left = 30, Top = 56 + i * 40, Width = 150, Checked = Shown(Items[i]) };
            status[i] = new Label { Left = 180, Top = 54 + i * 40, Width = 230, Height = 28, TextAlign = ContentAlignment.MiddleCenter, ForeColor = Color.White };
            boxes[i].CheckedChanged += (_, _) => RefreshStatus();
            Controls.Add(boxes[i]);
            Controls.Add(status[i]);
        }
        RefreshStatus();

        Button Btn(string t, int x, Color c, EventHandler h)
        {
            var b = new Button { Text = t, Left = x, Top = 325, Width = 100, Height = 36, FlatStyle = FlatStyle.Flat, BackColor = c, ForeColor = Color.White };
            b.FlatAppearance.BorderSize = 0;
            b.Click += h;
            Controls.Add(b);
            return b;
        }
        Btn("確定", 40, Color.SeaGreen, (_, _) => { Apply(); Close(); });
        Btn("套用", 170, Color.DarkOrange, (_, _) => Apply());
        Btn("取消", 300, Color.Firebrick, (_, _) => Close());
    }

    void Apply()
    {
        for (int i = 0; i < Items.Length; i++) Set(Items[i], boxes[i].Checked);
        Notify();
        RefreshStatus();
    }
}
