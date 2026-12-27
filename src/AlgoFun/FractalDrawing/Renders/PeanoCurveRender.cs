using AlgoFun.Infrastructures.Attributes;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(PeanoCurveRender), typeof(INextRender))]
public class PeanoCurveRender : NextRenderBase
{
    private static readonly LSystemDefinition Definition = new()
    {
        Axiom = "F",
        Productions = new Dictionary<char, string>
        {
            ['F'] = "F+F-F-F+F+F+F-F"
        },
        InitialDirection = 0,
        TurnAngle = 90,
        DrawSymbols = ['F']
    };

    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear();

        var iterations = Math.Clamp(ExpectDepth + 1, 1, 5);
        LSystemRenderHelper.Draw(canvas, Width, Height, Definition, iterations);
    }
}
