using AlgoFun.Infrastructures.Attributes;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(MandelbrotRender), typeof(INextRender))]
public class MandelbrotRender : NextRenderBase
{
    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear(SKColors.Black);

        var maxIter = Math.Clamp(ExpectDepth * 12, 32, 512);
        const double xMin = -2.5;
        const double xMax = 1.0;
        const double yMin = -1.25;
        const double yMax = 1.25;

        FractalPlotHelper.PlotEscapeTime(canvas, Width, Height, maxIter, (px, py) =>
        {
            var cx = xMin + (xMax - xMin) * px / Math.Max(Width - 1, 1);
            var cy = yMin + (yMax - yMin) * py / Math.Max(Height - 1, 1);
            return (cx, cy);
        });
    }
}
