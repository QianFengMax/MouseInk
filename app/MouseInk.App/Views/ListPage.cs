namespace MouseInk.App.Views;

/// <summary>手势列表配置页。</summary>
public sealed partial class ListPage : JsonEditorPage
{
    public ListPage() : base("MatchGlobal", "手势列表", "通用手势 MatchGlobal 与按程序手势 MatchCustom。这里编辑原始 JSON（阶段 3 提供可视化手势绘制）") { }
}
