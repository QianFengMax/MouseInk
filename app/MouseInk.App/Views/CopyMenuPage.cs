using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using System;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

/// <summary>快捷菜单（复制增强）：选中文字后按住 Ctrl 快速双击 C，弹出的快捷操作菜单。</summary>
public sealed class CopyMenuPage : Page
{
    private readonly StackPanel _list = new() { Spacing = 8 };

    public CopyMenuPage()
    {
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("copy_menu"),
            "选中文字后，按住 Ctrl 再快速按两次 C，弹出这个快捷菜单，对剪贴板内容做搜索 / 翻译 / 编码等操作"));

        var mgr = App.Config.GetObject("ClipboardManager");

        var openRow = UiKit.SwitchRow("启用快捷菜单", "关闭后连按两次 Ctrl+C 不再弹出菜单", EdgePage.GetBool(mgr, "Open", true), v =>
        {
            mgr["Open"] = JsonValue.Create(v); App.Config.Save();
        });
        root.Children.Add(UiKit.Card(openRow));

        root.Children.Add(UiKit.Card(new TextBlock
        {
            Text = "菜单项说明：\n• 普通菜单项：点一下执行其动作（可含多条动作，会依次执行）。\n• 分割线：名称为空、且没有动作，用来在菜单里分隔不同分组。\n• 分组(子菜单)：有名称但没有动作，会把后面的项折叠到它下面成为子菜单。",
            FontSize = 12, Foreground = UiKit.Secondary, TextWrapping = TextWrapping.Wrap,
        }));

        var toolbar = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8, Margin = new Thickness(0, 4, 0, 4) };
        var addItem = new Button { Content = "＋ 普通菜单项", FontSize = 12 };
        addItem.Click += (_, _) => AddEntry("新菜单项", new JsonArray(new JsonArray("SendKeys", "Ctrl+C")));
        var addSep = new Button { Content = "＋ 分割线", FontSize = 12 };
        addSep.Click += (_, _) => AddEntry("", new JsonArray());
        var addGroup = new Button { Content = "＋ 分组(子菜单)", FontSize = 12 };
        addGroup.Click += (_, _) => AddEntry("新分组", new JsonArray());
        toolbar.Children.Add(addItem);
        toolbar.Children.Add(addSep);
        toolbar.Children.Add(addGroup);
        root.Children.Add(UiKit.Card(toolbar));

        root.Children.Add(UiKit.Card(_list));

        Content = UiKit.Scroll(root);
        Loaded += (_, _) => Reload();
    }

    private JsonArray Menu => App.Config.GetObject("ClipboardManager").GetOrCreateArray("Menu");

    private void AddEntry(string name, JsonArray actions)
    {
        var obj = new JsonObject { ["Name"] = name, ["Actions"] = actions, ["Valid"] = true };
        Menu.Add(obj);
        App.Config.Save();
        Reload();
    }

    private void Reload()
    {
        _list.Children.Clear();
        var menu = Menu;
        if (menu.Count == 0)
            _list.Children.Add(new TextBlock { Text = "还没有菜单项，点击上方按钮添加", FontSize = 13, Foreground = UiKit.Secondary });
        for (int i = 0; i < menu.Count; i++)
            _list.Children.Add(BuildRow(menu, i));
    }

    private UIElement BuildRow(JsonArray menu, int index)
    {
        var item = menu[index] as JsonObject;
        if (item == null) { item = new JsonObject(); menu[index] = item; }

        var actionsArr = item["Actions"] as JsonArray;
        var name = EdgePage.GetStr(item, "Name", "");
        bool isDivider = string.IsNullOrEmpty(name) && (actionsArr == null || actionsArr.Count == 0);
        bool isGroup = !string.IsNullOrEmpty(name) && (actionsArr == null || actionsArr.Count == 0);

        var kind = isDivider ? "分割线" : isGroup ? "分组 / 子菜单" : "普通菜单项";

        // 头行：类型+名称 | 上移 下移 删除 | 开关 | 箭头
        var head = new Grid { ColumnSpacing = 6 };
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        head.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

        var titleStack = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 8, VerticalAlignment = VerticalAlignment.Center };
        titleStack.Children.Add(new TextBlock { Text = kind, FontSize = 11, Foreground = UiKit.Secondary, VerticalAlignment = VerticalAlignment.Center });
        titleStack.Children.Add(new TextBlock { Text = string.IsNullOrEmpty(name) ? "（无名称）" : name, FontSize = 14, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, VerticalAlignment = VerticalAlignment.Center });
        head.Children.Add(titleStack);

        // 上移/下移/删除
        var ops = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 2, VerticalAlignment = VerticalAlignment.Center };
        var up = new Button { Content = "▲", FontSize = 11, MinWidth = 0, Padding = new Thickness(6, 2, 6, 2) };
        up.IsEnabled = index > 0;
        up.Click += (_, _) => { Swap(menu, index, index - 1); App.Config.Save(); Reload(); };
        var down = new Button { Content = "▼", FontSize = 11, MinWidth = 0, Padding = new Thickness(6, 2, 6, 2) };
        down.IsEnabled = index < menu.Count - 1;
        down.Click += (_, _) => { Swap(menu, index, index + 1); App.Config.Save(); Reload(); };
        var del = new Button { Content = "✕", FontSize = 11, MinWidth = 0, Padding = new Thickness(6, 2, 6, 2) };
        del.Click += (_, _) => { menu.RemoveAt(index); App.Config.Save(); Reload(); };
        ops.Children.Add(up); ops.Children.Add(down); ops.Children.Add(del);
        Grid.SetColumn(ops, 1); head.Children.Add(ops);

        // 分割线：无开关/箭头/内容
        if (isDivider)
        {
            var stack0 = new StackPanel { Spacing = 6 };
            stack0.Children.Add(head);
            stack0.Children.Add(new Border
            {
                Height = 1, Margin = new Thickness(0, 4, 0, 4),
                Background = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["DividerStrokeColorDefaultBrush"],
            });
            return UiKit.Card(stack0, 4);
        }

        // 启用开关
        var validSw = new ToggleSwitch { IsOn = EdgePage.GetBool(item, "Valid", true), MinWidth = 0, OnContent = "启用", OffContent = "停用", VerticalAlignment = VerticalAlignment.Center };
        validSw.Toggled += (_, _) => { item["Valid"] = JsonValue.Create(validSw.IsOn); App.Config.Save(); };
        Grid.SetColumn(validSw, 2); head.Children.Add(validSw);

        // 展开箭头
        var chevron = new Button
        {
            Content = "▸", FontSize = 12, MinWidth = 0, Padding = new Thickness(8, 2, 8, 2),
            Background = new Microsoft.UI.Xaml.Media.SolidColorBrush(Microsoft.UI.Colors.Transparent),
            BorderThickness = new Thickness(0), VerticalAlignment = VerticalAlignment.Center,
        };
        Grid.SetColumn(chevron, 3); head.Children.Add(chevron);

        // 展开内容：名称 + 动作
        var body = new StackPanel { Spacing = 8 };
        var nameRow = new Grid { ColumnSpacing = 8 };
        nameRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(70) });
        nameRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        nameRow.Children.Add(new TextBlock { Text = "名称", FontSize = 12, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary });
        var nameBox = new TextBox { Text = name, FontSize = 13, PlaceholderText = "菜单里显示的名字" };
        nameBox.TextChanged += (_, _) => { item["Name"] = JsonValue.Create(nameBox.Text); App.Config.Save(); };
        Grid.SetColumn(nameBox, 1); nameRow.Children.Add(nameBox);
        body.Children.Add(nameRow);

        var actionArea = new StackPanel { Spacing = 6 };
        var label = isGroup ? "分组本身不含动作（下面的菜单项会成为它的子项）" : "点击后执行的动作";
        actionArea.Children.Add(new TextBlock { Text = label, FontSize = 12, Foreground = UiKit.Secondary });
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

    private static void Swap(JsonArray menu, int a, int b)
    {
        if (a < 0 || b < 0 || a >= menu.Count || b >= menu.Count) return;
        var na = menu[a]?.DeepClone();
        var nb = menu[b]?.DeepClone();
        menu[a] = nb;
        menu[b] = na;
    }
}

internal static class JsonObjectExt
{
    public static JsonArray GetOrCreateArray(this JsonObject o, string key)
    {
        if (o[key] is JsonArray a) return a;
        var n = new JsonArray();
        o[key] = n;
        return n;
    }
}
