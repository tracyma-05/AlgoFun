using SkiaSharp;

namespace AlgoFun.DataStructures.Models.BPlus;

public class BPlusNode
{
    public List<int> Keys { get; } = [];

    public List<BPlusNode> Children { get; } = [];

    public BPlusNode? Next { get; set; }

    public bool IsLeaf { get; set; } = true;

    public int X { get; set; }
    public int Y { get; set; }
    public int Level { get; set; }

    public SKColor CircleColor { get; set; } = SKColors.SeaGreen;

    public string DisplayLabel => string.Join("|", Keys);
}
