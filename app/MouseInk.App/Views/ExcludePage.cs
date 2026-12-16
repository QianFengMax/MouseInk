using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using MouseInk.App.Localization;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

public sealed class ExcludePage : Page
{
    private readonly TextBox _input = new() { PlaceholderText = "" };
    private readonly StackPanel _list = new() { Spacing = 2 };

    public ExcludePage()
    {
        _input.PlaceholderText = Strings.T("program_name");
        var root = UiKit.Stack(0);
        root.Children.Add(UiKit.Header(Strings.T("exclude")));
        var addRow = new Grid { ColumnSpacing = 8, Margin = new Thickness(0, 0, 0, 8) };
        addRow.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
        addRow.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
        addRow.Children.Add(_input);
        var addBtn = new Button { Content = Strings.T("add") };
        addBtn.Click += (_, _) => AddExclude(_input.Text);
        _input.KeyDown += (_, e) => { if (e.Key == Windows.System.VirtualKey.Enter) AddExclude(_input.Text); };
        Grid.SetColumn(addBtn, 1);
        addRow.Children.Add(addBtn);
        root.Children.Add(UiKit.Card(addRow));
        root.Children.Add(UiKit.Card(_list));
        Content = UiKit.Scroll(root);
        Loaded += (_, _) => Reload();
    }

    private JsonArray Arr => App.Config.GetArray("Excludes");

    private void Reload()
    {
        _list.Children.Clear();
        var arr = Arr;
        if (arr.Count == 0)
        {
            _list.Children.Add(new TextBlock { Text = Strings.T("no_data"), Foreground = UiKit.Secondary, FontSize = 13 });
            return;
        }
        for (int i = 0; i < arr.Count; i++)
        {
            var name = arr[i]?.GetValue<string>() ?? "";
            var row = new Grid { ColumnSpacing = 8, Padding = new Thickness(0, 4, 0, 4) };
            row.ColumnDefinitions.Add(new ColumnDefinition { Width = new GridLength(1, GridUnitType.Star) });
            row.ColumnDefinitions.Add(new ColumnDefinition { Width = GridLength.Auto });
            row.Children.Add(new TextBlock { Text = name, FontSize = 13, VerticalAlignment = VerticalAlignment.Center });
            var del = new Button { Content = "✕", FontSize = 12 };
            var idx = i;
            del.Click += (_, _) => { if (idx < Arr.Count) { Arr.RemoveAt(idx); App.Config.Save(); Reload(); } };
            Grid.SetColumn(del, 1);
            row.Children.Add(del);
            _list.Children.Add(row);
        }
    }

    private void AddExclude(string raw)
    {
        var n = raw.Trim().ToLowerInvariant();
        if (string.IsNullOrEmpty(n)) return;
        if (!n.Contains('.')) n += ".exe";
        foreach (var e in Arr) if ((e?.GetValue<string>() ?? "").ToLowerInvariant() == n) return;
        Arr.Add(JsonValue.Create(n));
        App.Config.Save();
        _input.Text = "";
        Reload();
    }
}
