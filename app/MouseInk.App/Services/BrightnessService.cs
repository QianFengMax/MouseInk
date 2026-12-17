using System;
using System.Management;
using MouseInk.App.Native;

namespace MouseInk.App.Services;

/// <summary>
/// 屏幕亮度：使用 WMI 硬件亮度（root\wmi → WmiMonitorBrightnessMethods.WmiSetBrightness）。
/// 注意：绝不使用 SetDeviceGammaRamp 伽马调节（主人明确要求）。
/// 复用同一个 WMI 对象，单次调用约 15~45ms，避免每次滚轮都重新枚举（首次枚举约 60~180ms）。
/// </summary>
public static class BrightnessService
{
    private static readonly object _gate = new();
    private static ManagementObject? _methods;
    private static DateTime _lastFail = DateTime.MinValue;

    /// <summary>读取当前亮度百分比；不支持时返回 -1。</summary>
    public static int GetCurrent()
    {
        try
        {
            using var searcher = new ManagementObjectSearcher(
                new ManagementScope(@"\\.\root\wmi"),
                new ObjectQuery("SELECT CurrentBrightness FROM WmiMonitorBrightness"));
            foreach (ManagementObject mo in searcher.Get())
            {
                var v = mo["CurrentBrightness"];
                if (v != null) return Convert.ToInt32(v);
            }
        }
        catch { }
        return -1;
    }

    /// <summary>设置亮度（自动夹到 0~100），成功返回 true。</summary>
    public static bool Set(int percent)
    {
        percent = Math.Clamp(percent, 0, 100);
        lock (_gate)
        {
            try
            {
                var obj = EnsureMethods();
                if (obj == null) return false;
                using var inParams = obj.GetMethodParameters("WmiSetBrightness");
                inParams["Brightness"] = (byte)percent;
                inParams["Timeout"] = (uint)0;
                using var outParams = obj.InvokeMethod("WmiSetBrightness", inParams, null);
                return outParams != null;
            }
            catch (Exception ex)
            {
                // 出错就丢弃缓存对象，下次重建
                _methods?.Dispose();
                _methods = null;
                if ((DateTime.UtcNow - _lastFail).TotalSeconds > 30)
                {
                    _lastFail = DateTime.UtcNow;
                    CoreApi.LogDiag?.Invoke("brightness: WMI failed: " + ex.Message);
                }
                return false;
            }
        }
    }

    private static ManagementObject? EnsureMethods()
    {
        if (_methods != null) return _methods;
        var scope = new ManagementScope(@"\\.\root\wmi");
        scope.Connect();
        using var searcher = new ManagementObjectSearcher(
            scope, new ObjectQuery("SELECT * FROM WmiMonitorBrightnessMethods WHERE Active = TRUE"));
        foreach (ManagementObject mo in searcher.Get())
        {
            _methods = mo;
            return _methods;
        }
        return null;
    }

    /// <summary>由核心回调（mi_set_brightness_callback）触发。
    /// 注意：不要回传 ReportBrightness（核心已乐观更新，回传会干扰缓存）；
    /// 只在真正设置成功后回传 BrightnessApplied，让核心弹 OSD，保证显示的数值真实。</summary>
    public static void OnCoreRequest(int percent)
    {
        System.Threading.Tasks.Task.Run(() =>
        {
            try
            {
                if (Set(percent)) CoreApi.BrightnessApplied(percent);
            }
            catch { }
        });
    }
}
