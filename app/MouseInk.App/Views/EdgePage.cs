namespace MouseInk.App.Views;

/// <summary>边缘滚动配置页。</summary>
public sealed partial class EdgePage : JsonEditorPage
{
    public EdgePage() : base("WheelEdge", "边缘滚动", "鼠标移到屏幕四边滚动时触发动作。配置结构：{ Open, Left/Top/Right/Bottom: { Valid, UpActions, DownActions, PressActions, Name } }") { }
}
