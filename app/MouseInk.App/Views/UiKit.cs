using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using Microsoft.UI.Xaml.Media;
using MouseInk.App.Localization;
using System;
using System.Collections.Generic;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

/// <summary>原版设置界面通用控件（卡片 + 行 + 开关行）。</summary>
internal static class UiKit
{
    public static Brush Secondary => (Brush)Application.Current.Resources["TextFillColorSecondaryBrush"];
    public static Brush CardBg => (Brush)Application.Current.Resources["CardBackgroundFillColorDefaultBrush"];
    public static Brush CardStroke => (Brush)Application.Current.Resources["CardStrokeColorDefaultBrush"];

    /// <summary>页面标题 + 副标题</summary>
    public static StackPanel Header(string title, string? subtitle = null, string? action = null, Action? onAction = null)
    {
        var sp = new StackPanel { Spacing = 4, Margin = new Thickness(0, 0, 0, 12) };
        var row = new Grid();
        row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var t = new TextBlock { Text = title, FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold };
        row.Children.Add(t);
        if (action != null && onAction != null)
        {
            var btn = new Button { Content = action };
            btn.Click += (_, _) => onAction();
            Grid.SetColumn(btn, 1);
            row.Children.Add(btn);
        }
        sp.Children.Add(row);
        if (!string.IsNullOrEmpty(subtitle))
            sp.Children.Add(new TextBlock { Text = subtitle, FontSize = 13, Foreground = Secondary, TextWrapping = TextWrapping.Wrap });
        return sp;
    }

    /// <summary>卡片容器</summary>
    public static Border Card(UIElement content, double marginBottom = 10)
    {
        return new Border
        {
            Background = CardBg,
            BorderBrush = CardStroke,
            BorderThickness = new Thickness(1),
            CornerRadius = new CornerRadius(8),
            Padding = new Thickness(16, 12, 16, 12),
            Margin = new Thickness(0, 0, 0, marginBottom),
            Child = content,
        };
    }

    public static StackPanel Stack(double spacing = 6) => new() { Spacing = spacing };

    /// <summary>分组标题</summary>
    public static TextBlock GroupTitle(string text) =>
        new() { Text = text, FontSize = 15, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, Margin = new Thickness(0, 0, 0, 6) };

    /// <summary>开关行（标题 + 说明 + 右侧 ToggleSwitch）</summary>
    public static Grid SwitchRow(string title, string? desc, bool value, Action<bool> onChanged)
    {
        var g = new Grid { Padding = new Thickness(0, 8, 0, 8) };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var sp = new StackPanel { Spacing = 2, VerticalAlignment = VerticalAlignment.Center };
        sp.Children.Add(new TextBlock { Text = title, FontSize = 14 });
        if (!string.IsNullOrEmpty(desc))
            sp.Children.Add(new TextBlock { Text = desc, FontSize = 12, Foreground = Secondary, TextWrapping = TextWrapping.Wrap });
        g.Children.Add(sp);
        var sw = new ToggleSwitch { IsOn = value, MinWidth = 0, OnContent = "", OffContent = "", VerticalAlignment = VerticalAlignment.Center };
        sw.Toggled += (_, _) => onChanged(sw.IsOn);
        Grid.SetColumn(sw, 1);
        g.Children.Add(sw);
        return g;
    }

    /// <summary>数值行（标题 + NumberBox）</summary>
    public static Grid NumberRow(string title, double value, double min, double max, Action<double> onChanged, string? unit = null)
    {
        var g = new Grid { Padding = new Thickness(0, 6, 0, 6) };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var label = new TextBlock { Text = unit == null ? title : $"{title}（{unit}）", FontSize = 14, VerticalAlignment = VerticalAlignment.Center };
        g.Children.Add(label);
        var nb = new NumberBox { Value = value, Minimum = min, Maximum = max, SpinButtonPlacementMode = NumberBoxSpinButtonPlacementMode.Inline, Width = 200, VerticalAlignment = VerticalAlignment.Center };
        nb.ValueChanged += (_, e) => { if (!double.IsNaN(e.NewValue)) onChanged(e.NewValue); };
        Grid.SetColumn(nb, 1);
        g.Children.Add(nb);
        return g;
    }

    /// <summary>文本输入行</summary>
    public static Grid TextRow(string title, string value, Action<string> onChanged, string? placeholder = null)
    {
        var g = new Grid { Padding = new Thickness(0, 6, 0, 6) };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        g.Children.Add(new TextBlock { Text = title, FontSize = 14, VerticalAlignment = VerticalAlignment.Center });
        var tb = new TextBox { Text = value, Width = 220, PlaceholderText = placeholder ?? "", VerticalAlignment = VerticalAlignment.Center };
        tb.TextChanged += (_, _) => onChanged(tb.Text);
        Grid.SetColumn(tb, 1);
        g.Children.Add(tb);
        return g;
    }

    /// <summary>下拉行</summary>
    public static Grid SelectRow(string title, IReadOnlyList<string> options, int selected, Action<int> onChanged)
    {
        var g = new Grid { Padding = new Thickness(0, 6, 0, 6) };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        g.Children.Add(new TextBlock { Text = title, FontSize = 14, VerticalAlignment = VerticalAlignment.Center });
        var cb = new ComboBox { Width = 200, SelectedIndex = selected, VerticalAlignment = VerticalAlignment.Center };
        foreach (var o in options) cb.Items.Add(new ComboBoxItem { Content = o });
        cb.SelectionChanged += (_, _) => onChanged(cb.SelectedIndex);
        Grid.SetColumn(cb, 1);
        g.Children.Add(cb);
        return g;
    }

    /// <summary>可滚动页面容器。遵循 Win11 设置规范：内容铺满宽度但有最大宽度并居中，
    /// 避免最大化时卡片缩在左侧一小块、右侧大片留白。</summary>
    public static ScrollViewer Scroll(UIElement content)
    {
        // 内容铺满视口宽度（禁用横向滚动 => ScrollViewer 用视口宽度约束内容），
        // 再外套一层限 MaxWidth 的容器居中，最大化时不会缩在左角、也不会在超宽屏上过度拉伸。
        if (content is FrameworkElement fe)
            fe.HorizontalAlignment = HorizontalAlignment.Stretch;

        var inner = new Grid { HorizontalAlignment = HorizontalAlignment.Stretch };
        inner.Children.Add(content);

        var sv = new ScrollViewer
        {
            VerticalScrollBarVisibility = ScrollBarVisibility.Auto,
            HorizontalScrollBarVisibility = ScrollBarVisibility.Disabled,
            HorizontalContentAlignment = HorizontalAlignment.Stretch,
            Padding = new Thickness(24, 18, 24, 24),
            Content = inner,
        };
        return sv;
    }

    /// <summary>颜色输入（hex）</summary>
    public static Grid ColorRow(string title, string hex, Action<string> onChanged)
    {
        var g = new Grid { Padding = new Thickness(0, 6, 0, 6) };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        g.Children.Add(new TextBlock { Text = title, FontSize = 14, VerticalAlignment = VerticalAlignment.Center });
        var tb = new TextBox { Text = hex, Width = 120, FontFamily = new FontFamily("Consolas"), VerticalAlignment = VerticalAlignment.Center };
        tb.TextChanged += (_, _) => onChanged(tb.Text);
        Grid.SetColumn(tb, 1);
        g.Children.Add(tb);
        return g;
    }

    // 配置读写辅助
    public static JsonObject Obj(string key) => App.Config.GetObject(key);
    public static JsonArray Arr(string key) => App.Config.GetArray(key);
    public static bool GetB(JsonObject o, string k, bool d = false) => o[k] is JsonValue v && v.TryGetValue<bool>(out var b) ? b : d;
    public static int GetI(JsonObject o, string k, int d = 0) => o[k] is JsonValue v && v.TryGetValue<int>(out var i) ? i : d;
    public static string GetS(JsonObject o, string k, string d = "") => o[k] is JsonValue v && v.TryGetValue<string>(out var s) ? s : d;
    public static void SetB(JsonObject o, string k, bool v) { o[k] = JsonValue.Create(v); App.Config.Save(); }
    public static void SetI(JsonObject o, string k, int v) { o[k] = JsonValue.Create(v); App.Config.Save(); }
    public static void SetS(JsonObject o, string k, string v) { o[k] = JsonValue.Create(v); App.Config.Save(); }
}
