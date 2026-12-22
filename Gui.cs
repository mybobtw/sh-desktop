// 自繪介面：單一無邊框分層視窗，全部以 GDI+ 繪製並自行做命中測試。
// 注意：CLI 也會執行 MainForm 的靜態初始化，因此這裡不放任何靜態的 Font/Brush/Bitmap/FontFamily，
// 靜態成員也不得依賴 Items/Choices。
using System.Drawing.Drawing2D;
using System.Drawing.Imaging;
using System.Drawing.Text;
using System.Runtime.InteropServices;

// 版面尺寸（邏輯像素）與配色
static class Theme
{
    // 介面固定以 100 DPI 繪製，不隨螢幕 DPI 改變
    public const int FixedDpi = 100;
    // Margin 需大於光暈外緣（13），才不會被視窗邊界裁掉
    public const int Margin = 14, CardW = 500, CardH = 488, HeaderH = 48, OptionH = 30;

    public static readonly Color Navy = Color.FromArgb(15, 30, 54);
    public static readonly Color CardTop = Color.FromArgb(20, 38, 66);
    public static readonly Color Line = Color.FromArgb(31, 255, 255, 255);
    public static readonly Color Panel = Color.FromArgb(10, 255, 255, 255);
    public static readonly Color Amber = Color.FromArgb(255, 209, 102);
    public static readonly Color Label = Color.FromArgb(203, 213, 225);
    public static readonly Color Muted = Color.FromArgb(148, 163, 184);
    public static readonly Color Blue = Color.FromArgb(96, 165, 250);
    public static readonly Color Purple = Color.FromArgb(167, 139, 250);
    public static readonly Color Popup = Color.FromArgb(22, 41, 74);
    public static readonly Color SummaryText = Color.FromArgb(219, 234, 254);
    public static readonly Color Glow = Color.FromArgb(255, 176, 60);

    public static readonly Color SelectAll = Color.FromArgb(3, 105, 161);
    public static readonly Color ClearAll = Color.FromArgb(71, 85, 105);
    public static readonly Color Ok = Color.FromArgb(21, 128, 61);
    public static readonly Color ApplyBack = Color.FromArgb(194, 65, 12);
    public static readonly Color Cancel = Color.FromArgb(185, 28, 28);

    public static readonly Color ChipOnBack = Color.FromArgb(60, 52, 211, 153);
    public static readonly Color ChipOnText = Color.FromArgb(110, 231, 183);
    public static readonly Color ChipOffBack = Color.FromArgb(28, 203, 213, 225);
    public static readonly Color ChipPendingBack = Color.FromArgb(48, 255, 209, 102);
    public static readonly Color ChipNoneBack = Color.FromArgb(14, 255, 255, 255);

    // 停用狀態：透明度乘以 0.42
    public static Color Fade(Color c, bool enabled) => enabled ? c : Color.FromArgb((int)(c.A * 0.42f), c);

    // 圓角矩形路徑
    public static GraphicsPath Round(RectangleF r, float radius)
    {
        float d = Math.Min(radius * 2, Math.Min(r.Width, r.Height));
        var p = new GraphicsPath();
        p.AddArc(r.X, r.Y, d, d, 180, 90);
        p.AddArc(r.Right - d, r.Y, d, d, 270, 90);
        p.AddArc(r.Right - d, r.Bottom - d, d, d, 0, 90);
        p.AddArc(r.X, r.Bottom - d, d, d, 90, 90);
        p.CloseFigure();
        return p;
    }

    public static void Fill(Graphics g, Color c, RectangleF r, float radius)
    {
        using var p = Round(r, radius);
        using var b = new SolidBrush(c);
        g.FillPath(b, p);
    }

    // 1 像素邊框：內縮半個像素，讓線條落在整數像素上
    public static void Border(Graphics g, Color c, RectangleF r, float radius) =>
        Stroke(g, c, 1, new RectangleF(r.X + 0.5f, r.Y + 0.5f, r.Width - 1, r.Height - 1), radius);

    public static void Stroke(Graphics g, Color c, float width, RectangleF r, float radius)
    {
        using var p = Round(r, radius);
        using var pen = new Pen(c, width);
        g.DrawPath(pen, p);
    }

    // 依序嘗試字型名稱（用建構子查詢，不受系統語系的字型在地化名稱影響）
    public static FontFamily Family(params string[] names)
    {
        foreach (var n in names)
        {
            try { return new FontFamily(n); }
            catch (ArgumentException) { }
        }
        return new FontFamily(GenericFontFamilies.SansSerif);
    }
}

static class Native
{
    [StructLayout(LayoutKind.Sequential)] public struct POINT { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)] public struct SIZE { public int Cx, Cy; }
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential, Pack = 1)] public struct BLENDFUNCTION { public byte Op, Flags, Alpha, Format; }
    [StructLayout(LayoutKind.Sequential)]
    public struct BITMAPINFOHEADER
    {
        public int Size, Width, Height;
        public short Planes, BitCount;
        public int Compression, SizeImage, XPelsPerMeter, YPelsPerMeter, ClrUsed, ClrImportant;
    }

    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int cx, int cy, uint flags);
    [DllImport("user32.dll")]
    public static extern bool UpdateLayeredWindow(IntPtr hwnd, IntPtr hdcDst, IntPtr pptDst, ref SIZE size,
        IntPtr hdcSrc, ref POINT pptSrc, int key, ref BLENDFUNCTION blend, int flags);
    [DllImport("gdi32.dll")] public static extern IntPtr CreateCompatibleDC(IntPtr hdc);
    [DllImport("gdi32.dll")] public static extern bool DeleteDC(IntPtr hdc);
    [DllImport("gdi32.dll")] public static extern IntPtr SelectObject(IntPtr hdc, IntPtr obj);
    [DllImport("gdi32.dll")] public static extern bool DeleteObject(IntPtr obj);
    [DllImport("gdi32.dll")]
    public static extern IntPtr CreateDIBSection(IntPtr hdc, ref BITMAPINFOHEADER bmi, uint usage, out IntPtr bits, IntPtr section, uint offset);
}

// 影格緩衝：記憶體 DC + 由上而下的 32bpp DIBSection，並以 PArgb Bitmap 包裝供 GDI+ 繪圖
sealed class Surface : IDisposable
{
    public IntPtr Dc { get; private set; }
    IntPtr dib, old;
    public Bitmap Frame { get; }

    public Surface(int width, int height)
    {
        var bmi = new Native.BITMAPINFOHEADER { Size = 40, Width = width, Height = -height, Planes = 1, BitCount = 32 };
        Dc = Native.CreateCompatibleDC(IntPtr.Zero);
        dib = Native.CreateDIBSection(Dc, ref bmi, 0, out IntPtr bits, IntPtr.Zero, 0);
        if (dib == IntPtr.Zero)
        {
            Native.DeleteDC(Dc);
            throw new InvalidOperationException("CreateDIBSection failed");
        }
        old = Native.SelectObject(Dc, dib);
        Frame = new Bitmap(width, height, width * 4, PixelFormat.Format32bppPArgb, bits);
    }

    public void Dispose()
    {
        if (Dc == IntPtr.Zero) return;
        Frame.Dispose();
        Native.SelectObject(Dc, old);
        Native.DeleteObject(dib);
        Native.DeleteDC(Dc);
        Dc = dib = old = IntPtr.Zero;
    }
}

enum WidgetKind { Minimize, Close, Tab, Radio, Check, Drop, SelectAll, ClearAll, Ok, Apply, Cancel }

// 自繪控制項：只記錄種類、索引、所屬頁籤（-1 = 每頁都有）與位置（邏輯像素，以卡片左上角為原點）
sealed class Widget
{
    public readonly WidgetKind Kind;
    public readonly int Index, Tab;
    public readonly RectangleF Bounds;
    public readonly string Text;
    public Widget(WidgetKind kind, int index, int tab, RectangleF bounds, string text = "")
    {
        Kind = kind; Index = index; Tab = tab; Bounds = bounds; Text = text;
    }
    public bool Focusable => Kind != WidgetKind.Minimize && Kind != WidgetKind.Close;
}

partial class MainForm : Form
{
    static readonly string[] TabNames = { "桌面圖示", "桌面捷徑", "工作列／檔案總管" };

    // 狀態
    int tab;
    readonly bool[] want = new bool[Items.Length];
    readonly bool[] avail = new bool[Items.Length];
    readonly string[] statusText = new string[Items.Length];
    readonly int[] chip = new int[Items.Length]; // 0 關、1 開、2 待套用、3 不可用
    readonly int[] sel = new int[Choices.Length];
    string summaryText = "";
    int openDrop = -1, highlight, pressOption = -1;
    Widget? hover, press, focus;
    bool keyboard; // 只有使用過鍵盤才畫焦點框

    // 繪圖資源
    readonly List<Widget> widgets = new List<Widget>();
    Surface? surface;
    Bitmap? baseFrame, logo;
    float scale = 1;
    FontFamily? uiFamily, monoFamily;
    Font? uiFont, uiBold, monoFont, monoBold;

    public MainForm()
    {
        Text = "桌面圖示設定";
        FormBorderStyle = FormBorderStyle.None;
        AutoScaleMode = AutoScaleMode.None;
        StartPosition = FormStartPosition.Manual;
        ShowInTaskbar = true;
        SetStyle(ControlStyles.AllPaintingInWmPaint | ControlStyles.UserPaint | ControlStyles.Opaque, true);

        var asm = System.Reflection.Assembly.GetExecutingAssembly();
        using (var ico = asm.GetManifestResourceStream("user.ico")!) Icon = new Icon(ico);
        using (var png = asm.GetManifestResourceStream("logo.png")!)
        using (var source = new Bitmap(png))
            logo = new Bitmap(source);

        for (int i = 0; i < Items.Length; i++) { want[i] = Shown(Items[i]); avail[i] = true; statusText[i] = ""; }
        for (int j = 0; j < Choices.Length; j++) sel[j] = Array.IndexOf(Choices[j].Opts, CurOpt(Choices[j]));
        BuildWidgets();
        RefreshStatus();
    }

    protected override ImeMode DefaultImeMode => ImeMode.Disable;

    protected override CreateParams CreateParams
    {
        get
        {
            var cp = base.CreateParams;
            // 去掉標題列與外框，保留系統功能表與最小化；WS_POPUP + WS_EX_LAYERED
            cp.Style = (cp.Style & ~0x00CF0000) | unchecked((int)0x80000000) | 0x00080000 | 0x00020000;
            cp.ExStyle |= 0x00080000;
            return cp;
        }
    }

    // 清單順序即鍵盤 Tab 順序：頁籤、內容、按鈕
    void BuildWidgets()
    {
        void Add(WidgetKind k, int index, int page, float x, float y, float w, float h, string text = "") =>
            widgets.Add(new Widget(k, index, page, new RectangleF(x, y, w, h), text));

        Add(WidgetKind.Minimize, 0, -1, 420, 8, 32, 32);
        Add(WidgetKind.Close, 0, -1, 456, 8, 32, 32);
        for (int t = 0; t < TabNames.Length; t++) Add(WidgetKind.Tab, t, -1, 20 + t * 157, 58, 146, 32, TabNames[t]);
        Add(WidgetKind.Radio, 0, 1, 32, 114, 120, 30, "目前使用者");
        Add(WidgetKind.Radio, 1, 1, 170, 114, 290, 30, "所有使用者（需系統管理員）");
        int[] row = { 0, 0 };
        for (int i = 0; i < Items.Length; i++)
        {
            int t = Items[i].Lnk != null ? 1 : 0, y = (t == 1 ? 148 : 110) + row[t]++ * 38;
            Add(WidgetKind.Check, i, t, 32, y + 4, 196, 30, Items[i].Name);
        }
        for (int j = 0; j < Choices.Length; j++) Add(WidgetKind.Drop, j, 2, 268, 104 + j * 35, 200, 30);
        Add(WidgetKind.SelectAll, 0, -1, 20, 436, 76, 36, "全選");
        Add(WidgetKind.ClearAll, 0, -1, 104, 436, 88, 36, "取消全選");
        Add(WidgetKind.Ok, 0, -1, 232, 436, 76, 36, "確定");
        Add(WidgetKind.Apply, 0, -1, 318, 436, 76, 36, "套用");
        Add(WidgetKind.Cancel, 0, -1, 404, 436, 76, 36, "取消");
    }

    bool InView(Widget w) => w.Tab < 0 || w.Tab == tab;

    bool IsEnabled(Widget w) => w.Kind switch
    {
        WidgetKind.Check => avail[w.Index],
        WidgetKind.Drop => ChoiceAvailable(Choices[w.Index]),
        WidgetKind.SelectAll or WidgetKind.ClearAll => tab != 2,
        _ => true,
    };

    Widget TabWidget(int t) => widgets.First(w => w.Kind == WidgetKind.Tab && w.Index == t);

    void RefreshStatus()
    {
        for (int i = 0; i < Items.Length; i++)
        {
            bool on = Shown(Items[i]), want = this.want[i];
            if (!Available(Items[i])) { statusText[i] = Items[i].KeyOnly ? "僅 Windows 11 適用" : "此系統未安裝"; chip[i] = 3; avail[i] = false; continue; }
            statusText[i] = Items[i].KeyOnly ? (on ? "經典選單" : "Win11 預設選單")
                : Items[i].Lnk != null ? (on ? "桌面已有捷徑" : "桌面無捷徑")
                : (on ? "顯示中" : "已隱藏") + (Has(Items[i]) ? "·已設定" : "·預設未設定");
            chip[i] = on ? 1 : 0;
            if (on != want) { statusText[i] += "·待套用"; chip[i] = 2; }
        }
        int u = LnkCount(false), a = LnkCount(true);
        summaryText = $"桌面捷徑：目前使用者 {u}/{LnkTotal}．所有使用者 {a}/{LnkTotal}" + (u + a == 0 ? "．尚未啟用任何捷徑" : "");
        Render();
    }

    bool Apply()
    {
        bool classicChanged = false, choiceChanged = false;
        try
        {
            for (int i = 0; i < Items.Length; i++)
                if ((Items[i].Lnk == null && !Items[i].KeyOnly) || (avail[i] && want[i] != Shown(Items[i])))
                {
                    if (Items[i].KeyOnly) classicChanged = true;
                    Set(Items[i], want[i]);
                }
        }
        catch (Exception e) when (e is UnauthorizedAccessException || (AllUsers && e is System.Runtime.InteropServices.COMException))
        {
            MessageBox.Show(this, "寫入「所有使用者」桌面失敗，可能需要系統管理員權限。\n請以系統管理員身分重新執行本程式，或改選「目前使用者」。\n\n" + e.Message, "權限不足", MessageBoxButtons.OK, MessageBoxIcon.Warning);
            RefreshStatus();
            return false;
        }
        for (int j = 0; j < Choices.Length; j++)
        {
            if (!ChoiceAvailable(Choices[j])) continue;
            var opt = Choices[j].Opts[sel[j]];
            if (opt.Val == ChoiceVal(Choices[j])) continue;
            SetChoice(Choices[j], opt.Val);
            choiceChanged = true;
        }
        Notify();
        if (choiceChanged) NotifyTaskbar();
        RefreshStatus();
        if ((classicChanged || choiceChanged) && MessageBox.Show(this, "經典右鍵選單／工作列／磁碟機代號的變更需重新啟動檔案總管才會生效。\n現在重新啟動嗎？（開啟中的資料夾視窗會關閉）", "重新啟動檔案總管",
                MessageBoxButtons.YesNo, MessageBoxIcon.Question) == DialogResult.Yes)
            System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo("cmd.exe", "/c taskkill /f /im explorer.exe & start explorer.exe") { CreateNoWindow = true, UseShellExecute = false });
        return true;
    }

    void SetTab(int t)
    {
        tab = t;
        openDrop = -1;
        pressOption = -1;
        hover = press = null;
        if (focus != null && (!InView(focus) || focus.Kind == WidgetKind.Tab || !IsEnabled(focus))) focus = TabWidget(t);
        Render();
    }

    // 範圍改變時只重設捷徑項目的勾選
    void SetScope(bool all)
    {
        if (AllUsers == all) return;
        AllUsers = all;
        for (int i = 0; i < Items.Length; i++) if (Items[i].Lnk != null) want[i] = Shown(Items[i]);
        RefreshStatus();
    }

    void Activate(Widget w)
    {
        if (!IsEnabled(w)) return;
        switch (w.Kind)
        {
            case WidgetKind.Minimize: WindowState = FormWindowState.Minimized; break;
            case WidgetKind.Close:
            case WidgetKind.Cancel: Close(); break;
            case WidgetKind.Tab: SetTab(w.Index); break;
            case WidgetKind.Radio: SetScope(w.Index == 1); Render(); break;
            case WidgetKind.Check: want[w.Index] = !want[w.Index]; RefreshStatus(); break;
            case WidgetKind.Drop: openDrop = w.Index; highlight = sel[w.Index]; Render(); break;
            case WidgetKind.SelectAll:
            case WidgetKind.ClearAll:
                foreach (var c in widgets)
                    if (c.Kind == WidgetKind.Check && c.Tab == tab && avail[c.Index]) want[c.Index] = w.Kind == WidgetKind.SelectAll;
                RefreshStatus();
                break;
            case WidgetKind.Ok: if (Apply()) Close(); break;
            case WidgetKind.Apply: Apply(); break;
        }
    }

    // ---- 繪圖 ----

    void Rebuild(int dpi)
    {
        scale = dpi / 96f;
        int width = (int)Math.Ceiling((Theme.CardW + 2 * Theme.Margin) * scale);
        int height = (int)Math.Ceiling((Theme.CardH + 2 * Theme.Margin) * scale);
        DisposeDrawing();
        uiFamily = Theme.Family("Microsoft JhengHei UI", "Microsoft JhengHei", "Segoe UI", SystemFonts.MessageBoxFont!.Name);
        monoFamily = Theme.Family("Cascadia Mono", "Consolas");
        float px = 14 * scale;
        uiFont = new Font(uiFamily, px, FontStyle.Regular, GraphicsUnit.Pixel);
        uiBold = new Font(uiFamily, px, FontStyle.Bold, GraphicsUnit.Pixel);
        monoFont = new Font(monoFamily, px, FontStyle.Regular, GraphicsUnit.Pixel);
        monoBold = new Font(monoFamily, px, FontStyle.Bold, GraphicsUnit.Pixel);
        baseFrame = BuildBase(width, height);
        surface = new Surface(width, height);
        Size = new Size(width, height);
    }

    // 底圖快取：外圍暖琥珀光暈 + 卡片
    Bitmap BuildBase(int width, int height)
    {
        var bmp = new Bitmap(width, height, PixelFormat.Format32bppPArgb);
        using var g = Graphics.FromImage(bmp);
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.PixelOffsetMode = PixelOffsetMode.Half;
        var card = R(new RectangleF(0, 0, Theme.CardW, Theme.CardH));
        for (int i = 12; i >= 1; i--)
        {
            float t = 1 - (i - 1) / 12f;
            var ring = card;
            ring.Inflate(i * scale, i * scale);
            Theme.Stroke(g, Color.FromArgb((int)(46 * t * t + 2), Theme.Glow), 2 * scale, ring, (16 + i) * scale);
        }
        using (var path = Theme.Round(card, 16 * scale))
        using (var fill = new LinearGradientBrush(new RectangleF(card.X, card.Y - 1, card.Width, card.Height + 2), Theme.CardTop, Theme.Navy, LinearGradientMode.Vertical))
            g.FillPath(fill, path);
        Theme.Border(g, Theme.Line, card, 16 * scale);
        return bmp;
    }

    // 邏輯座標（卡片原點）轉為視窗實際像素，四邊都對齊整數像素
    RectangleF R(RectangleF r) => RectangleF.FromLTRB(Snap((r.Left + Theme.Margin) * scale), Snap((r.Top + Theme.Margin) * scale),
        Snap((r.Right + Theme.Margin) * scale), Snap((r.Bottom + Theme.Margin) * scale));
    static float Snap(float v) => (float)Math.Floor(v + 0.5f);
    RectangleF R(float x, float y, float w, float h) => R(new RectangleF(x, y, w, h));

    void DrawFrame()
    {
        if (surface == null || baseFrame == null) return;
        using var g = Graphics.FromImage(surface.Frame);
        var all = new Rectangle(0, 0, surface.Frame.Width, surface.Frame.Height);
        g.CompositingMode = CompositingMode.SourceCopy;
        g.InterpolationMode = InterpolationMode.NearestNeighbor;
        g.PixelOffsetMode = PixelOffsetMode.Half;
        g.DrawImage(baseFrame, all, all, GraphicsUnit.Pixel);
        g.CompositingMode = CompositingMode.SourceOver;
        g.InterpolationMode = InterpolationMode.HighQualityBicubic;
        g.SmoothingMode = SmoothingMode.AntiAlias;
        g.TextRenderingHint = TextRenderingHint.AntiAliasGridFit;

        // 標題列
        Theme.Fill(g, Color.FromArgb(226, 232, 240), R(14, 8, 32, 32), 16 * scale);
        g.DrawImage(logo!, R(18, 12, 24, 24));
        DrawLabel(g, "桌面圖示設定", R(54, 0, 100, Theme.HeaderH), Color.White, true);
        DrawLabel(g, "勾選要顯示的項目", R(156, 0, 250, Theme.HeaderH), Theme.Muted);
        using (var line = new SolidBrush(Theme.Line)) g.FillRectangle(line, R(0, Theme.HeaderH, Theme.CardW, 1));

        // 內容面板
        var panel = R(20, 98, 460, 290);
        Theme.Fill(g, Theme.Panel, panel, 12 * scale);
        Theme.Border(g, Theme.Line, panel, 12 * scale);

        foreach (var w in widgets)
            if (InView(w)) DrawWidget(g, w);

        if (tab == 0 || tab == 1)
            foreach (var w in widgets)
                if (w.Kind == WidgetKind.Check && w.Tab == tab) DrawChip(g, w);
        if (tab == 2)
        {
            for (int j = 0; j < Choices.Length; j++) DrawLabel(g, Choices[j].Name, R(32, 104 + j * 35, 230, 30), Theme.Fade(Theme.Label, ChoiceAvailable(Choices[j])));
            DrawLabel(g, TaskbarAvailable ? "變更後需重新啟動檔案總管才會完全生效" : "工作列選項僅 Windows 11 適用", R(32, 104 + Choices.Length * 35, 436, 30), Theme.Muted);
        }

        var pill = R(20, 396, 460, 28);
        Theme.Fill(g, Color.FromArgb(38, Theme.Blue), pill, 14 * scale);
        DrawLabel(g, summaryText, pill, Theme.SummaryText, false, true, Theme.Amber);

        if (keyboard && focus != null && InView(focus))
        {
            var ring = R(focus.Bounds);
            ring.Inflate(2.5f * scale, 2.5f * scale);
            Theme.Stroke(g, Color.White, 3 * scale, ring, 10 * scale);
        }

        if (openDrop >= 0) DrawPopup(g);
    }

    void DrawWidget(Graphics g, Widget w)
    {
        var r = R(w.Bounds);
        bool enabled = IsEnabled(w), over = enabled && hover == w && openDrop < 0, down = over && press == w;
        switch (w.Kind)
        {
            case WidgetKind.Minimize:
            case WidgetKind.Close:
            {
                if (over) Theme.Fill(g, w.Kind == WidgetKind.Close ? Theme.Cancel : Color.FromArgb(40, 255, 255, 255), r, 8 * scale);
                using var pen = new Pen(over ? Color.White : Theme.Label, 1.5f * scale);
                float cx = r.X + r.Width / 2, cy = r.Y + r.Height / 2, d = 5 * scale;
                if (w.Kind == WidgetKind.Minimize) g.DrawLine(pen, cx - d, cy, cx + d, cy);
                else { g.DrawLine(pen, cx - d, cy - d, cx + d, cy + d); g.DrawLine(pen, cx - d, cy + d, cx + d, cy - d); }
                break;
            }
            case WidgetKind.Tab:
            {
                var c = w.Index == 0 ? Theme.Amber : w.Index == 1 ? Theme.Blue : Theme.Purple;
                bool selected = w.Index == tab;
                Theme.Fill(g, selected ? c : Color.FromArgb(40, c), r, 8 * scale);
                if (!selected) Overlay(g, r, over, down);
                DrawLabel(g, w.Text, r, selected ? Theme.Navy : c, selected, true, colouredFill: selected);
                break;
            }
            case WidgetKind.Radio:
            {
                var dot = new RectangleF(r.X, r.Y + Snap((r.Height - Snap(18 * scale)) / 2), Snap(18 * scale), Snap(18 * scale));
                using (var pen = new Pen(over ? Color.White : Theme.Label, 1.5f * scale)) g.DrawEllipse(pen, dot);
                if (AllUsers == (w.Index == 1))
                {
                    dot.Inflate(-4.5f * scale, -4.5f * scale);
                    using var b = new SolidBrush(Theme.Amber);
                    g.FillEllipse(b, dot);
                }
                DrawLabel(g, w.Text, new RectangleF(r.X + 26 * scale, r.Y, r.Width - 26 * scale, r.Height), Theme.Label);
                break;
            }
            case WidgetKind.Check:
            {
                var box = new RectangleF(r.X, r.Y + Snap((r.Height - Snap(18 * scale)) / 2), Snap(18 * scale), Snap(18 * scale));
                if (want[w.Index])
                {
                    Theme.Fill(g, Theme.Fade(Theme.Amber, enabled), box, 4 * scale);
                    using var pen = new Pen(Theme.Navy, 2.4f * scale) { StartCap = LineCap.Round, EndCap = LineCap.Round, LineJoin = LineJoin.Round };
                    g.DrawLines(pen, new[]
                    {
                        new PointF(box.X + 4 * scale, box.Y + 9 * scale),
                        new PointF(box.X + 7.5f * scale, box.Y + 12.5f * scale),
                        new PointF(box.X + 14 * scale, box.Y + 5.5f * scale),
                    });
                }
                else Theme.Stroke(g, Theme.Fade(over ? Color.White : Theme.Label, enabled), 1.5f * scale, box, 4 * scale);
                DrawLabel(g, w.Text, new RectangleF(r.X + 26 * scale, r.Y, r.Width - 26 * scale, r.Height), Theme.Fade(Theme.Label, enabled));
                break;
            }
            case WidgetKind.Drop:
            {
                Theme.Fill(g, Theme.Fade(Color.FromArgb(24, Theme.Blue), enabled), r, 8 * scale);
                Overlay(g, r, over, down);
                Theme.Border(g, Theme.Fade(Theme.Blue, enabled), r, 8 * scale);
                DrawLabel(g, Choices[w.Index].Opts[sel[w.Index]].Label, new RectangleF(r.X + 10 * scale, r.Y, r.Width - 34 * scale, r.Height), Theme.Fade(Theme.Amber, enabled));
                using var pen = new Pen(Theme.Fade(Theme.Blue, enabled), 1.8f * scale);
                float cx = r.Right - 16 * scale, cy = r.Y + r.Height / 2;
                g.DrawLines(pen, new[] { new PointF(cx - 5 * scale, cy - 2.5f * scale), new PointF(cx, cy + 2.5f * scale), new PointF(cx + 5 * scale, cy - 2.5f * scale) });
                break;
            }
            default:
            {
                var c = w.Kind == WidgetKind.SelectAll ? Theme.SelectAll : w.Kind == WidgetKind.ClearAll ? Theme.ClearAll
                    : w.Kind == WidgetKind.Ok ? Theme.Ok : w.Kind == WidgetKind.Apply ? Theme.ApplyBack : Theme.Cancel;
                Theme.Fill(g, Theme.Fade(c, enabled), r, 8 * scale);
                Overlay(g, r, over, down);
                DrawLabel(g, w.Text, r, Theme.Fade(Color.White, enabled), false, true, colouredFill: true);
                break;
            }
        }
    }

    // 滑鼠停留變亮、按下變暗
    void Overlay(Graphics g, RectangleF r, bool over, bool down)
    {
        if (over) Theme.Fill(g, down ? Color.FromArgb(60, 0, 0, 0) : Color.FromArgb(28, 255, 255, 255), r, 8 * scale);
    }

    void DrawChip(Graphics g, Widget w)
    {
        int i = w.Index;
        var r = R(238, w.Bounds.Y - 4 + 6, 230, 26);
        var back = chip[i] == 1 ? Theme.ChipOnBack : chip[i] == 0 ? Theme.ChipOffBack : chip[i] == 2 ? Theme.ChipPendingBack : Theme.ChipNoneBack;
        var fore = chip[i] == 1 ? Theme.ChipOnText : chip[i] == 0 ? Theme.Label : chip[i] == 2 ? Theme.Amber : Theme.Muted;
        Theme.Fill(g, back, r, 13 * scale);
        DrawLabel(g, statusText[i], r, fore, false, true, colouredFill: true);
    }

    RectangleF PopupBounds()
    {
        var d = widgets.First(w => w.Kind == WidgetKind.Drop && w.Index == openDrop).Bounds;
        return new RectangleF(d.X, d.Bottom + 2, d.Width, Theme.OptionH * Choices[openDrop].Opts.Length + 8);
    }

    void DrawPopup(Graphics g)
    {
        var p = PopupBounds();
        Theme.Fill(g, Theme.Popup, R(p), 8 * scale);
        Theme.Border(g, Theme.Blue, R(p), 8 * scale);
        var opts = Choices[openDrop].Opts;
        for (int k = 0; k < opts.Length; k++)
        {
            var row = R(p.X + 4, p.Y + 4 + k * Theme.OptionH, p.Width - 8, Theme.OptionH);
            if (k == highlight) Theme.Fill(g, Color.FromArgb(70, Theme.Blue), row, 6 * scale);
            DrawLabel(g, opts[k].Label, new RectangleF(row.X + 6 * scale, row.Y, row.Width - 6 * scale, row.Height), k == sel[openDrop] ? Theme.Amber : Theme.Label);
        }
    }

    // 同一字型、同一顏色的一段文字（net462 無 ValueTuple）
    sealed class Run
    {
        public readonly string Text;
        public readonly Font Font;
        public readonly bool Number;
        public Run(string text, Font font, bool number) { Text = text; Font = font; Number = number; }
    }

    // ASCII 段落用等寬字型（不含中文字形），其餘用介面字型，依基線對齊。number 不為 null 時數字與斜線另用該色
    void DrawLabel(Graphics g, string text, RectangleF r, Color color, bool bold = false, bool center = false, Color? number = null, bool colouredFill = false)
    {
        var ui = bold ? uiBold! : uiFont!;
        var mono = bold ? monoBold! : monoFont!;
        // 文字清晰度：不用 PixelOffsetMode.Half（會讓字形偏移半個像素而模糊）。
        // 文字一律畫在卡片內的不透明像素上，深色底用 ClearType；
        // 彩色底（選中頁籤、按鈕、狀態標籤）上 ClearType 會出現色邊，改用灰階反鋸齒
        var offset = g.PixelOffsetMode;
        var hint = g.TextRenderingHint;
        g.PixelOffsetMode = PixelOffsetMode.None;
        g.TextRenderingHint = colouredFill ? TextRenderingHint.AntiAliasGridFit : TextRenderingHint.ClearTypeGridFit;
        using var format = new StringFormat(StringFormat.GenericTypographic);
        format.FormatFlags |= StringFormatFlags.MeasureTrailingSpaces | StringFormatFlags.NoWrap;

        var runs = new List<Run>();
        bool IsNumber(char c) => number != null && (c is >= '0' and <= '9' || c == '/');
        var widths = new List<float>();
        float total = 0;
        for (int start = 0, end; start < text.Length; start = end)
        {
            bool ascii = text[start] < 128, num = IsNumber(text[start]);
            for (end = start + 1; end < text.Length && (text[end] < 128) == ascii && IsNumber(text[end]) == num; end++) { }
            string s = text.Substring(start, end - start);
            var font = ascii ? mono : ui;
            float width = g.MeasureString(s, font, PointF.Empty, format).Width;
            runs.Add(new Run(s, font, num));
            widths.Add(width);
            total += width;
        }

        float Ascent(Font f) => f.Size * f.FontFamily.GetCellAscent(f.Style) / f.FontFamily.GetEmHeight(f.Style);
        float descent = ui.Size * ui.FontFamily.GetCellDescent(ui.Style) / ui.FontFamily.GetEmHeight(ui.Style);
        float baseline = (float)Math.Round(r.Y + (r.Height - Ascent(ui) - descent) / 2 + Ascent(ui));
        float x = center ? r.X + (r.Width - total) / 2 : r.X;
        using var normal = new SolidBrush(color);
        using var accent = new SolidBrush(number ?? color);
        for (int k = 0; k < runs.Count; k++)
        {
            var run = runs[k];
            // 起點對齊整數像素
            var origin = new PointF((float)Math.Round(x), (float)Math.Round(baseline - Ascent(run.Font)));
            g.DrawString(run.Text, run.Font, run.Number ? accent : normal, origin, format);
            x += widths[k];
        }
        g.PixelOffsetMode = offset;
        g.TextRenderingHint = hint;
    }

    void Present()
    {
        if (surface == null || !IsHandleCreated || Native.IsIconic(Handle)) return;
        var size = new Native.SIZE { Cx = surface.Frame.Width, Cy = surface.Frame.Height };
        var origin = new Native.POINT();
        var blend = new Native.BLENDFUNCTION { Alpha = 255, Format = 1 }; // AC_SRC_OVER, AC_SRC_ALPHA
        Native.UpdateLayeredWindow(Handle, IntPtr.Zero, IntPtr.Zero, ref size, surface.Dc, ref origin, 0, ref blend, 2); // ULW_ALPHA
    }

    void Render()
    {
        if (surface == null || IsDisposed) return;
        DrawFrame();
        Present();
    }

    void DisposeDrawing()
    {
        surface?.Dispose(); surface = null;
        baseFrame?.Dispose(); baseFrame = null;
        uiFont?.Dispose(); uiBold?.Dispose(); monoFont?.Dispose(); monoBold?.Dispose();
        uiFamily?.Dispose(); monoFamily?.Dispose();
        uiFont = uiBold = monoFont = monoBold = null;
        uiFamily = monoFamily = null;
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing)
        {
            DisposeDrawing();
            logo?.Dispose(); logo = null;
            Icon?.Dispose();
        }
        base.Dispose(disposing);
    }

    // ---- 視窗訊息 ----

    // Shown(Item) 已隱藏 Form.Shown，因此覆寫 OnLoad
    protected override void OnLoad(EventArgs e)
    {
        base.OnLoad(e);
        Rebuild(Theme.FixedDpi);
        var area = Screen.FromHandle(Handle).WorkingArea;
        Native.SetWindowPos(Handle, IntPtr.Zero, area.X + (area.Width - Width) / 2, area.Y + (area.Height - Height) / 2, Width, Height, 0x14); // NOZORDER | NOACTIVATE
        Render();
    }

    protected override void WndProc(ref Message m)
    {
        switch (m.Msg)
        {
            case 0x0014: // WM_ERASEBKGND
                m.Result = (IntPtr)1;
                return;
            case 0x0084: // WM_NCHITTEST：標題列空白處可拖曳；座標可能為負，需以有號數解讀
            {
                long l = m.LParam.ToInt64();
                var p = ToLogical(PointToClient(new Point((short)(l & 0xFFFF), (short)((l >> 16) & 0xFFFF))));
                bool caption = openDrop < 0 && p.X >= 0 && p.X < Theme.CardW && p.Y >= 0 && p.Y < Theme.HeaderH && WidgetAt(p) == null;
                m.Result = (IntPtr)(caption ? 2 : 1); // HTCAPTION : HTCLIENT
                return;
            }
            case 0x00A3: // WM_NCLBUTTONDBLCLK：不最大化
                return;
            case 0x0112: // WM_SYSCOMMAND
                if ((m.WParam.ToInt64() & 0xFFF0) == 0xF030) return; // SC_MAXIMIZE
                break;
            case 0x02E0: // WM_DPICHANGED：比例固定不變，只移到建議位置；不呼叫基底
            {
                var rect = (Native.RECT)Marshal.PtrToStructure(m.LParam, typeof(Native.RECT))!;
                Native.SetWindowPos(Handle, IntPtr.Zero, rect.Left, rect.Top, Width, Height, 0x14);
                Render();
                return;
            }
            case 0x0005: // WM_SIZE
                base.WndProc(ref m);
                Render();
                return;
        }
        base.WndProc(ref m);
    }

    protected override void OnDeactivate(EventArgs e)
    {
        base.OnDeactivate(e);
        press = null;
        pressOption = -1;
        if (openDrop >= 0) { openDrop = -1; Render(); }
    }

    // ---- 滑鼠 ----

    PointF ToLogical(Point p) => new PointF(p.X / scale - Theme.Margin, p.Y / scale - Theme.Margin);

    Widget? WidgetAt(PointF p) => widgets.FirstOrDefault(w => InView(w) && w.Bounds.Contains(p));

    int OptionAt(PointF p)
    {
        var r = PopupBounds();
        if (!r.Contains(p)) return -1;
        int k = (int)Math.Floor((p.Y - r.Y - 4) / Theme.OptionH);
        return k >= 0 && k < Choices[openDrop].Opts.Length ? k : -1;
    }

    protected override void OnMouseDown(MouseEventArgs e)
    {
        base.OnMouseDown(e);
        if (e.Button != MouseButtons.Left) return;
        var p = ToLogical(e.Location);
        keyboard = false;
        press = null;
        pressOption = -1;
        if (openDrop >= 0)
        {
            // 清單外按下只關閉清單，不觸發其他控制項
            if (PopupBounds().Contains(p)) pressOption = OptionAt(p);
            else openDrop = -1;
        }
        else
        {
            var w = WidgetAt(p);
            if (w != null && IsEnabled(w)) { press = w; if (w.Focusable) focus = w; }
        }
        Render();
    }

    protected override void OnMouseUp(MouseEventArgs e)
    {
        base.OnMouseUp(e);
        if (e.Button != MouseButtons.Left) return;
        var p = ToLogical(e.Location);
        var pressed = press;
        int option = pressOption;
        press = null;
        pressOption = -1;
        if (openDrop >= 0)
        {
            if (option >= 0 && OptionAt(p) == option) { sel[openDrop] = option; openDrop = -1; Render(); }
            return;
        }
        if (pressed == null) return;
        Render();
        if (WidgetAt(p) == pressed) Activate(pressed);
    }

    protected override void OnMouseMove(MouseEventArgs e)
    {
        base.OnMouseMove(e);
        var p = ToLogical(e.Location);
        if (openDrop >= 0)
        {
            int k = OptionAt(p);
            if (k >= 0 && k != highlight) { highlight = k; Render(); }
            return;
        }
        var w = WidgetAt(p);
        if (w != hover) { hover = w; Render(); }
    }

    protected override void OnMouseLeave(EventArgs e)
    {
        base.OnMouseLeave(e);
        if (hover != null) { hover = null; Render(); }
    }

    // ---- 鍵盤 ----

    void MoveFocus(int step)
    {
        var list = widgets.Where(w => w.Focusable && InView(w) && IsEnabled(w)).ToList();
        int i = focus == null ? -1 : list.IndexOf(focus);
        i = i < 0 ? (step > 0 ? 0 : list.Count - 1) : (i + step + list.Count) % list.Count;
        focus = list[i];
    }

    protected override bool ProcessCmdKey(ref Message msg, Keys keyData)
    {
        // 按住不放的重複按鍵不再觸發 Space/Enter/Esc
        bool repeat = (msg.LParam.ToInt64() & 0x40000000) != 0;
        if (repeat && keyData is Keys.Space or Keys.Enter or Keys.Escape) return true;

        if (openDrop >= 0)
        {
            int n = Choices[openDrop].Opts.Length;
            switch (keyData)
            {
                case Keys.Up: highlight = Math.Max(0, highlight - 1); break;
                case Keys.Down: highlight = Math.Min(n - 1, highlight + 1); break;
                case Keys.Home: highlight = 0; break;
                case Keys.End: highlight = n - 1; break;
                case Keys.Enter:
                case Keys.Space: sel[openDrop] = highlight; openDrop = -1; break;
                case Keys.Escape: openDrop = -1; break;
                // 與原生下拉清單相同：Tab 採用目前反白的項目並移到下一個控制項
                case Keys.Tab: sel[openDrop] = highlight; openDrop = -1; MoveFocus(1); break;
                case Keys.Shift | Keys.Tab: sel[openDrop] = highlight; openDrop = -1; MoveFocus(-1); break;
                default: return base.ProcessCmdKey(ref msg, keyData);
            }
            keyboard = true;
            Render();
            return true;
        }

        var f = focus != null && InView(focus) ? focus : null;
        switch (keyData)
        {
            case Keys.Tab: keyboard = true; MoveFocus(1); Render(); return true;
            case Keys.Shift | Keys.Tab: keyboard = true; MoveFocus(-1); Render(); return true;
            case Keys.Control | Keys.Tab: keyboard = true; SetTab((tab + 1) % TabNames.Length); return true;
            case Keys.Escape: Close(); return true;
            case Keys.Left:
            case Keys.Right:
                if (f?.Kind != WidgetKind.Tab) break;
                keyboard = true;
                int t = Math.Max(0, Math.Min(TabNames.Length - 1, f.Index + (keyData == Keys.Left ? -1 : 1)));
                focus = TabWidget(t);
                SetTab(t);
                return true;
            case Keys.Space:
            case Keys.Enter:
                if (f == null) break;
                keyboard = true;
                Render();
                Activate(f);
                return true;
            case Keys.Up:
            case Keys.Down:
                if (f?.Kind != WidgetKind.Drop || !IsEnabled(f)) break;
                keyboard = true;
                sel[f.Index] = Math.Max(0, Math.Min(Choices[f.Index].Opts.Length - 1, sel[f.Index] + (keyData == Keys.Up ? -1 : 1)));
                Render();
                return true;
            case Keys.Alt | Keys.Down:
            case Keys.F4:
                if (f?.Kind != WidgetKind.Drop) break;
                keyboard = true;
                Activate(f);
                return true;
        }
        return base.ProcessCmdKey(ref msg, keyData);
    }
}
