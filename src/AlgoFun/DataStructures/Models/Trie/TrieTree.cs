using AlgoFun.DataStructures.Helpers;
using AlgoFun.DataStructures.Messages;
using SkiaSharp;

namespace AlgoFun.DataStructures.Models.Trie;

public class TrieTree
{
    private readonly TrieNode _root = new();

    public TrieNode Root => _root;

    public bool IsEmpty => _root.Children.Count == 0;

    public void Clear()
    {
        _root.Children.Clear();
        _root.IsEnd = false;
        _root.Value = null;
    }

    public void Insert(string text, bool debug = false)
    {
        if (string.IsNullOrWhiteSpace(text)) return;
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.TrieTree, $"插入 \"{text}\"");
        }

        var node = _root;
        foreach (var ch in text)
        {
            if (!node.Children.TryGetValue(ch, out var next))
            {
                next = new TrieNode { IncomingChar = ch };
                node.Children[ch] = next;
            }

            node = next;
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.TrieTree, $"经过 '{ch}'");
            }
        }

        node.IsEnd = true;
        node.Value = TryParseInt(text);
        node.CircleColor = SKColors.LimeGreen;
    }

    public bool Contains(string text, bool debug = false)
    {
        if (string.IsNullOrWhiteSpace(text)) return false;
        var node = _root;
        foreach (var ch in text)
        {
            if (!node.Children.TryGetValue(ch, out node!))
            {
                return false;
            }

            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.TrieTree, $"查找 '{ch}'");
            }
        }

        return node.IsEnd;
    }

    public void Remove(string text, bool debug = false)
    {
        if (string.IsNullOrWhiteSpace(text)) return;
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.TrieTree, $"删除 \"{text}\"");
        }

        Remove(_root, text, 0);
    }

    public List<string> CollectWords()
    {
        var list = new List<string>();
        CollectWords(_root, string.Empty, list);
        return list;
    }

    private static int? TryParseInt(string text) =>
        int.TryParse(text, out var n) ? n : null;

    private static void CollectWords(TrieNode node, string prefix, List<string> words)
    {
        if (node.IsEnd && prefix.Length > 0)
        {
            words.Add(prefix);
        }

        foreach (var pair in node.Children.OrderBy(p => p.Key))
        {
            CollectWords(pair.Value, prefix + pair.Key, words);
        }
    }

    private static bool Remove(TrieNode node, string text, int depth)
    {
        if (depth == text.Length)
        {
            if (!node.IsEnd) return false;
            node.IsEnd = false;
            node.Value = null;
            node.CircleColor = SKColors.MediumPurple;
            return node.Children.Count == 0;
        }

        var ch = text[depth];
        if (!node.Children.TryGetValue(ch, out var child)) return false;
        var shouldDeleteChild = Remove(child, text, depth + 1);
        if (shouldDeleteChild)
        {
            node.Children.Remove(ch);
        }

        return !node.IsEnd && node.Children.Count == 0 && node != null;
    }
}
