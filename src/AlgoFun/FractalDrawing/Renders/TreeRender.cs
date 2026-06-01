using AlgoFun.Helpers;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Models.Graph;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(TreeRender), typeof(INextRender))]
public class TreeRender : NextRenderBase
{
    private float _precent;

    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear();
        _precent = 0.5f;

        DrawFractal(canvas, Width * _precent, Height, Height, 0, 60, 0);
    }

    private void DrawFractal(SKCanvas canvas, float x1, float y1, float side, float angle, float splitAngle, int depth)
    {
        var side_2 = side * _precent;
        if (side_2 <= 0) return;
        if (depth == ExpectDepth)
        {
            var x12 = x1 - side * Math.Sin(angle * Math.PI / 180.0);
            var y12 = y1 - side * Math.Cos(angle * Math.PI / 180.0);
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

        var x2 = x1 - side_2 * Math.Sin(angle * Math.PI / 180.0);
        var y2 = y1 - side_2 * Math.Cos(angle * Math.PI / 180.0);
        var line1 = new NextLine
        {
            X = x1,
            Y = y1,
            X2 = (float)x2,
            Y2 = (float)y2
        };

        VisualizationHelper.DrawLine(canvas, line1);
        DrawFractal(canvas, (float)x2, (float)y2, side * _precent, angle + splitAngle / 2, splitAngle, depth + 1);
        DrawFractal(canvas, (float)x2, (float)y2, side * _precent, angle - splitAngle / 2, splitAngle, depth + 1);
    }
}
