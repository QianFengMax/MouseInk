using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System;
using System.Collections.Generic;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

/// <summary>
/// 友好的「动作」编辑器：用类型下拉框 + 标注清楚的参数框编辑一条动作，
/// 而不是让用户直接手写 JSON（如 ["SendKeys","Ctrl+C"]）。
/// 每个动作在配置里存为 string[]，多条动作组成 string[][]。
/// </summary>
internal static class ActionEditor
{
    private sealed class Def
    {
        public string Type = "";
        public string Label = "";
        public string[] ParamLabels = Array.Empty<string>();
        public string[] ParamDefaults = Array.Empty<string>();
    }

    private static readonly Def[] Defs =
    {
        new() { Type = "SendKeys", Label = "发送按键", ParamLabels = new[] { "按键组合（如 Ctrl+C、Win+D）" }, ParamDefaults = new[] { "Ctrl+C" } },
        new() { Type = "Window", Label = "窗口操作", ParamLabels = new[] { "操作" }, ParamDefaults = new[] { "Maximize" } },
        new() { Type = "Internal", Label = "内部功能", ParamLabels = new[] { "功能" }, ParamDefaults = new[] { "Settings" } },
        new() { Type = "Execute", Label = "运行程序 / 打开网址", ParamLabels = new[] { "命令、路径或网址" }, ParamDefaults = new[] { "" } },
        new() { Type = "Activate", Label = "激活窗口", ParamLabels = Array.Empty<string>(), ParamDefaults = Array.Empty<string>() },
        new() { Type = "SendClick", Label = "鼠标点击", ParamLabels = new[] { "按键" }, ParamDefaults = new[] { "left" } },
        new() { Type = "SetClipboard", Label = "设置剪贴板", ParamLabels = new[] { "文本内容" }, ParamDefaults = new[] { "" } },
        new() { Type = "GetClipboard", Label = "操作剪贴板内容", ParamLabels = new[] { "方式" }, ParamDefaults = new[] { "ToFile" } },
        new() { Type = "Screenshot", Label = "截图", ParamLabels = new[] { "方式" }, ParamDefaults = new[] { "ToClipboard" } },
        new() { Type = "ScreenshotHQ", Label = "高清截图", ParamLabels = new[] { "方式" }, ParamDefaults = new[] { "ToFile" } },
        new() { Type = "Algorithm", Label = "文本处理 / 编码", ParamLabels = new[] { "算法", "输入文本" }, ParamDefaults = new[] { "b64encode", "%clipboard%" } },
        new() { Type = "SetBrightness", Label = "调节屏幕亮度", ParamLabels = new[] { "方向或数值" }, ParamDefaults = new[] { "Up" } },
        new() { Type = "Explorer", Label = "资源管理器", ParamLabels = new[] { "操作", "参数" }, ParamDefaults = new[] { "select", "%filepath%" } },
        new() { Type = "PostMessage", Label = "发送窗口消息", ParamLabels = new[] { "消息", "wParam", "lParam" }, ParamDefaults = new[] { "0", "0", "0" } },
    };

    // 每种类型的第 1 个参数若在此表，则用下拉框选择（减少手输）
    private static readonly Dictionary<string, string[]> ParamOptions = new(StringComparer.OrdinalIgnoreCase)
    {
        ["Window"] = new[] { "Maximize", "Minimize", "Top", "Center", "Close", "CloseSimilar", "HideTray", "ShowTray", "ToggleTray" },
        ["Internal"] = new[] { "Settings", "Reload", "Pause", "Icon", "ClipboardMenu", "Exit" },
        ["SendClick"] = new[] { "left", "right", "middle", "x1", "x2" },
        ["GetClipboard"] = new[] { "Stick", "ToFile", "OCR" },
        ["Screenshot"] = new[] { "ToClipboard", "ToFile", "Stick", "PiP", "OCR" },
        ["ScreenshotHQ"] = new[] { "ToClipboard", "ToFile" },
        ["Algorithm"] = new[] { "b64encode", "b64decode", "urlencode", "urldecode", "md5", "sha1", "sha256", "qrcode", "CyberChef" },
        ["SetBrightness"] = new[] { "Up", "Down", "DEFAULT" },
        ["Explorer"] = new[] { "select", "recyclebin", "turnoffmonitor", "ToggleDesktopIcons" },
    };

    private static Def Find(string type)
    {
        foreach (var d in Defs)
            if (string.Equals(d.Type, type, StringComparison.OrdinalIgnoreCase)) return d;
        return new Def { Type = type, Label = type };
    }

    private static List<string> ReadParts(JsonNode? node)
    {
        var parts = new List<string>();
        if (node is JsonArray ja)
            foreach (var n in ja) parts.Add(n?.GetValue<string>() ?? "");
        else if (node is JsonValue sv && sv.TryGetValue<string>(out var s))
            parts.Add(s);
        return parts;
    }

    /// <summary>构建可编辑的动作列表；onChanged 收到最新 string[][] 时由调用方写回配置并保存。</summary>
    public static StackPanel Build(JsonArray? actions, Action<JsonArray> onChanged)
    {
        var root = new StackPanel { Spacing = 6 };
        var arr = actions ?? new JsonArray();

        void Emit() => onChanged(arr);

        void Rebuild()
        {
            root.Children.Clear();
            if (arr.Count == 0)
                root.Children.Add(new TextBlock { Text = "（暂无动作，点击下方添加）", FontSize = 12, Foreground = UiKit.Secondary });
            for (int i = 0; i < arr.Count; i++)
                root.Children.Add(BuildActionRow(arr, i, Rebuild, Emit));
            var add = new Button { Content = "＋ 添加动作", FontSize = 12 };
            add.Click += (_, _) => { arr.Add(new JsonArray("SendKeys", "Ctrl+C")); Emit(); Rebuild(); };
            root.Children.Add(add);
        }

        Rebuild();
        return root;
    }

    private static UIElement BuildActionRow(JsonArray arr, int index, Action rebuild, Action emit)
    {
        var parts = ReadParts(index < arr.Count ? arr[index] : null);
        var curType = parts.Count > 0 ? parts[0] : "SendKeys";

        var card = new Border
        {
            Background = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["CardBackgroundFillColorDefaultBrush"],
            BorderThickness = new Thickness(1),
            BorderBrush = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["CardStrokeColorDefaultBrush"],
            CornerRadius = new CornerRadius(6),
            Padding = new Thickness(10, 8, 10, 8),
        };
        var stack = new StackPanel { Spacing = 6 };

        var top = new Grid { ColumnSpacing = 8 };
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(70) });
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        top.Children.Add(new TextBlock { Text = "动作", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary });

        var combo = new ComboBox { FontSize = 13, HorizontalAlignment = HorizontalAlignment.Stretch };
        int selected = -1; bool known = false;
        for (int k = 0; k < Defs.Length; k++)
        {
            combo.Items.Add(new ComboBoxItem { Content = Defs[k].Label, Tag = Defs[k].Type });
            if (string.Equals(Defs[k].Type, curType, StringComparison.OrdinalIgnoreCase)) { selected = k; known = true; }
        }
        if (!known)
        {
            combo.Items.Add(new ComboBoxItem { Content = curType + "（自定义）", Tag = curType });
            selected = combo.Items.Count - 1;
        }
        combo.SelectedIndex = selected;
        Grid.SetColumn(combo, 1);
        top.Children.Add(combo);

        var del = new Button { Content = "✕", FontSize = 12 };
        del.Click += (_, _) => { if (index < arr.Count) { arr.RemoveAt(index); emit(); rebuild(); } };
        Grid.SetColumn(del, 2);
        top.Children.Add(del);
        stack.Children.Add(top);

        var paramHost = new StackPanel { Spacing = 6 };
        stack.Children.Add(paramHost);

        // 当前动作的完整值：[type, p1, p2, ...]
        var values = new List<string> { curType };
        var def0 = Find(curType);
        for (int q = 0; q < def0.ParamLabels.Length; q++)
            values.Add((q + 1) < parts.Count ? parts[q + 1] : (q < def0.ParamDefaults.Length ? def0.ParamDefaults[q] : ""));

        void Commit()
        {
            var outArr = new JsonArray();
            foreach (var v in values) outArr.Add(v);
            if (index < arr.Count) arr[index] = outArr;
            emit();
        }

        void BuildParams()
        {
            paramHost.Children.Clear();
            var def = Find(values[0]);
            ParamOptions.TryGetValue(values[0], out var opts);
            for (int pi = 0; pi < def.ParamLabels.Length; pi++)
            {
                int slot = pi + 1;
                while (values.Count <= slot) values.Add("");
                var row = new Grid { ColumnSpacing = 8 };
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(160) });
                row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
                row.Children.Add(new TextBlock { Text = def.ParamLabels[pi], FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary });
                FrameworkElement editor;
                if (opts != null && pi == 0)
                {
                    var cb = new ComboBox { FontSize = 13, HorizontalAlignment = HorizontalAlignment.Stretch };
                    int si = -1;
                    for (int oi = 0; oi < opts.Length; oi++)
                    {
                        cb.Items.Add(new ComboBoxItem { Content = opts[oi] });
                        if (string.Equals(opts[oi], values[slot], StringComparison.OrdinalIgnoreCase)) si = oi;
                    }
                    // 当前值是自定义值时，追加一项以正确显示
                    if (si < 0 && !string.IsNullOrEmpty(values[slot]))
                    {
                        cb.Items.Add(new ComboBoxItem { Content = values[slot] + "（自定义）" });
                        si = cb.Items.Count - 1;
                    }
                    if (si < 0) { si = 0; values[slot] = opts[0]; }
                    cb.SelectedIndex = si;
                    cb.SelectionChanged += (_, _) =>
                    {
                        var txt = (cb.SelectedItem as ComboBoxItem)?.Content?.ToString() ?? "";
                        if (txt.EndsWith("（自定义）")) txt = txt.Substring(0, txt.Length - 5);
                        values[slot] = txt; Commit();
                    };
                    editor = cb;
                }
                else
                {
                    var tb = new TextBox { Text = values[slot], FontSize = 13, PlaceholderText = def.ParamLabels[pi] };
                    tb.TextChanged += (_, _) => { values[slot] = tb.Text; Commit(); };
                    editor = tb;
                }
                Grid.SetColumn(editor, 1);
                row.Children.Add(editor);
                paramHost.Children.Add(row);
            }
            if (def.ParamLabels.Length == 0)
                paramHost.Children.Add(new TextBlock { Text = "（此动作无需参数）", FontSize = 12, Foreground = UiKit.Secondary });
        }

        combo.SelectionChanged += (_, _) =>
        {
            var type = (combo.SelectedItem as ComboBoxItem)?.Tag?.ToString() ?? "SendKeys";
            if (string.Equals(type, values[0], StringComparison.OrdinalIgnoreCase)) return;
            var def = Find(type);
            values.Clear();
            values.Add(type);
            for (int q = 0; q < def.ParamLabels.Length; q++)
                values.Add(q < def.ParamDefaults.Length ? def.ParamDefaults[q] : "");
            Commit();
            BuildParams();
        };

        BuildParams();

        card.Child = stack;
        return card;
    }
}
