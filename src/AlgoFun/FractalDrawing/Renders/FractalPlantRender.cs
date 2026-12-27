using AlgoFun.Infrastructures.Attributes;
using SkiaSharp;

namespace AlgoFun.FractalDrawing.Renders;

[KeyedService(nameof(FractalPlantRender), typeof(INextRender))]
public class FractalPlantRender : NextRenderBase
{
    private static readonly LSystemDefinition Definition = new()
    {
        Axiom = "X",
        Productions = new Dictionary<char, string>
        {
            ['X'] = "F-[[X]+X]+F[+FX]-X",
            ['F'] = "FF"
        },
        InitialDirection = -45,
        TurnAngle = 25,
        DrawSymbols = ['F']
    };

    public override void PaintSurface(SKSurface surface, SKImageInfo info)
    {
        var canvas = surface.Canvas;
        canvas.Clear();

        var iterations = Math.Clamp(ExpectDepth + 2, 1, 7);
        LSystemRenderHelper.Draw(canvas, Width, Height, Definition, iterations);
    }
}
