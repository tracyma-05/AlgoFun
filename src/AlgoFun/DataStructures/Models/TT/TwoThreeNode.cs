using SkiaSharp;

namespace AlgoFun.DataStructures.Models.TT;

public class TwoThreeNode
{
    public List<int> Keys { get; } = [];

    public List<TwoThreeNode> Children { get; } = [];

    public bool IsLeaf => Children.Count == 0;

    public int X { get; set; }
    public int Y { get; set; }
    public int Level { get; set; }

    public SKColor CircleColor { get; set; } = SKColors.SteelBlue;

    public bool IsInternal => !IsLeaf;

    public string DisplayLabel => string.Join("|", Keys);
}
