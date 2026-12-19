using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System;
using System.Collections.Generic;
using System.Text.Json.Nodes;
using System.Threading.Tasks;

namespace MouseInk.App.Views;

/// <summary>可复用的「特定动作 / 自定义匹配」页面：按程序分组覆盖手势（MatchCustom）。
/// Name / Match（程序列表） / List（该程序专属手势）。用折叠块（Expander）承载每一条。</summary>
public class MatchCustomEditor : Page
{
    private readonly string _title;
    private readonly string _subtitle;
    private readonly string _addLabel;
    private readonly string _emptyText;
    private readonly StackPanel _list = new() { Spacing = 10, HorizontalAlignment = HorizontalAlignment.Stretch };

    public MatchCustomEditor(string title, string subtitle, string addLabel)
    {
        _title = title; _subtitle = subtitle; _addLabel = addLabel;
        _emptyText = "还没有规则，点击左上角按钮添加";

        var root = UiKit.Stack(0);
        root.HorizontalAlignment = HorizontalAlignment.Stretch;
        root.Children.Add(UiKit.Header(_title, _subtitle));

        var addBtn = new Button { Content = _addLabel, FontSize = 12, HorizontalAlignment = HorizontalAlignment.Left, Margin = new Thickness(0, 0, 0, 16) };
        addBtn.Click += (_, _) =>
        {
            Arr.Add(new JsonObject
            {
                ["IgnoreGlobal"] = false,
                ["Match"] = new JsonArray("chrome.exe"),
                ["Name"] = "新规则",
                ["List"] = new JsonArray(),
            });
            App.Config.Save();
            Reload();
        };
        root.Children.Add(addBtn);
        root.Children.Add(_list);

        Content = UiKit.Scroll(root);
        Loaded += (_, _) => Reload();
    }

    private JsonArray Arr => App.Config.GetArray("MatchCustom");

    private void Reload()
    {
        _list.Children.Clear();
        var arr = Arr;
        if (arr.Count == 0)
            _list.Children.Add(new TextBlock { Text = _emptyText, FontSize = 13, Foreground = UiKit.Secondary });
        for (int i = 0; i < arr.Count; i++)
            _list.Children.Add(BuildGroup(arr, i));
    }

    private UIElement BuildGroup(JsonArray arr, int index)
    {
        var group = arr[index] as JsonObject;
        if (group == null) { group = new JsonObject(); arr[index] = group; }

        var name = EdgePage.GetStr(group, "Name", "");
        var match = group["Match"] as JsonArray;
        var list = group["List"] as JsonArray;
        if (list == null) { list = new JsonArray(); group["List"] = list; }

        var exp = new Expander
        {
            HorizontalAlignment = HorizontalAlignment.Stretch,
            Margin = new Thickness(0, 0, 0, 8),
        };

        // Header：名称 + 匹配程序数 + 启用开关 + 删除
        var headerGrid = new Grid { ColumnSpacing = 8 };
        headerGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        headerGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        headerGrid.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        var titleStack = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8, VerticalAlignment = VerticalAlignment.Center };
        titleStack.Children.Add(new TextBlock { Text = string.IsNullOrEmpty(name) ? "（未命名规则）" : name, FontSize = 14, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, VerticalAlignment = VerticalAlignment.Center });
        var cnt = match?.Count ?? 0;
        titleStack.Children.Add(new TextBlock { Text = $"· 匹配 {cnt} 个程序 · {list.Count} 条手势", FontSize = 12, Foreground = UiKit.Secondary, VerticalAlignment = VerticalAlignment.Center });
        headerGrid.Children.Add(titleStack);

        // 组级启用开关：关闭后这一整组规则（及其专属手势）都不生效。
        // 遵循 Win11 设置规范：卡片右侧用无文字 ToggleSwitch，仅靠开关状态表达启停。
        var groupSw = new ToggleSwitch
        {
            IsOn = EdgePage.GetBool(group, "Valid", true),
            MinWidth = 0,
            OnContent = "",
            OffContent = "",
            VerticalAlignment = VerticalAlignment.Center,
        };
        // 点开关时不要连带展开/折叠 Expander
        groupSw.Toggled += (_, _) =>
        {
            group["Valid"] = JsonValue.Create(groupSw.IsOn);
            App.Config.Save();
        };
        groupSw.AddHandler(Microsoft.UI.Xaml.UIElement.PointerPressedEvent,
            new Microsoft.UI.Xaml.Input.PointerEventHandler((s, e) => e.Handled = true), true);
        Grid.SetColumn(groupSw, 1); headerGrid.Children.Add(groupSw);

        var del = new Button { Content = "✕", FontSize = 11, MinWidth = 0, Padding = new Thickness(6, 2, 6, 2), VerticalAlignment = VerticalAlignment.Center };
        del.Click += (_, _) => { arr.RemoveAt(index); App.Config.Save(); Reload(); };
        del.AddHandler(Microsoft.UI.Xaml.UIElement.PointerPressedEvent,
            new Microsoft.UI.Xaml.Input.PointerEventHandler((s, e) => e.Handled = true), true);
        Grid.SetColumn(del, 2); headerGrid.Children.Add(del);
        exp.Header = headerGrid;

        var body = new StackPanel { Spacing = 10 };

        // 规则名
        var nameRow = new Grid { ColumnSpacing = 8 };
        nameRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(70) });
        nameRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        nameRow.Children.Add(new TextBlock { Text = "规则名", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary });
        var nameBox = new TextBox { Text = name, FontSize = 13, PlaceholderText = "例如 浏览器" };
        nameBox.TextChanged += (_, _) => { group["Name"] = JsonValue.Create(nameBox.Text); App.Config.Save(); };
        Grid.SetColumn(nameBox, 1); nameRow.Children.Add(nameBox);
        body.Children.Add(nameRow);

        // 匹配程序列表（逗号或换行分隔）
        body.Children.Add(new TextBlock { Text = "匹配的程序（每行一个，或逗号分隔，例如 msedge.exe）", FontSize = 12, Foreground = UiKit.Secondary });
        var matchText = match == null ? "" : string.Join("\n", ToStrList(match));
        var matchBox = new TextBox { Text = matchText, FontSize = 13, AcceptsReturn = true, TextWrapping = TextWrapping.Wrap, MinHeight = 64 };
        matchBox.LostFocus += (_, _) =>
        {
            var parts = matchBox.Text.Split(new[] { '\n', '\r', ',' }, StringSplitOptions.RemoveEmptyEntries);
            var na = new JsonArray();
            foreach (var p in parts) { var t = p.Trim(); if (t.Length > 0) na.Add(t); }
            group["Match"] = na;
            App.Config.Save();
        };
        body.Children.Add(matchBox);

        // 忽略全局手势
        var ig = new ToggleSwitch { IsOn = EdgePage.GetBool(group, "IgnoreGlobal", false), MinWidth = 0, OnContent = "是", OffContent = "否", Header = "忽略全局手势（该程序只用下面的专属手势）" };
        ig.Toggled += (_, _) => { group["IgnoreGlobal"] = JsonValue.Create(ig.IsOn); App.Config.Save(); };
        body.Children.Add(ig);

        // 子手势列表
        body.Children.Add(new TextBlock { Text = "该程序专属的手势", FontSize = 12, Foreground = UiKit.Secondary });
        var subHost = new StackPanel { Spacing = 8 };
        body.Children.Add(subHost);

        void RebuildSub()
        {
            subHost.Children.Clear();
            for (int j = 0; j < list.Count; j++)
                subHost.Children.Add(BuildSubGesture(list, j, RebuildSub));
            var addSub = new Button { Content = "＋ 添加手势", FontSize = 12 };
            addSub.Click += (_, _) =>
            {
                list.Add(new JsonObject
                {
                    ["Sign"] = "UP",
                    ["Name"] = "新动作",
                    ["Actions"] = new JsonArray(new JsonArray("SendKeys", "Ctrl+C")),
                    ["Valid"] = true,
                });
                App.Config.Save(); RebuildSub();
            };
            subHost.Children.Add(addSub);
        }
        RebuildSub();

        exp.Content = body;
        return exp;
    }

    private UIElement BuildSubGesture(JsonArray list, int j, Action rebuild)
    {
        var g = list[j] as JsonObject;
        if (g == null) { g = new JsonObject(); list[j] = g; }
        var sign = EdgePage.GetStr(g, "Sign", "");
        var name = EdgePage.GetStr(g, "Name", "");

        var card = new Border
        {
            Background = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["LayerFillColorDefaultBrush"],
            BorderBrush = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["CardStrokeColorDefaultBrush"],
            BorderThickness = new Thickness(1), CornerRadius = new CornerRadius(6), Padding = new Thickness(10, 8, 10, 8),
        };
        var stack = new StackPanel { Spacing = 8 };

        var top = new Grid { ColumnSpacing = 8 };
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(70) });
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(70) });
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        top.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        top.Children.Add(new TextBlock { Text = "手势名", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary });
        var signBox = new TextBox { Text = sign, FontSize = 13, PlaceholderText = "UP" };
        signBox.TextChanged += (_, _) => { g["Sign"] = JsonValue.Create(signBox.Text); App.Config.Save(); };
        Grid.SetColumn(signBox, 1); top.Children.Add(signBox);
        var nl = new TextBlock { Text = "动作名", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary };
        Grid.SetColumn(nl, 2); top.Children.Add(nl);
        var nameBox = new TextBox { Text = name, FontSize = 13, PlaceholderText = "复制" };
        nameBox.TextChanged += (_, _) => { g["Name"] = JsonValue.Create(nameBox.Text); App.Config.Save(); };
        Grid.SetColumn(nameBox, 3); top.Children.Add(nameBox);
        var sw = new ToggleSwitch { IsOn = EdgePage.GetBool(g, "Valid", true), MinWidth = 0, OnContent = "启用", OffContent = "停用", VerticalAlignment = VerticalAlignment.Center };
        sw.Toggled += (_, _) => { g["Valid"] = JsonValue.Create(sw.IsOn); App.Config.Save(); };
        Grid.SetColumn(sw, 4); top.Children.Add(sw);
        var del = new Button { Content = "✕", FontSize = 11, MinWidth = 0, Padding = new Thickness(6, 2, 6, 2) };
        del.Click += (_, _) => { list.RemoveAt(j); App.Config.Save(); rebuild(); };
        Grid.SetColumn(del, 5); top.Children.Add(del);
        stack.Children.Add(top);

        var actionsArr = g["Actions"] as JsonArray;
        if (actionsArr == null) { actionsArr = new JsonArray(); g["Actions"] = actionsArr; }
        stack.Children.Add(ActionEditor.Build(actionsArr, _ => App.Config.Save()));

        card.Child = stack;
        return card;
    }

    private static List<string> ToStrList(JsonArray a)
    {
        var r = new List<string>();
        foreach (var n in a) r.Add(n?.GetValue<string>() ?? "");
        return r;
    }
}
