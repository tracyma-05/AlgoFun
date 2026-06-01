using AlgoFun.Helpers;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Models.Graph;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(HilbertCurveRender), typeof(INextRender))]
public class HilbertCurveRender : NextRenderBase
{
    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear();

        var order = Math.Clamp(ExpectDepth, 1, 8);
        var size = Math.Min(Width, Height) * 0.9f;
        var offsetX = (Width - size) / 2;
        var offsetY = (Height - size) / 2;

        var path = new List<(float x, float y)>();
        BuildHilbert(0, 0, size, 0, 0, size, order, path);

        for (var i = 1; i < path.Count; i++)
        {
            var (x0, y0) = path[i - 1];
            var (x1, y1) = path[i];
            VisualizationHelper.DrawLine(canvas, new NextLine
            {
                X = offsetX + x0,
                Y = offsetY + y0,
                X2 = offsetX + x1,
                Y2 = offsetY + y1
            });
        }
    }

    private static void BuildHilbert(float x, float y, float ax, float ay, float bx, float by, int depth,
        List<(float x, float y)> path)
    {
        if (depth == 0)
        {
            path.Add((x + ax + bx, y + ay + by));
            return;
        }

        BuildHilbert(x, y, ay / 2, ax / 2, by / 2, bx / 2, depth - 1, path);
        BuildHilbert(x + ax, y + ay, bx, by, ax, ay, depth - 1, path);
        BuildHilbert(x + ax + bx, y + ay + by, ax, ay, bx, by, depth - 1, path);
        BuildHilbert(x + ax + bx + ax, y + ay + by + ay, -by / 2, -bx / 2, -ay / 2, -ax / 2, depth - 1, path);
    }
}
