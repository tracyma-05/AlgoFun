using AlgoFun.Helpers;
using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Models.Graph;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(DragonCurveRender), typeof(INextRender))]
public class DragonCurveRender : NextRenderBase
{
    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear();

        var depth = Math.Min(ExpectDepth, 14);
        var length = Math.Min(Width, Height) * 0.45f / (float)Math.Pow(Math.Sqrt(2), depth);
        var x = Width * 0.15f;
        var y = Height * 0.55f;
        var angle = 0.0;

        DrawSegment(canvas, ref x, ref y, ref angle, length, depth, 1);
    }

    private static void DrawSegment(SKCanvas canvas, ref float x, ref float y, ref double angle, float length, int depth, int turnDir)
    {
        if (depth == 0)
        {
            var nx = x + length * (float)Math.Cos(angle);
            var ny = y - length * (float)Math.Sin(angle);
            VisualizationHelper.DrawLine(canvas, new NextLine { X = x, Y = y, X2 = nx, Y2 = ny });
            x = nx;
            y = ny;
            return;
        }

        angle += Math.PI / 4 * turnDir;
        DrawSegment(canvas, ref x, ref y, ref angle, length / (float)Math.Sqrt(2), depth - 1, 1);
        angle -= Math.PI / 2 * turnDir;
        DrawSegment(canvas, ref x, ref y, ref angle, length / (float)Math.Sqrt(2), depth - 1, -1);
        angle += Math.PI / 4 * turnDir;
    }
}
