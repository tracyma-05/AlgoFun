using AlgoFun.Helpers;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Models.Graph;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(SnowFlakeRender), typeof(INextRender))]
public class SnowFlakeRender : NextRenderBase
{
    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear();

        DrawFractal(canvas, 0, Height - 3, Width, 0, 0);
    }

    private void DrawFractal(SKCanvas canvas, float x1, float y1, float side, float angle, int depth)
    {
        if (side <= 0) return;
        if (depth == ExpectDepth)
        {
            var x12 = x1 + side * Math.Cos(angle * Math.PI / 180.0);
            var y12 = y1 - side * Math.Sin(angle * Math.PI / 180.0);

            var line = new NextLine
            {
                X = x1,
                Y = y1,
                X2 = (float)x12,
                Y2 = (float)y12
            };

            VisualizationHelper.DrawLine(canvas, line);
            return;
        }

        var side_3 = side / 3;

        var x2 = x1 + side_3 * Math.Cos(angle * Math.PI / 180.0);
        var y2 = y1 - side_3 * Math.Sin(angle * Math.PI / 180.0);
        DrawFractal(canvas, x1, y1, side_3, angle, depth + 1);

        var x3 = x2 + side_3 * Math.Cos((angle + 60.0) * Math.PI / 180.0);
        var y3 = y2 - side_3 * Math.Sin((angle + 60.0) * Math.PI / 180.0);
        DrawFractal(canvas, (float)x2, (float)y2, side_3, angle + 60.0f, depth + 1);

        var x4 = x3 + side_3 * Math.Cos((angle - 60.0) * Math.PI / 180.0);
        var y4 = y3 - side_3 * Math.Sin((angle - 60.0) * Math.PI / 180.0);
        DrawFractal(canvas, (float)x3, (float)y3, side_3, angle - 60.0f, depth + 1);

        DrawFractal(canvas, (float)x4, (float)y4, side_3, angle, depth + 1);
    }
}
