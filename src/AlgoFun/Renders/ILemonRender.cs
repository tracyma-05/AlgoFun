using AlgoFun.DataStructures;
using SkiaSharp;

namespace AlgoFun.Renders;

public interface ILemonRender : IDataStructure
{
    void PaintSurface(SKSurface surface, SKImageInfo info);
    event EventHandler? RefreshRequested;
    bool ReInit { get; set; }
    int Delay { get; set; }
    bool IsDebug { get; set; }

    /// <summary>逻辑画布宽度，供外层 ScrollViewer 使用。</summary>
    int CanvasWidth { get; }

    /// <summary>逻辑画布高度，供外层 ScrollViewer 使用。</summary>
    int CanvasHeight { get; }
}
