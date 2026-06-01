using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

public interface INextRender
{
    void PaintSurface(SKSurface surface, SKImageInfo info);
    event EventHandler? RefreshRequested;
    int ExpectDepth { get; set; }
    int Width { get; set; }
    int Height { get; set; }
}
