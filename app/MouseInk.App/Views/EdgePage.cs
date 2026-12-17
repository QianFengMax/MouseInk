using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using System;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

/// <summary>边缘滚动：鼠标停在屏幕四边滚动/中键按下时触发的动作。</summary>
public sealed class EdgePage : Page
{
    private static readonly (string key, string label)[] Sides =
    {
        ("Left", "左边缘"), ("Right", "右边缘"), ("Top", "上边缘"), ("Bottom", "下边缘"),
    };

    public EdgePage()
    {
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("edge"),
            "把鼠标移到屏幕边缘后滚动滚轮，触发对应动作（例如音量调节、标签页切换）"));

        var obj = App.Config.GetObject("WheelEdge");

        // 顶部总开关
        var openRow = UiKit.SwitchRow("启用边缘滚动", "关闭后四个屏幕边缘不再响应滚轮", GetBool(obj, "Open", true), v =>
        {
            obj["Open"] = JsonValue.Create(v); App.Config.Save();
        });
        root.Children.Add(UiKit.Card(openRow));

        root.Children.Add(UiKit.Card(new TextBlock
        {
            Text = "提示：靠近屏幕边缘约 2 像素内滚动滚轮才会触发。每个边缘可设置「上滚」「下滚」「按下(中键)」三种动作。",
            FontSize = 12, Foreground = UiKit.Secondary, TextWrapping = TextWrapping.Wrap,
        }));

        foreach (var (key, label) in Sides)
        {
            var slot = obj[key] as JsonObject;
            if (slot == null) { slot = new JsonObject(); obj[key] = slot; }
            root.Children.Add(BuildSideCard(key, label, slot));
        }

        Content = UiKit.Scroll(root);
    }

    private static UIElement BuildSideCard(string key, string label, JsonObject slot)
    {
        var body = new StackPanel { Spacing = 10 };
        var head = new Grid { ColumnSpacing = 8 };
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        head.Children.Add(new TextBlock { Text = label, FontSize = 15, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, VerticalAlignment = VerticalAlignment.Center });
        var validSw = new ToggleSwitch { IsOn = GetBool(slot, "Valid", true), MinWidth = 0, OnContent = "启用", OffContent = "停用", VerticalAlignment = VerticalAlignment.Center };
        validSw.Toggled += (_, _) => { slot["Valid"] = JsonValue.Create(validSw.IsOn); App.Config.Save(); };
        Grid.SetColumn(validSw, 1);
        head.Children.Add(validSw);

        // 右侧展开箭头（默认收起）
        var chevron = new Button
        {
            Content = "▸", FontSize = 12, MinWidth = 0, Padding = new Thickness(8, 2, 8, 2),
            Background = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Transparent),
            BorderThickness = new Thickness(0),
            VerticalAlignment = VerticalAlignment.Center,
        };
        Grid.SetColumn(chevron, 2);
        head.Children.Add(chevron);

        // 名称
        var nameRow = new Grid { ColumnSpacing = 8 };
        nameRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(90) });
        nameRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        nameRow.Children.Add(new TextBlock { Text = "名称", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary });
        var nameBox = new TextBox { Text = GetStr(slot, "Name", ""), FontSize = 13, PlaceholderText = "给这个边缘起个名字，例如 音量调节" };
        nameBox.TextChanged += (_, _) => { slot["Name"] = JsonValue.Create(nameBox.Text); App.Config.Save(); };
        Grid.SetColumn(nameBox, 1);
        nameRow.Children.Add(nameBox);
        body.Children.Add(nameRow);

        body.Children.Add(BuildActionSection("向上滚轮时", slot, "UpActions"));
        body.Children.Add(BuildActionSection("向下滚轮时", slot, "DownActions"));
        body.Children.Add(BuildActionSection("按下滚轮(中键)时", slot, "PressActions"));

        // 默认收起
        body.Visibility = Visibility.Collapsed;
        chevron.Click += (_, _) =>
        {
            bool show = body.Visibility != Visibility.Visible;
            body.Visibility = show ? Visibility.Visible : Visibility.Collapsed;
            chevron.Content = show ? "▾" : "▸";
        };

        var stack = new StackPanel { Spacing = 10 };
        stack.Children.Add(head);
        stack.Children.Add(body);
        return UiKit.Card(stack);
    }

    private static UIElement BuildActionSection(string title, JsonObject slot, string field)
    {
        var stack = new StackPanel { Spacing = 6 };
        stack.Children.Add(new TextBlock { Text = title, FontSize = 13, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold });
        var arr = AsActionArray(slot, field);
        stack.Children.Add(ActionEditor.Build(arr, _ => App.Config.Save()));
        return new Border
        {
            Background = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["LayerFillColorDefaultBrush"],
            CornerRadius = new CornerRadius(6), Padding = new Thickness(10, 8, 10, 8),
            Child = stack,
        };
    }

    internal static JsonArray AsActionArray(JsonObject slot, string field)
    {
        if (slot[field] is JsonArray a) return a;
        var n = new JsonArray();
        slot[field] = n;
        return n;
    }

    internal static bool GetBool(JsonObject o, string k, bool d) => o[k] is JsonValue v && v.TryGetValue<bool>(out var b) ? b : d;
    internal static string GetStr(JsonObject o, string k, string d) => o[k] is JsonValue v && v.TryGetValue<string>(out var s) ? s : d;
}
