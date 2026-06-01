using SkiaSharp;

namespace AlgoFun.Models.Graph;

public class NextGraphicBase
{
    public float X { get; set; }
    public float Y { get; set; }
    public float StrokeWidth { get; set; } = 2.0f;
    public SKColor SKColor { get; set; } = SKColors.LightBlue;
}
