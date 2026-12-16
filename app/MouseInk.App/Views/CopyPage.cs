namespace MouseInk.App.Views;

/// <summary>复制增强配置页。</summary>
public sealed partial class CopyPage : JsonEditorPage
{
    public CopyPage() : base("ClipboardManager", "复制增强", "两次 Ctrl+C 弹出的快捷菜单。配置结构：{ Open, Menu: [{ Valid, Name, Actions }] }，Name 为空生成分隔线") { }
}
