using Microsoft.UI.Xaml;
using Microsoft.UI.Xaml.Controls;
namespace MouseInk.App.Views;

public sealed class MatchCustomPage : ContentControl
{
    public MatchCustomPage()
    {
        HorizontalContentAlignment = HorizontalAlignment.Stretch;
        VerticalContentAlignment = VerticalAlignment.Stretch;
        Content = new MatchCustomEditor("特定动作", "按程序分组的手势动作：为某些程序单独指定手势（Match 列表 + List）", "＋ 添加规则");
    }
}
