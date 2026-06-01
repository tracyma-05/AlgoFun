using SkiaSharp;

namespace AlgoFun.DataStructures.Models.Trie;

public class TrieNode
{
    public Dictionary<char, TrieNode> Children { get; } = new();

    public bool IsEnd { get; set; }

    public int? Value { get; set; }

    public int X { get; set; }
    public int Y { get; set; }
    public int Level { get; set; }

    public SKColor CircleColor { get; set; } = SKColors.MediumPurple;

    public char? IncomingChar { get; set; }
}
