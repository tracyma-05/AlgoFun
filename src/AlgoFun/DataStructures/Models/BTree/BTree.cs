using AlgoFun.DataStructures.Helpers;
using AlgoFun.DataStructures.Messages;
using SkiaSharp;

namespace AlgoFun.DataStructures.Models.BTree;

/// <summary>阶数 5 的 B 树（节点最多 4 个键，演示用）。</summary>
public class BTree
{
    public const int Order = 5;
    public const int MaxKeys = Order - 1;

    private BTreeNode? _root;

    public BTreeNode? Root => _root;

    public bool IsEmpty => _root == null;

    public void Clear() => _root = null;

    public Task InsertAsync(int key, int delay, bool debug, EventHandler? refresh) =>
        InsertInternalAsync(key, delay, debug, refresh);

    public async Task<bool> ContainsAsync(int key, int delay, bool debug, EventHandler? refresh) =>
        await ContainsNodeAsync(_root, key, delay, debug, refresh);

    public void Insert(int key, bool debug = false)
    {
        var result = InsertNode(_root, key, debug);
        _root = result.Mid.HasValue
            ? new BTreeNode
            {
                Keys = { result.Mid.Value },
                Children = { result.Left!, result.Right! }
            }
            : result.Node;
    }

    public bool Contains(int key, bool debug = false) => ContainsNode(_root, key, debug);

    public void Remove(int key, bool debug = false)
    {
        if (_root == null) return;
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.BTree, $"删除 {key}（重建树）");
        }

        var keys = CollectKeys().Where(k => k != key).ToList();
        _root = null;
        foreach (var k in keys)
        {
            Insert(k, false);
        }
    }

    public List<int> CollectKeys()
    {
        var list = new List<int>();
        Collect(_root, list);
        return list;
    }

    private async Task InsertInternalAsync(int key, int delay, bool debug, EventHandler? refresh)
    {
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.BTree, $"插入 {key}");
        }

        var result = await InsertNodeAsync(_root, key, delay, debug, refresh);
        if (result.Mid.HasValue)
        {
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.BTree, $"根分裂，提升 {result.Mid.Value} 为新根");
                refresh?.Invoke(this, EventArgs.Empty);
                if (delay > 0) await Task.Delay(delay);
            }

            _root = new BTreeNode
            {
                Keys = { result.Mid.Value },
                Children = { result.Left!, result.Right! }
            };
        }
        else
        {
            _root = result.Node;
        }

        ResetColors(_root);
        refresh?.Invoke(this, EventArgs.Empty);
    }

    private static void Collect(BTreeNode? node, List<int> keys)
    {
        if (node == null) return;
        if (node.IsLeaf)
        {
            keys.AddRange(node.Keys);
            return;
        }

        foreach (var child in node.Children)
        {
            Collect(child, keys);
        }
    }

    private static void ResetColors(BTreeNode? node)
    {
        if (node == null) return;
        node.CircleColor = node.IsLeaf ? SKColors.SeaGreen : SKColors.SteelBlue;
        foreach (var child in node.Children)
        {
            ResetColors(child);
        }
    }

    private static async Task HighlightAsync(
        BTreeNode? node,
        int delay,
        bool debug,
        EventHandler? refresh,
        SKColor color,
        string message)
    {
        if (node == null) return;
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.BTree, message);
            node.CircleColor = color;
            refresh?.Invoke(null, EventArgs.Empty);
            if (delay > 0) await Task.Delay(delay);
        }
    }

    private readonly record struct InsertResult(BTreeNode? Node, int? Mid, BTreeNode? Left, BTreeNode? Right);

    private async Task<InsertResult> InsertNodeAsync(
        BTreeNode? node,
        int key,
        int delay,
        bool debug,
        EventHandler? refresh)
    {
        if (node == null)
        {
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.BTree, $"新建叶节点 [{key}]");
                refresh?.Invoke(this, EventArgs.Empty);
                if (delay > 0) await Task.Delay(delay);
            }

            return new InsertResult(new BTreeNode { Keys = { key } }, null, null, null);
        }

        await HighlightAsync(node, delay, debug, refresh, SKColors.DodgerBlue,
            node.IsLeaf
                ? $"叶节点 [{node.DisplayLabel}]，插入 {key}"
                : $"访问 [{node.DisplayLabel}]");

        if (node.IsLeaf)
        {
            InsertKeySorted(node.Keys, key);
            if (node.Keys.Count <= MaxKeys)
            {
                if (debug)
                {
                    DataMessageHelper.SendMessage(RenderType.BTree, $"叶节点 [{node.DisplayLabel}]，未满");
                    node.CircleColor = SKColors.MediumSeaGreen;
                    refresh?.Invoke(this, EventArgs.Empty);
                    if (delay > 0) await Task.Delay(delay);
                }

                return new InsertResult(node, null, null, null);
            }

            return await SplitNodeAsync(node, delay, debug, refresh, isLeaf: true);
        }

        var childIndex = GetChildIndex(node, key);
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.BTree, $"进入子树 {childIndex}（键 {key}）");
            refresh?.Invoke(this, EventArgs.Empty);
            if (delay > 0) await Task.Delay(delay);
        }

        var childResult = await InsertNodeAsync(node.Children[childIndex], key, delay, debug, refresh);
        if (!childResult.Mid.HasValue)
        {
            node.Children[childIndex] = childResult.Node!;
            return new InsertResult(node, null, null, null);
        }

        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.BTree, $"子树分裂，键 {childResult.Mid.Value} 上推到 [{node.DisplayLabel}]");
            refresh?.Invoke(this, EventArgs.Empty);
            if (delay > 0) await Task.Delay(delay);
        }

        node.Children[childIndex] = childResult.Left!;
        node.Children.Insert(childIndex + 1, childResult.Right!);
        InsertKeySorted(node.Keys, childResult.Mid!.Value);

        if (node.Keys.Count <= MaxKeys)
        {
            return new InsertResult(node, null, null, null);
        }

        return await SplitNodeAsync(node, delay, debug, refresh, isLeaf: false);
    }

    private async Task<InsertResult> SplitNodeAsync(
        BTreeNode node,
        int delay,
        bool debug,
        EventHandler? refresh,
        bool isLeaf)
    {
        var midIndex = node.Keys.Count / 2;
        var promote = node.Keys[midIndex];

        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.BTree,
                $"{(isLeaf ? "叶" : "内部")}节点分裂，提升中间键 {promote}");
            node.CircleColor = SKColors.OrangeRed;
            refresh?.Invoke(this, EventArgs.Empty);
            if (delay > 0) await Task.Delay(delay);
        }

        var left = new BTreeNode();
        for (var i = 0; i < midIndex; i++)
        {
            left.Keys.Add(node.Keys[i]);
        }

        var right = new BTreeNode();
        for (var i = midIndex + 1; i < node.Keys.Count; i++)
        {
            right.Keys.Add(node.Keys[i]);
        }

        if (!isLeaf)
        {
            for (var i = 0; i <= midIndex; i++)
            {
                left.Children.Add(node.Children[i]);
            }

            for (var i = midIndex + 1; i < node.Children.Count; i++)
            {
                right.Children.Add(node.Children[i]);
            }
        }

        return new InsertResult(null, promote, left, right);
    }

    private static InsertResult InsertNode(BTreeNode? node, int key, bool debug)
    {
        if (node == null)
        {
            return new InsertResult(new BTreeNode { Keys = { key } }, null, null, null);
        }

        if (node.IsLeaf)
        {
            InsertKeySorted(node.Keys, key);
            if (node.Keys.Count <= MaxKeys)
            {
                return new InsertResult(node, null, null, null);
            }

            return SplitNode(node, isLeaf: true);
        }

        var childIndex = GetChildIndex(node, key);
        var childResult = InsertNode(node.Children[childIndex], key, debug);
        if (!childResult.Mid.HasValue)
        {
            node.Children[childIndex] = childResult.Node!;
            return new InsertResult(node, null, null, null);
        }

        node.Children[childIndex] = childResult.Left!;
        node.Children.Insert(childIndex + 1, childResult.Right!);
        InsertKeySorted(node.Keys, childResult.Mid!.Value);

        if (node.Keys.Count <= MaxKeys)
        {
            return new InsertResult(node, null, null, null);
        }

        return SplitNode(node, isLeaf: false);
    }

    private static InsertResult SplitNode(BTreeNode node, bool isLeaf)
    {
        var midIndex = node.Keys.Count / 2;
        var promote = node.Keys[midIndex];
        var left = new BTreeNode();
        for (var i = 0; i < midIndex; i++)
        {
            left.Keys.Add(node.Keys[i]);
        }

        var right = new BTreeNode();
        for (var i = midIndex + 1; i < node.Keys.Count; i++)
        {
            right.Keys.Add(node.Keys[i]);
        }

        if (!isLeaf)
        {
            for (var i = 0; i <= midIndex; i++)
            {
                left.Children.Add(node.Children[i]);
            }

            for (var i = midIndex + 1; i < node.Children.Count; i++)
            {
                right.Children.Add(node.Children[i]);
            }
        }

        return new InsertResult(null, promote, left, right);
    }

    private static async Task<bool> ContainsNodeAsync(
        BTreeNode? node,
        int key,
        int delay,
        bool debug,
        EventHandler? refresh)
    {
        if (node == null) return false;

        await HighlightAsync(node, delay, debug, refresh, SKColors.DodgerBlue, $"访问 [{node.DisplayLabel}]");

        var i = 0;
        while (i < node.Keys.Count && node.Keys[i] < key) i++;
        if (i < node.Keys.Count && node.Keys[i] == key)
        {
            if (debug)
            {
                node.CircleColor = SKColors.LimeGreen;
                DataMessageHelper.SendMessage(RenderType.BTree, $"找到 {key}");
                refresh?.Invoke(null, EventArgs.Empty);
                if (delay > 0) await Task.Delay(delay);
            }

            return true;
        }

        if (node.IsLeaf) return false;
        return await ContainsNodeAsync(node.Children[i], key, delay, debug, refresh);
    }

    private static bool ContainsNode(BTreeNode? node, int key, bool debug)
    {
        if (node == null) return false;
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.BTree, $"访问 [{node.DisplayLabel}]");
        }

        var i = 0;
        while (i < node.Keys.Count && node.Keys[i] < key) i++;
        if (i < node.Keys.Count && node.Keys[i] == key) return true;
        if (node.IsLeaf) return false;
        return ContainsNode(node.Children[i], key, debug);
    }

    private static void InsertKeySorted(List<int> keys, int key)
    {
        var i = 0;
        while (i < keys.Count && keys[i] < key) i++;
        if (i < keys.Count && keys[i] == key) return;
        keys.Insert(i, key);
    }

    private static int GetChildIndex(BTreeNode node, int key)
    {
        var i = 0;
        while (i < node.Keys.Count && key > node.Keys[i]) i++;
        return i;
    }
}
