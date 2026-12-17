using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using System;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

/// <summary>全局热键：按下一组快捷键即可触发对应动作。</summary>
public sealed class HotkeyPage : Page
{
    private readonly StackPanel _list = new() { Spacing = 8 };

    public HotkeyPage()
    {
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("hotkey"),
            "设置全局快捷键，在任何程序里按下都能触发对应动作（例如 Ctrl+PrtSc 高清截图）"));

        root.Children.Add(UiKit.Card(new TextBlock
        {
            Text = "提示：快捷键写法用 + 连接，例如 Ctrl+Alt+E、Win+N、Alt+PageUp。可给同一个热键设置多条动作，会依次执行。",
            FontSize = 12, Foreground = UiKit.Secondary, TextWrapping = TextWrapping.Wrap,
        }));

        var addBtn = new Button { Content = "＋ 添加热键", FontSize = 12 };
        addBtn.Click += (_, _) =>
        {
            var obj = new JsonObject
            {
                ["Keys"] = "Ctrl+Alt+",
                ["Name"] = "新热键",
                ["Actions"] = new JsonArray(new JsonArray("SendKeys", "Ctrl+C")),
                ["Valid"] = true,
            };
            Arr.Add(obj);
            App.Config.Save();
            Reload();
        };
        root.Children.Add(UiKit.Card(addBtn, 4));

        root.Children.Add(_list);

        Content = UiKit.Scroll(root);
        Loaded += (_, _) => Reload();
    }

    private JsonArray Arr => App.Config.GetArray("Hotkeys");

    private void Reload()
    {
        _list.Children.Clear();
        var arr = Arr;
        if (arr.Count == 0)
            _list.Children.Add(new TextBlock { Text = "还没有热键，点击上方按钮添加", FontSize = 13, Foreground = UiKit.Secondary });
        for (int i = 0; i < arr.Count; i++)
            _list.Children.Add(BuildRow(arr, i));
    }

    private UIElement BuildRow(JsonArray arr, int index)
    {
        var item = arr[index] as JsonObject;
        if (item == null) { item = new JsonObject(); arr[index] = item; }

        var keys = EdgePage.GetStr(item, "Keys", "");
        var name = EdgePage.GetStr(item, "Name", "");

        // 头行：热键组合 + 名称 | 删除 | 开关 | 箭头
        var head = new Grid { ColumnSpacing = 6 };
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

        var titleStack = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8, VerticalAlignment = VerticalAlignment.Center };
        var keyBadge = new Border
        {
            Background = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["ControlFillColorSecondaryBrush"],
            CornerRadius = new CornerRadius(4), Padding = new Thickness(8, 2, 8, 2), VerticalAlignment = VerticalAlignment.Center,
            Child = new TextBlock { Text = string.IsNullOrEmpty(keys) ? "（未设置）" : keys, FontSize = 12, FontFamily = new Microsoft.UI.Xaml.Media.FontFamily("Consolas") },
        };
        titleStack.Children.Add(keyBadge);
        titleStack.Children.Add(new TextBlock { Text = string.IsNullOrEmpty(name) ? "（未命名）" : name, FontSize = 14, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, VerticalAlignment = VerticalAlignment.Center });
        head.Children.Add(titleStack);

        var del = new Button { Content = "✕", FontSize = 11, MinWidth = 0, Padding = new Thickness(6, 2, 6, 2), VerticalAlignment = VerticalAlignment.Center };
        del.Click += (_, _) => { arr.RemoveAt(index); App.Config.Save(); Reload(); };
        Grid.SetColumn(del, 1); head.Children.Add(del);

        var validSw = new ToggleSwitch { IsOn = EdgePage.GetBool(item, "Valid", true), MinWidth = 0, OnContent = "启用", OffContent = "停用", VerticalAlignment = VerticalAlignment.Center };
        validSw.Toggled += (_, _) => { item["Valid"] = JsonValue.Create(validSw.IsOn); App.Config.Save(); };
        Grid.SetColumn(validSw, 2); head.Children.Add(validSw);

        var chevron = new Button
        {
            Content = "▸", FontSize = 12, MinWidth = 0, Padding = new Thickness(8, 2, 8, 2),
            Background = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Transparent),
            BorderThickness = new Thickness(0), VerticalAlignment = VerticalAlignment.Center,
        };
        Grid.SetColumn(chevron, 3); head.Children.Add(chevron);

        // 展开内容：热键 + 名称 + 动作
        var body = new StackPanel { Spacing = 8 };
        var keyRow = new Grid { ColumnSpacing = 8 };
        keyRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(70) });
        keyRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        keyRow.Children.Add(new TextBlock { Text = "快捷键", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary });
        var keyBox = new TextBox { Text = keys, FontSize = 13, PlaceholderText = "例如 Ctrl+Alt+E" };
        keyBox.TextChanged += (_, _) => { item["Keys"] = JsonValue.Create(keyBox.Text); App.Config.Save(); };
        Grid.SetColumn(keyBox, 1); keyRow.Children.Add(keyBox);
        body.Children.Add(keyRow);

        var nameRow = new Grid { ColumnSpacing = 8 };
        nameRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(70) });
        nameRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        nameRow.Children.Add(new TextBlock { Text = "名称", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary });
        var nameBox = new TextBox { Text = name, FontSize = 13, PlaceholderText = "给这个热键起个名字" };
        nameBox.TextChanged += (_, _) => { item["Name"] = JsonValue.Create(nameBox.Text); App.Config.Save(); };
        Grid.SetColumn(nameBox, 1); nameRow.Children.Add(nameBox);
        body.Children.Add(nameRow);

        var actionArea = new StackPanel { Spacing = 6 };
        actionArea.Children.Add(new TextBlock { Text = "按下热键时执行的动作", FontSize = 12, Foreground = UiKit.Secondary });
        var actionsArr = item["Actions"] as JsonArray;
        if (actionsArr == null) { actionsArr = new JsonArray(); item["Actions"] = actionsArr; }
        actionArea.Children.Add(ActionEditor.Build(actionsArr, _ => App.Config.Save()));
        body.Children.Add(actionArea);

        body.Visibility = Visibility.Collapsed;
        chevron.Click += (_, _) =>
        {
            bool show = body.Visibility != Visibility.Visible;
            body.Visibility = show ? Visibility.Visible : Visibility.Collapsed;
            chevron.Content = show ? "▾" : "▸";
        };

        var stack = new StackPanel { Spacing = 8 };
        stack.Children.Add(head);
        stack.Children.Add(body);
        return UiKit.Card(stack, 4);
    }
}
