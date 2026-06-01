using AlgoFun.DataStructures.Helpers;
using AlgoFun.DataStructures.Messages;
using SkiaSharp;

namespace AlgoFun.DataStructures.Models.BPlus;

/// <summary>阶数为 3 的 B+ 树（内部/叶节点最多 2 个键）。</summary>
public class BPlusTree
{
    private const int MaxKeys = 2;

    private BPlusNode? _root;

    public BPlusNode? Root => _root;

    public BPlusNode? LeafHead { get; private set; }

    public bool IsEmpty => _root == null;

    public void Clear()
    {
        _root = null;
        LeafHead = null;
    }

    public void Insert(int key, bool debug = false)
    {
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.BPlusTree, $"插入 {key}");
        }

        if (_root == null)
        {
            _root = NewLeaf();
            LeafHead = _root;
            _root.Keys.Add(key);
            return;
        }

        var split = InsertIntoNode(_root, key, debug);
        if (split is { } rootSplit)
        {
            var newRoot = NewInternal();
            newRoot.Keys.Add(rootSplit.PromotedKey);
            newRoot.Children.Add(_root);
            newRoot.Children.Add(rootSplit.Right);
            _root = newRoot;
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.BPlusTree, $"根分裂，提升 {rootSplit.PromotedKey}");
            }
        }
    }

    public bool Contains(int key, bool debug = false) => Search(_root, key, debug);

    public void Remove(int key, bool debug = false)
    {
        if (_root == null) return;
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.BPlusTree, $"删除 {key}（重建树）");
        }

        var keys = CollectLeafKeys().Where(k => k != key).ToList();
        Clear();
        foreach (var k in keys)
        {
            Insert(k, false);
        }
    }

    public List<int> CollectLeafKeys()
    {
        var list = new List<int>();
        var node = LeafHead;
        while (node != null)
        {
            list.AddRange(node.Keys);
            node = node.Next;
        }

        return list;
    }

    private readonly record struct SplitResult(int PromotedKey, BPlusNode Right);

    private SplitResult? InsertIntoNode(BPlusNode node, int key, bool debug)
    {
        if (node.IsLeaf)
        {
            InsertKey(node.Keys, key);
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.BPlusTree, $"叶节点 [{node.DisplayLabel}]");
            }

            if (node.Keys.Count <= MaxKeys) return null;
            return SplitLeaf(node, debug);
        }

        var childIndex = GetChildIndex(node, key);
        var child = node.Children[childIndex];
        var split = InsertIntoNode(child, key, debug);
        if (split is not { } childSplit) return null;

        InsertKey(node.Keys, childSplit.PromotedKey);
        node.Children.Insert(childIndex + 1, childSplit.Right);
        if (node.Keys.Count <= MaxKeys) return null;

        return SplitInternal(node, debug);
    }

    private SplitResult SplitLeaf(BPlusNode node, bool debug)
    {
        var splitAt = (node.Keys.Count + 1) / 2;
        var promote = node.Keys[splitAt];
        var right = NewLeaf();
        for (var i = splitAt; i < node.Keys.Count; i++)
        {
            right.Keys.Add(node.Keys[i]);
        }

        node.Keys.RemoveRange(splitAt, node.Keys.Count - splitAt);
        right.Next = node.Next;
        node.Next = right;
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.BPlusTree, $"叶分裂，复制键 {promote} 到父");
        }

        return new SplitResult(promote, right);
    }

    private SplitResult SplitInternal(BPlusNode node, bool debug)
    {
        var midIndex = MaxKeys / 2;
        var promote = node.Keys[midIndex];
        var right = NewInternal();
        right.Keys.AddRange(node.Keys.Skip(midIndex + 1));
        node.Keys.RemoveRange(midIndex, node.Keys.Count - midIndex);
        right.Children.AddRange(node.Children.Skip(midIndex + 1));
        node.Children.RemoveRange(midIndex + 1, node.Children.Count - (midIndex + 1));
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.BPlusTree, $"内部分裂，提升 {promote}");
        }

        return new SplitResult(promote, right);
    }

    private static bool Search(BPlusNode? node, int key, bool debug)
    {
        if (node == null) return false;
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.BPlusTree, $"访问 [{node.DisplayLabel}]");
        }

        var i = 0;
        while (i < node.Keys.Count && key > node.Keys[i]) i++;
        if (!node.IsLeaf)
        {
            return Search(node.Children[i], key, debug);
        }

        return i < node.Keys.Count && node.Keys[i] == key;
    }

    private static int GetChildIndex(BPlusNode node, int key)
    {
        var i = 0;
        while (i < node.Keys.Count && key > node.Keys[i]) i++;
        return i;
    }

    private static void InsertKey(List<int> keys, int key)
    {
        var i = 0;
        while (i < keys.Count && keys[i] < key) i++;
        if (i < keys.Count && keys[i] == key) return;
        keys.Insert(i, key);
    }

    private static BPlusNode NewLeaf() => new() { IsLeaf = true, CircleColor = SKColors.SeaGreen };

    private static BPlusNode NewInternal() => new() { IsLeaf = false, CircleColor = SKColors.SteelBlue };
}
