using AlgoFun.Helpers;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Models.Graph;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(KochCurveRender), typeof(INextRender))]
public class KochCurveRender : NextRenderBase
{
    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear();

        var depth = Math.Min(ExpectDepth, 6);
        var x0 = Width * 0.1f;
        var y0 = Height * 0.55f;
        var x1 = Width * 0.9f;
        var y1 = Height * 0.55f;

        DrawKoch(canvas, x0, y0, x1, y1, depth);
    }

    private static void DrawKoch(SKCanvas canvas, float x0, float y0, float x1, float y1, int depth)
    {
        if (depth == 0)
        {
            VisualizationHelper.DrawLine(canvas, new NextLine { X = x0, Y = y0, X2 = x1, Y2 = y1 });
            return;
        }

        var dx = (x1 - x0) / 3;
        var dy = (y1 - y0) / 3;
        var ax = x0 + dx;
        var ay = y0 + dy;
        var bx = x0 + dx * 2;
        var by = y0 + dy * 2;
        var cx = (x0 + x1) / 2 - (float)((by - ay) * Math.Sqrt(3) / 2);
        var cy = (y0 + y1) / 2 + (float)((bx - ax) * Math.Sqrt(3) / 2);

        DrawKoch(canvas, x0, y0, ax, ay, depth - 1);
        DrawKoch(canvas, ax, ay, cx, cy, depth - 1);
        DrawKoch(canvas, cx, cy, bx, by, depth - 1);
        DrawKoch(canvas, bx, by, x1, y1, depth - 1);
    }
}
