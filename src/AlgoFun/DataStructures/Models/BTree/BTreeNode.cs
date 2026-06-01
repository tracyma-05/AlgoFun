using SkiaSharp;

namespace AlgoFun.DataStructures.Models.BTree;

public class BTreeNode
{
    public List<int> Keys { get; } = [];

    public List<BTreeNode> Children { get; } = [];

    public bool IsLeaf => Children.Count == 0;

    public int X { get; set; }
    public int Y { get; set; }
    public int Level { get; set; }

    public SKColor CircleColor { get; set; } = SKColors.SteelBlue;

    public string DisplayLabel => string.Join("|", Keys);
}
