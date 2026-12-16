namespace MouseInk.App.Views;

/// <summary>触发角配置页。</summary>
public sealed partial class CornerPage : JsonEditorPage
{
    public CornerPage() : base("HotCorner", "触发角", "鼠标移到屏幕四角时触发动作。配置结构：{ Open, TopLeft/TopRight/BottomLeft/BottomRight: { Valid, Actions, Name } }") { }
}
