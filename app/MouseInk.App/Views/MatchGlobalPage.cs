using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using System;
using System.Collections.Generic;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

/// <summary>全局手势：所有程序通用的手势动作（Sign 匹配）。用折叠块（Expander）承载每条手势。</summary>
public sealed class MatchGlobalPage : Page
{
    private readonly StackPanel _list = new() { Spacing = 10 };

    public MatchGlobalPage()
    {
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("match_global"),
            "所有程序通用的手势动作。按手势名称（Sign）匹配，例如画 UP 触发“复制”。"));

        var addBtn = new Button { Content = "＋ 添加手势", FontSize = 12, HorizontalAlignment = HorizontalAlignment.Left };
        addBtn.Click += (_, _) =>
        {
            Arr.Add(new JsonObject
            {
                ["Sign"] = "UP",
                ["Name"] = "新动作",
                ["Actions"] = new JsonArray(new JsonArray("SendKeys", "Ctrl+C")),
                ["Valid"] = true,
            });
            App.Config.Save();
            Reload();
        };
        root.Children.Add(addBtn);
        root.Children.Add(_list);

        Content = UiKit.Scroll(root);
        Loaded += (_, _) => Reload();
    }

    private JsonArray Arr => App.Config.GetArray("MatchGlobal");

    private void Reload()
    {
        _list.Children.Clear();
        var arr = Arr;
        if (arr.Count == 0)
            _list.Children.Add(new TextBlock { Text = "还没有全局手势，点击左上角按钮添加", FontSize = 13, Foreground = UiKit.Secondary });
        for (int i = 0; i < arr.Count; i++)
            _list.Children.Add(BuildItem(arr, i));
    }

    private UIElement BuildItem(JsonArray arr, int index)
    {
        var item = arr[index] as JsonObject;
        if (item == null) { item = new JsonObject(); arr[index] = item; }

        var sign = EdgePage.GetStr(item, "Sign", "");
        var name = EdgePage.GetStr(item, "Name", "");

        var exp = new Expander
        {
            HorizontalAlignment = HorizontalAlignment.Stretch,
            Margin = new Thickness(0, 0, 0, 8),
        };

        // Header：手势名徽章 + 动作名
        var headerGrid = new Grid { ColumnSpacing = 8 };
        headerGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        headerGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var titleStack = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8, VerticalAlignment = VerticalAlignment.Center };
        var badge = new Border
        {
            Background = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["AccentFillColorDefaultBrush"],
            CornerRadius = new CornerRadius(4), Padding = new Thickness(8, 2, 8, 2), VerticalAlignment = VerticalAlignment.Center,
            Child = new TextBlock { Text = string.IsNullOrEmpty(sign) ? "（无手势）" : sign, FontSize = 12, Foreground = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.White), FontFamily = new Microsoft.UI.Xaml.Media.FontFamily("Consolas") },
        };
        titleStack.Children.Add(badge);
        titleStack.Children.Add(new TextBlock { Text = string.IsNullOrEmpty(name) ? "（未命名）" : name, FontSize = 14, VerticalAlignment = VerticalAlignment.Center });
        headerGrid.Children.Add(titleStack);
        var del = new Button { Content = "✕", FontSize = 11, MinWidth = 0, Padding = new Thickness(6, 2, 6, 2), VerticalAlignment = VerticalAlignment.Center };
        del.Click += (_, _) => { arr.RemoveAt(index); App.Config.Save(); Reload(); };
        Grid.SetColumn(del, 1); headerGrid.Children.Add(del);
        exp.Header = headerGrid;

        // 内容
        var body = new StackPanel { Spacing = 8 };
        var fields = new Grid { ColumnSpacing = 8 };
        fields.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(70) });
        fields.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        fields.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(70) });
        fields.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        fields.Children.Add(new TextBlock { Text = "手势名", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary });
        var signBox = new TextBox { Text = sign, FontSize = 13, PlaceholderText = "如 UP / SQUARE" };
        signBox.TextChanged += (_, _) => { item["Sign"] = JsonValue.Create(signBox.Text); App.Config.Save(); };
        Grid.SetColumn(signBox, 1); fields.Children.Add(signBox);
        var nameLabel = new TextBlock { Text = "动作名", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary };
        Grid.SetColumn(nameLabel, 2); fields.Children.Add(nameLabel);
        var nameBox = new TextBox { Text = name, FontSize = 13, PlaceholderText = "如 复制" };
        nameBox.TextChanged += (_, _) => { item["Name"] = JsonValue.Create(nameBox.Text); App.Config.Save(); };
        Grid.SetColumn(nameBox, 3); fields.Children.Add(nameBox);
        body.Children.Add(fields);

        var sw = new ToggleSwitch { IsOn = EdgePage.GetBool(item, "Valid", true), MinWidth = 0, OnContent = "启用", OffContent = "停用", Header = "启用此手势" };
        sw.Toggled += (_, _) => { item["Valid"] = JsonValue.Create(sw.IsOn); App.Config.Save(); };
        body.Children.Add(sw);

        body.Children.Add(new TextBlock { Text = "手势触发时执行的动作", FontSize = 12, Foreground = UiKit.Secondary });
        var actionsArr = item["Actions"] as JsonArray;
        if (actionsArr == null) { actionsArr = new JsonArray(); item["Actions"] = actionsArr; }
        body.Children.Add(ActionEditor.Build(actionsArr, _ => App.Config.Save()));

        exp.Content = body;
        return exp;
    }
}
