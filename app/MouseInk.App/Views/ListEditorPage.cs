using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using System;
using System.Collections.Generic;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

/// <summary>列表项编辑页（通用手势 / 热键 / 快捷菜单 / 边缘滚动 ...）。</summary>
public sealed class ListEditorPage : Page
{
    private readonly string _key;          // 顶层配置键
    private readonly string _title;
    private readonly string _subtitle;
    private readonly List<string> _columns; // 每列的显示名（从 JSON 对象取）
    private readonly ListView _list = new();

    public ListEditorPage(string key, string title, string subtitle, List<string> columns)
    {
        _key = key; _title = title; _subtitle = subtitle; _columns = columns;
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(_title, _subtitle, Strings.T("add"), () => AddItem()));
        root.Children.Add(UiKit.Card(_list));
        Content = UiKit.Scroll(root);
        Loaded += (_, _) => Reload();
    }

    private JsonArray Arr => App.Config.GetArray(_key);

    private void Reload()
    {
        _list.Items.Clear();
        var arr = Arr;
        for (int i = 0; i < arr.Count; i++)
            _list.Items.Add(BuildRow(i, arr[i] as JsonObject));
        if (arr.Count == 0)
            _list.Items.Add(new TextBlock { Text = Strings.T("no_data"), Foreground = UiKit.Secondary });
    }

    private UIElement BuildRow(int index, JsonObject? item)
    {
        item ??= new JsonObject();
        var g = new Grid { ColumnSpacing = 8, Padding = new Thickness(0, 6, 0, 6) };
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        g.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });

        var fields = new StackPanel { Spacing = 4 };
        var editors = new List<Func<object?>>();

        foreach (var col in _columns)
        {
            var val = item[col];
            string text = val switch
            {
                JsonArray a => a.ToJsonString(),
                null => "",
                _ => val.ToString()
            };
            var row = new Grid { ColumnSpacing = 8 };
            row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(120) });
            row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            row.Children.Add(new TextBlock { Text = col, FontSize = 13, VerticalAlignment = VerticalAlignment.Center, Foreground = UiKit.Secondary });
            var tb = new TextBox { Text = text, FontSize = 13 };
            Grid.SetColumn(tb, 1);
            row.Children.Add(tb);
            fields.Children.Add(row);
            var key = col;
            editors.Add(() => tb.Text);
        }

        // 底部：保存按钮
        var btns = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 6, VerticalAlignment = VerticalAlignment.Center };
        var save = new Button { Content = Strings.T("save"), FontSize = 12 };
        save.Click += (_, _) =>
        {
            var cur = Arr[index] as JsonObject ?? new JsonObject();
            for (int c = 0; c < _columns.Count; c++)
            {
                var key = _columns[c];
                var text = (editors[c]() as string) ?? "";
                if (key == "Actions" || key == "Data")
                {
                    try { cur[key] = JsonNode.Parse(text); } catch { }
                }
                else if (key == "Valid")
                {
                    if (bool.TryParse(text, out var b)) cur[key] = b;
                }
                else if (key == "Match")
                {
                    try { cur[key] = JsonNode.Parse(text); } catch { }
                }
                else
                {
                    cur[key] = JsonValue.Create(text);
                }
            }
            App.Config.Save();
            Reload();
        };
        var del = new Button { Content = "✕", FontSize = 12 };
        del.Click += (_, _) =>
        {
            if (index >= 0 && index < Arr.Count) { Arr.RemoveAt(index); App.Config.Save(); Reload(); }
        };
        btns.Children.Add(save);
        btns.Children.Add(del);
        g.Children.Add(fields);
        Grid.SetColumn(btns, 1);
        g.Children.Add(btns);
        return UiKit.Card(g, 4);
    }

    private void AddItem()
    {
        var item = new JsonObject();
        foreach (var col in _columns)
        {
            item[col] = col == "Valid" ? JsonValue.Create(true)
                : col == "Actions" ? JsonNode.Parse("[[\"SendKeys\",\"Ctrl+C\"]]")
                : JsonValue.Create("");
        }
        Arr.Add(item);
        App.Config.Save();
        Reload();
    }
}
