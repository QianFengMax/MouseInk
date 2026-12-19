using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
namespace MouseInk.App.Views;

public sealed class CustomMatchPage : ContentControl
{
    public CustomMatchPage()
    {
        HorizontalContentAlignment = HorizontalAlignment.Stretch;
        VerticalContentAlignment = VerticalAlignment.Stretch;
        Content = new MatchCustomEditor("自定义匹配", "按程序覆盖配置：为指定程序单独设置手势规则（Name / Match / List）", "＋ 添加规则");
    }
}
