using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
using System.Text.Json.Nodes;

namespace MouseInk.App.Views;

/// <summary>通用 JSON 配置编辑器：复杂列表页阶段 1 用其编辑原始数据，阶段 3 升级为可视化。</summary>
public sealed class JsonEditorPage : Page
{
    private readonly Services.ConfigService _cfg = App.Config;
    private readonly string _key;
    private readonly TextBox _editor;
    private bool _loading;

    public JsonEditorPage(string key, string title, string subtitle)
    {
        _key = key;
        var root = new ScrollViewer { VerticalScrollBarVisibility = ScrollBarVisibility.Auto };
        var panel = new StackPanel();
        panel.Children.Add(new TextBlock { Text = title, FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold, Margin = new Thickness(0,0,0,4) });
        panel.Children.Add(new TextBlock { Text = subtitle, FontSize = 13,
            Foreground = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["TextFillColorSecondaryBrush"], Margin = new Thickness(0,0,0,14) });
        _editor = new TextBox { AcceptsReturn = true, TextWrapping = TextWrapping.Wrap,
            FontFamily = new Microsoft.UI.Xaml.Media.FontFamily("Consolas"), FontSize = 13, MinHeight = 420,
            Header = "配置 JSON（格式与原版 MouseInc.json 一致）" };
        _editor.TextChanged += (_, _) => { if (!_loading) Status.Text = "未保存的更改"; };
        panel.Children.Add(_editor);
        var buttons = new StackPanel { Orientation = Orientation.Horizontal, Spacing = 10, Margin = new Thickness(0,12,0,0) };
        var save = new Button { Content = "保存" }; save.Click += Save_Click;
        var reset = new Button { Content = "重新载入" }; reset.Click += (_, _) => Load();
        Status = new TextBlock { VerticalAlignment = VerticalAlignment.Center,
            Foreground = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["TextFillColorSecondaryBrush"] };
        buttons.Children.Add(save); buttons.Children.Add(reset); buttons.Children.Add(Status);
        panel.Children.Add(buttons);
        root.Content = panel;
        Content = root;
        Loaded += (_, _) => Load();
    }

    private TextBlock Status { get; }

    private void Load()
    {
        _loading = true;
        _editor.Text = _cfg.Current[_key]?.ToJsonString(new System.Text.Json.JsonSerializerOptions { WriteIndented = true }) ?? "[]";
        Status.Text = "已载入";
        _loading = false;
    }

    private void Save_Click(object sender, RoutedEventArgs e)
    {
        try
        {
            var node = JsonNode.Parse(_editor.Text);
            _cfg.Current[_key] = node;
            _cfg.Save();
            Status.Text = "已保存并生效";
        }
        catch (System.Exception ex) { Status.Text = "JSON 格式错误：" + ex.Message; }
    }
}
