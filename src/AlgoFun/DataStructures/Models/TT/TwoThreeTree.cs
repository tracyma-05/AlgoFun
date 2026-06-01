using AlgoFun.DataStructures.Helpers;
using AlgoFun.DataStructures.Messages;
using SkiaSharp;

namespace AlgoFun.DataStructures.Models.TT;

public class TwoThreeTree
{
    private TwoThreeNode? _root;

    public TwoThreeNode? Root => _root;

    public bool IsEmpty => _root == null;

    public void Clear() => _root = null;

    public Task InsertAsync(int key, int delay, bool debug, EventHandler? refresh) =>
        InsertInternalAsync(key, delay, debug, refresh);

    public async Task<bool> ContainsAsync(int key, int delay, bool debug, EventHandler? refresh) =>
        await ContainsNodeAsync(_root, key, delay, debug, refresh);

    public void Remove(int key, bool debug = false)
    {
        if (_root == null) return;
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"删除 {key}（重建树）");
        }

        var keys = CollectKeys().Where(k => k != key).ToList();
        _root = null;
        foreach (var k in keys)
        {
            Insert(k, false);
        }
    }

    public void Insert(int key, bool debug = false) =>
        InsertInternal(key, debug);

    public bool Contains(int key, bool debug = false) => ContainsNode(_root, key, debug);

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
            DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"插入 {key}");
        }

        var result = await InsertNodeAsync(_root, key, delay, debug, refresh);
        if (result.Mid.HasValue)
        {
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"根提升 {result.Mid.Value}，形成新根");
                refresh?.Invoke(this, EventArgs.Empty);
                if (delay > 0) await Task.Delay(delay);
            }

            _root = new TwoThreeNode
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

    private void InsertInternal(int key, bool debug)
    {
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"插入 {key}");
        }

        var result = InsertNode(_root, key, debug);
        _root = result.Mid.HasValue
            ? new TwoThreeNode
            {
                Keys = { result.Mid.Value },
                Children = { result.Left!, result.Right! }
            }
            : result.Node;
    }

    private static void Collect(TwoThreeNode? node, List<int> keys)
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

    private static void ResetColors(TwoThreeNode? node)
    {
        if (node == null) return;
        node.CircleColor = node.IsLeaf ? SKColors.SeaGreen : SKColors.SteelBlue;
        foreach (var child in node.Children)
        {
            ResetColors(child);
        }
    }

    private static async Task HighlightAsync(
        TwoThreeNode? node,
        int delay,
        bool debug,
        EventHandler? refresh,
        SKColor color,
        string message)
    {
        if (node == null) return;
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.TwoThreeTree, message);
            node.CircleColor = color;
            refresh?.Invoke(null, EventArgs.Empty);
            if (delay > 0) await Task.Delay(delay);
        }
    }

    private readonly record struct InsertResult(TwoThreeNode? Node, int? Mid, TwoThreeNode? Left, TwoThreeNode? Right);

    private async Task<InsertResult> InsertNodeAsync(
        TwoThreeNode? node,
        int key,
        int delay,
        bool debug,
        EventHandler? refresh)
    {
        if (node == null)
        {
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"新建叶节点 [{key}]");
                refresh?.Invoke(this, EventArgs.Empty);
                if (delay > 0) await Task.Delay(delay);
            }

            return new InsertResult(new TwoThreeNode { Keys = { key } }, null, null, null);
        }

        await HighlightAsync(node, delay, debug, refresh, SKColors.DodgerBlue,
            node.IsLeaf
                ? $"到达叶节点 [{node.DisplayLabel}]，插入 {key}"
                : $"访问节点 [{node.DisplayLabel}]，向下查找");

        if (node.IsLeaf)
        {
            InsertKeySorted(node.Keys, key);
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"叶节点变为 [{node.DisplayLabel}]");
                node.CircleColor = SKColors.Orange;
                refresh?.Invoke(this, EventArgs.Empty);
                if (delay > 0) await Task.Delay(delay);
            }

            if (node.Keys.Count < 3)
            {
                return new InsertResult(node, null, null, null);
            }

            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"叶节点满，分裂并提升中间键 {node.Keys[1]}");
                refresh?.Invoke(this, EventArgs.Empty);
                if (delay > 0) await Task.Delay(delay);
            }

            var left = new TwoThreeNode { Keys = { node.Keys[0] } };
            var right = new TwoThreeNode { Keys = { node.Keys[2] } };
            return new InsertResult(null, node.Keys[1], left, right);
        }

        var childIndex = GetChildIndex(node, key);
        if (debug)
        {
            var dir = childIndex == 0 ? "左" : childIndex == 1 ? "中" : "右";
            DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"键 {key} 走{dir}子树（子索引 {childIndex}）");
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
            DataMessageHelper.SendMessage(RenderType.TwoThreeTree,
                $"子树分裂，将 {childResult.Mid.Value} 并入当前节点 [{node.DisplayLabel}]");
            refresh?.Invoke(this, EventArgs.Empty);
            if (delay > 0) await Task.Delay(delay);
        }

        node.Children[childIndex] = childResult.Left!;
        node.Children.Insert(childIndex + 1, childResult.Right!);
        InsertKeySorted(node.Keys, childResult.Mid!.Value);

        if (node.Keys.Count < 3)
        {
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"内部节点现为 [{node.DisplayLabel}]，无需分裂");
                refresh?.Invoke(this, EventArgs.Empty);
                if (delay > 0) await Task.Delay(delay);
            }

            return new InsertResult(node, null, null, null);
        }

        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"内部节点满，分裂并提升 {node.Keys[1]}");
            node.CircleColor = SKColors.OrangeRed;
            refresh?.Invoke(this, EventArgs.Empty);
            if (delay > 0) await Task.Delay(delay);
        }

        var mid = node.Keys[1];
        var leftInternal = new TwoThreeNode { Keys = { node.Keys[0] } };
        leftInternal.Children.Add(node.Children[0]);
        leftInternal.Children.Add(node.Children[1]);
        var rightInternal = new TwoThreeNode { Keys = { node.Keys[2] } };
        rightInternal.Children.Add(node.Children[2]);
        rightInternal.Children.Add(node.Children[3]);
        return new InsertResult(null, mid, leftInternal, rightInternal);
    }

    private static InsertResult InsertNode(TwoThreeNode? node, int key, bool debug)
    {
        if (node == null)
        {
            return new InsertResult(new TwoThreeNode { Keys = { key } }, null, null, null);
        }

        if (node.IsLeaf)
        {
            InsertKeySorted(node.Keys, key);
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"叶节点 [{node.DisplayLabel}]");
            }

            if (node.Keys.Count < 3)
            {
                return new InsertResult(node, null, null, null);
            }

            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"分裂叶节点 {node.Keys[1]}");
            }

            var left = new TwoThreeNode { Keys = { node.Keys[0] } };
            var right = new TwoThreeNode { Keys = { node.Keys[2] } };
            return new InsertResult(null, node.Keys[1], left, right);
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

        if (node.Keys.Count < 3)
        {
            return new InsertResult(node, null, null, null);
        }

        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"分裂内部节点 {node.Keys[1]}");
        }

        var mid = node.Keys[1];
        var leftInternal = new TwoThreeNode { Keys = { node.Keys[0] } };
        leftInternal.Children.Add(node.Children[0]);
        leftInternal.Children.Add(node.Children[1]);
        var rightInternal = new TwoThreeNode { Keys = { node.Keys[2] } };
        rightInternal.Children.Add(node.Children[2]);
        rightInternal.Children.Add(node.Children[3]);
        return new InsertResult(null, mid, leftInternal, rightInternal);
    }

    private static async Task<bool> ContainsNodeAsync(
        TwoThreeNode? node,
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
                DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"在节点 [{node.DisplayLabel}] 找到 {key}");
                node.CircleColor = SKColors.LimeGreen;
                refresh?.Invoke(null, EventArgs.Empty);
                if (delay > 0) await Task.Delay(delay);
            }

            return true;
        }

        if (node.IsLeaf)
        {
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.TwoThreeTree, "叶节点未找到");
            }

            return false;
        }

        return await ContainsNodeAsync(node.Children[i], key, delay, debug, refresh);
    }

    private static bool ContainsNode(TwoThreeNode? node, int key, bool debug)
    {
        if (node == null) return false;
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.TwoThreeTree, $"访问 [{node.DisplayLabel}]");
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

    private static int GetChildIndex(TwoThreeNode node, int key)
    {
        if (node.Keys.Count == 1)
        {
            return key < node.Keys[0] ? 0 : 1;
        }

        if (key < node.Keys[0]) return 0;
        if (key < node.Keys[1]) return 1;
        return 2;
    }
}
