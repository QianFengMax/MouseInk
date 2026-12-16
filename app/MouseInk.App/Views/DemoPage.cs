using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;

namespace MouseInk.App.Views;

public sealed class DemoPage : ContentControl
{
    public DemoPage()
    {
        var sp = new StackPanel { Spacing = 10 };
        sp.Children.Add(new TextBlock { Text = "动作示例", FontSize = 22, FontWeight = Microsoft.UI.Text.FontWeights.SemiBold });
        sp.Children.Add(new TextBlock
        {
            Text = "动作命名格式（全部忽略大小写）：",
            Foreground = UiKit.Secondary
        });
        var demo = @"[""Window"", ""Maximize""]        窗口最大化/还原
[""Window"", ""Minimize""]        窗口最小化
[""Window"", ""Top""]             窗口置顶
[""Window"", ""Center""]          窗口居中
[""Window"", ""Close""]           关闭窗口
[""Window"", ""CloseSimilar""]    关闭相似窗口
[""Window"", ""HideTray""]        隐藏窗口到托盘
[""Window"", ""ShowTray""]        恢复所有隐藏窗口

[""SendKeys"", ""Ctrl+C""]         发送按键
[""SendKeys"", ""Ctrl+C"", ""NOACTIVATE""]  不激活窗口
[""SendClick"", ""Right""]       鼠标点击（left/right/middle/x1/x2）
[""MouseMove"", ""start_x"", ""start_y""]  移动鼠标

[""Execute"", ""notepad.exe""]     运行程序
[""Execute"", ""https://x.com/?q=%clipboard%""]  打开 URL（自动 urlencode）
[""Execute"", ""cmd"" , ""admin""]  管理员运行

[""Screenshot"", ""ToClipboard""]  截图（手势包围盒）
[""Screenshot"", ""Stick""]        贴图
[""Screenshot"", ""OCR""]          识别文字
[""Snapshot"", ""ToClipboard""]    框选截图
[""ScreenshotHQ"", ""ToFile"", ""DrawCursor""]  高质量截图

[""Algorithm"", ""b64encode"", ""%clipboard%""]  Base64 编码
[""Algorithm"", ""md5"", ""%clipboard%""]      MD5
[""Explorer"", ""select"", ""%fullpath%""]     在资源管理器中显示
[""SetBrightness"", ""UP""]        亮度 +5
[""Internal"", ""Pause""]          暂停/恢复

变量：%clipboard% %tempstr% %appdir% %filepath% %filename% %pid% %port%";
        sp.Children.Add(new TextBlock { Text = demo, FontFamily = new Microsoft.UI.Xaml.Media.FontFamily("Consolas"), FontSize = 12, TextWrapping = TextWrapping.Wrap });
        Content = UiKit.Scroll(sp);
    }
}
