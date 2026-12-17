using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text.Json;

namespace MouseInk.App.Native;

/// <summary>Rust 核心 FFI 封装（C ABI, cdecl）。所有字符串为 UTF-8 NUL 结尾。</summary>
internal static unsafe class CoreApi
{
    private const string Dll = "mouseink_core.dll";

    [StructLayout(LayoutKind.Sequential)] public struct MiPoint { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)] public struct MiRecognition
    {
        public IntPtr Sign, Name;
        public float Confidence;
    }
    [StructLayout(LayoutKind.Sequential)]
    public struct MiCallbacks
    {
        public IntPtr OnGestureStarted;
        public IntPtr OnGestureRecognized;   // void(const char*, const char*)
        public IntPtr OnGestureFailed;
        public IntPtr OnInternal;             // void(const char*)
        public IntPtr OnCapture;              // void(const char*)
        public IntPtr OnError;                // void(int, const char*)
    }

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_version")]
    private static extern IntPtr mi_version_raw();
    public static string Version => Marshal.PtrToStringUTF8(mi_version_raw()) ?? "";

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_init")]
    private static extern int mi_init_raw(byte* configJson);
    public static int Init(string configJson)
    {
        var p = Utf8(configJson);
        try { return mi_init_raw((byte*)p); } finally { Marshal.FreeHGlobal(p); }
    }

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_set_callbacks")]
    private static extern void mi_set_callbacks_raw(MiCallbacks* cbs);
    public static void SetCallbacks(Action? started, Action<string, string>? recognized, Action? failed,
        Action<string>? internalCmd, Action<JsonElement>? capture, Action<int, string>? error)
    {
        _started = started; _recognized = recognized; _failed = failed;
        _internal = internalCmd; _capture = capture; _error = error;
        var cbs = new MiCallbacks
        {
            OnGestureStarted = Marshal.GetFunctionPointerForDelegate(_startedCb),
            OnGestureRecognized = Marshal.GetFunctionPointerForDelegate(_recognizedCb),
            OnGestureFailed = Marshal.GetFunctionPointerForDelegate(_failedCb),
            OnInternal = Marshal.GetFunctionPointerForDelegate(_internalCb),
            OnCapture = Marshal.GetFunctionPointerForDelegate(_captureCb),
            OnError = Marshal.GetFunctionPointerForDelegate(_errorCb),
        };
        mi_set_callbacks_raw(&cbs);
    }

    // 保持委托存活，防止 GC 回收
    private static readonly OnGestureStartedDelegate _startedCb = () => _started?.Invoke();
    private static readonly OnGestureRecognizedDelegate _recognizedCb = (s, n) =>
        _recognized?.Invoke(Marshal.PtrToStringUTF8(s) ?? "", Marshal.PtrToStringUTF8(n) ?? "");
    private static readonly OnGestureFailedDelegate _failedCb = () => _failed?.Invoke();
    private static readonly OnStringDelegate _internalCb = s => _internal?.Invoke(Marshal.PtrToStringUTF8(s) ?? "");
    private static readonly OnStringDelegate _captureCb = s =>
    {
        var text = Marshal.PtrToStringUTF8(s) ?? "";
        try { using var doc = JsonDocument.Parse(text); _capture?.Invoke(doc.RootElement.Clone()); } catch { }
    };
    private static readonly OnErrorDelegate _errorCb = (c, m) => _error?.Invoke(c, Marshal.PtrToStringUTF8(m) ?? "");

    private static Action? _started;
    private static Action<string, string>? _recognized;
    private static Action? _failed;
    private static Action<string>? _internal;
    private static Action<JsonElement>? _capture;
    private static Action<int, string>? _error;

    [UnmanagedFunctionPointer(CallingConvention.Cdecl)] private delegate void OnGestureStartedDelegate();
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)] private delegate void OnGestureRecognizedDelegate(IntPtr sign, IntPtr name);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)] private delegate void OnGestureFailedDelegate();
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)] private delegate void OnStringDelegate(IntPtr s);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)] private delegate void OnErrorDelegate(int code, IntPtr msg);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)] private delegate void OnOcrImageDelegate(IntPtr data, UIntPtr len);
    [UnmanagedFunctionPointer(CallingConvention.Cdecl)] private delegate void OnBrightnessDelegate(int percent);

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_start")] public static extern int mi_start();
    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_stop")] public static extern void mi_stop();
    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_pause")] public static extern void mi_pause(int pause);
    public static bool IsPaused { get; private set; }
    public static void SetPause(bool value) { IsPaused = value; mi_pause(value ? 1 : 0); }
    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_get_config_json")] private static extern IntPtr mi_get_config_json_raw();
    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_set_config_json")] private static extern int mi_set_config_json_raw(byte* json);
    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_free_string")] private static extern void mi_free_string_raw(IntPtr p);
    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_free_recognition")] private static extern void mi_free_recognition_raw(IntPtr p);

    public static string GetConfigJson()
    {
        var p = mi_get_config_json_raw();
        try { return Marshal.PtrToStringUTF8(p) ?? "{}"; }
        finally { mi_free_string_raw(p); }
    }
    public static bool SetConfigJson(string json)
    {
        var p = Utf8(json);
        try { return mi_set_config_json_raw((byte*)p) == 0; } finally { Marshal.FreeHGlobal(p); }
    }

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_recognize")] private static extern IntPtr mi_recognize_raw(MiPoint* pts, int len, int sensitive);
    public static (string Sign, float Confidence) Recognize(IReadOnlyList<(int x, int y)> points, int sensitive)
    {
        if (points.Count < 3) return ("", 0);
        var arr = new MiPoint[points.Count];
        for (int i = 0; i < arr.Length; i++) { arr[i] = new MiPoint { X = points[i].x, Y = points[i].y }; }
        fixed (MiPoint* p = arr)
        {
            var r = mi_recognize_raw(p, arr.Length, sensitive);
            if (r == IntPtr.Zero) return ("", 0);
            var rec = Marshal.PtrToStructure<MiRecognition>(r);
            var sign = Marshal.PtrToStringUTF8(rec.Sign) ?? "";
            var conf = rec.Confidence;
            mi_free_recognition_raw(r);
            return (sign, conf);
        }
    }

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_set_ocr_callback")]
    private static extern void mi_set_ocr_callback_raw(IntPtr cb);
    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_ocr_result")]
    private static extern void mi_ocr_result_raw(byte* utf8);
    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_ocr_error")]
    private static extern void mi_ocr_error_raw(byte* utf8);

    private static Action<byte[]>? _ocr;
    private static readonly OnOcrImageDelegate _ocrCb = (data, len) =>
    {
        if (data == IntPtr.Zero || len == UIntPtr.Zero) return;
        try
        {
            int n = checked((int)len.ToUInt64());
            var bytes = new byte[n];
            Marshal.Copy(data, bytes, 0, n);
            _ocr?.Invoke(bytes);
        }
        catch { }
    };

    public static void SetOcrHandler(Action<byte[]> handler)
    {
        _ocr = handler;
        mi_set_ocr_callback_raw(Marshal.GetFunctionPointerForDelegate(_ocrCb));
    }
    public static void OcrResult(string text)
    {
        var p = Utf8(text ?? "");
        try { mi_ocr_result_raw((byte*)p); } finally { Marshal.FreeHGlobal(p); }
    }
    public static void OcrError(string message)
    {
        var p = Utf8(message ?? "");
        try { mi_ocr_error_raw((byte*)p); } finally { Marshal.FreeHGlobal(p); }
    }

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_set_brightness_callback")]
    private static extern void mi_set_brightness_callback_raw(IntPtr cb);
    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_brightness_report")]
    private static extern void mi_brightness_report_raw(int current);

    private static Action<int>? _brightness;
    private static readonly OnBrightnessDelegate _brightnessCb = percent => _brightness?.Invoke(percent);

    public static void SetBrightnessHandler(Action<int> handler)
    {
        _brightness = handler;
        mi_set_brightness_callback_raw(Marshal.GetFunctionPointerForDelegate(_brightnessCb));
        // 把实际亮度同步给核心，避免核心用硬编码 100 当起点
        var cur = Services.BrightnessService.GetCurrent();
        if (cur >= 0) mi_brightness_report_raw(cur);
    }
    public static void ReportBrightness(int current) => mi_brightness_report_raw(current);

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_brightness_applied")]
    private static extern void mi_brightness_applied_raw(int current);
    /// <summary>亮度已成功生效：让核心弹 OSD（显示的数值一定真实）</summary>
    public static void BrightnessApplied(int current) => mi_brightness_applied_raw(current);

    /// <summary>诊断日志写入 core.log（由 Rust 落盘）</summary>
    public static Action<string>? LogDiag;

    [DllImport(Dll, CallingConvention = CallingConvention.Cdecl, EntryPoint = "mi_execute_action")] private static extern int mi_execute_action_raw(byte* actionJson);
    public static bool ExecuteAction(string actionJson)
    {
        var p = Utf8(actionJson);
        try { return mi_execute_action_raw((byte*)p) == 0; } finally { Marshal.FreeHGlobal(p); }
    }

    private static IntPtr Utf8(string s)
    {
        var bytes = System.Text.Encoding.UTF8.GetBytes(s + "\0");
        var p = Marshal.AllocHGlobal(bytes.Length);
        Marshal.Copy(bytes, 0, p, bytes.Length);
        return p;
    }
}
