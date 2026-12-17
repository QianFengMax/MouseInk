using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using System;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

/// <summary>触发角：鼠标移动到屏幕四角时触发的动作。</summary>
public sealed class CornerPage : Page
{
    private static readonly (string key, string label)[] Corners =
    {
        ("TopLeft", "左上角"), ("TopRight", "右上角"), ("BottomLeft", "左下角"), ("BottomRight", "右下角"),
    };

    public CornerPage()
    {
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("corner"),
            "把鼠标快速移到屏幕角落，触发对应动作（例如显示桌面、打开开始菜单）"));

        var obj = App.Config.GetObject("HotCorner");

        var openRow = UiKit.SwitchRow("启用触发角", "默认关闭，避免误触；开启后移到角落会触发动作", EdgePage.GetBool(obj, "Open", false), v =>
        {
            obj["Open"] = JsonValue.Create(v); App.Config.Save();
        });
        root.Children.Add(UiKit.Card(openRow));

        root.Children.Add(UiKit.Card(new TextBlock
        {
            Text = "提示：为避免与正常操作冲突，可给角落动作加一点「停顿」或只用于不常用的功能。",
            FontSize = 12, Foreground = UiKit.Secondary, TextWrapping = TextWrapping.Wrap,
        }));

        foreach (var (key, label) in Corners)
        {
            var slot = obj[key] as JsonObject;
            if (slot == null) { slot = new JsonObject(); obj[key] = slot; }
            root.Children.Add(BuildCornerCard(key, label, slot));
        }

        Content = UiKit.Scroll(root);
    }

    private static UIElement BuildCornerCard(string key, string label, JsonObject slot)
    {
        var body = new StackPanel { Spacing = 10 };
        var head = new Grid { ColumnSpacing = 8 };
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        head.Children.Add(new TextBlock { Text = label, FontSize = 15, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, VerticalAlignment = VerticalAlignment.Center });
        var validSw = new ToggleSwitch { IsOn = EdgePage.GetBool(slot, "Valid", true), MinWidth = 0, OnContent = "启用", OffContent = "停用", VerticalAlignment = VerticalAlignment.Center };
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

        var nameRow = new Grid { ColumnSpacing = 8 };
        nameRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(90) });
        nameRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        nameRow.Children.Add(new TextBlock { Text = "名称", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary });
        var nameBox = new TextBox { Text = EdgePage.GetStr(slot, "Name", ""), FontSize = 13, PlaceholderText = "例如 显示桌面" };
        nameBox.TextChanged += (_, _) => { slot["Name"] = JsonValue.Create(nameBox.Text); App.Config.Save(); };
        Grid.SetColumn(nameBox, 1);
        nameRow.Children.Add(nameBox);
        body.Children.Add(nameRow);

        var arr = EdgePage.AsActionArray(slot, "Actions");
        body.Children.Add(new TextBlock { Text = "移动到该角落时执行", FontSize = 13, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold });
        body.Children.Add(ActionEditor.Build(arr, _ => App.Config.Save()));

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
}
