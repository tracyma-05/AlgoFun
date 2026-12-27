using AlgoFun.Infrastructures.Attributes;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(GosperCurveRender), typeof(INextRender))]
public class GosperCurveRender : NextRenderBase
{
    private static readonly LSystemDefinition Definition = new()
    {
        Axiom = "A",
        Productions = new Dictionary<char, string>
        {
            ['A'] = "A-B--B+A++AA+B-",
            ['B'] = "+A-BA--B-A++A+B"
        },
        InitialDirection = 0,
        TurnAngle = 60,
        DrawSymbols = ['A', 'B']
    };

    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear();

        var iterations = Math.Clamp(ExpectDepth, 1, 5);
        LSystemRenderHelper.Draw(canvas, Width, Height, Definition, iterations);
    }
}
