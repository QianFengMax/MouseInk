using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace MouseInk.App.Views;

public sealed partial class AboutPage : Page
{
    public AboutPage()
    {
        var panel = new StackPanel { Spacing = 10 };
        panel.Children.Add(new TextBlock { Text = "MouseInk", FontSize = 24, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold });
        panel.Children.Add(new TextBlock { Text = "WinUI 3 + Rust 重写版 · 阶段 1", FontSize = 14,
            Foreground = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["TextFillColorSecondaryBrush"] });
        panel.Children.Add(new TextBlock { Text = "原生 WinUI 3 界面 + Rust 核心引擎（低级鼠标钩子 / $1 手势识别 / 动作分发）。", TextWrapping = TextWrapping.Wrap });
        panel.Children.Add(new TextBlock { Text = "配置文件：" + App.Config.FilePath, FontSize = 12, TextWrapping = TextWrapping.Wrap,
            Foreground = (Microsoft.UI.Xaml.Media.Brush)Application.Current.Resources["TextFillColorSecondaryBrush"] });
        panel.Children.Add(new TextBlock { Text = "核心版本：" + Native.CoreApi.Version, FontSize = 12 });
        Content = new ScrollViewer { Content = panel };
    }
}
