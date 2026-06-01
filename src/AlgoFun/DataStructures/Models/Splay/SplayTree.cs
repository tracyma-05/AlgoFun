using AlgoFun.DataStructures.Helpers;
using AlgoFun.DataStructures.Messages;
using SkiaSharp;

namespace AlgoFun.DataStructures.Models.Splay;

public class SplayTree
{
    private SplayNode? _root;

    public SplayNode? Root => _root;

    public bool IsEmpty => _root == null;

    public void Clear() => _root = null;

    public async Task InsertAsync(int key, int delay, bool debug, EventHandler? refresh)
    {
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.SplayTree, $"插入 {key}");
        }

        if (_root == null)
        {
            _root = new SplayNode(key);
            await HighlightAsync(_root, delay, debug, refresh, SKColors.LimeGreen, "树为空，创建根节点");
            return;
        }

        if (ContainsKey(_root, key))
        {
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.SplayTree, $"键 {key} 已存在，仅伸展到根");
            }

            _root = await SplayAsync(_root, key, delay, debug, refresh);
            return;
        }

        _root = await InsertBstAsync(_root, key, delay, debug, refresh);
        _root = await SplayAsync(_root, key, delay, debug, refresh);
        ResetColors(_root);
        refresh?.Invoke(this, EventArgs.Empty);
    }

    public async Task<bool> ContainsAsync(int key, int delay, bool debug, EventHandler? refresh)
    {
        if (_root == null)
        {
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.SplayTree, "空树");
            }

            return false;
        }

        _root = await SplayAsync(_root, key, delay, debug, refresh);
        var found = _root != null && _root.Key == key;
        if (found && debug)
        {
            _root.CircleColor = SKColors.LimeGreen;
            DataMessageHelper.SendMessage(RenderType.SplayTree, $"找到 {key}，已在根");
            refresh?.Invoke(null, EventArgs.Empty);
            if (delay > 0) await Task.Delay(delay);
        }
        else if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.SplayTree, $"未找到 {key}");
        }

        ResetColors(_root);
        refresh?.Invoke(null, EventArgs.Empty);
        return found;
    }

    public void Remove(int key, bool debug = false)
    {
        if (_root == null) return;
        if (debug)
        {
            DataMessageHelper.SendMessage(RenderType.SplayTree, $"删除 {key}（重建）");
        }

        var keys = InorderKeys().Where(k => k != key).ToList();
        _root = null;
        foreach (var k in keys)
        {
            InsertSync(k);
        }
    }

    public void InsertWithoutAnimation(int key) => InsertSync(key);

    private void InsertSync(int key)
    {
        if (_root == null)
        {
            _root = new SplayNode(key);
            return;
        }

        _root = InsertBst(_root, key);
        _root = Splay(_root, key);
    }

    private static bool ContainsKey(SplayNode? node, int key)
    {
        while (node != null)
        {
            if (key == node.Key) return true;
            node = key < node.Key ? node.Left : node.Right;
        }

        return false;
    }

    private static List<int> InorderKeys(SplayNode? node, List<int>? list = null)
    {
        list ??= new List<int>();
        if (node == null) return list;
        InorderKeys(node.Left, list);
        list.Add(node.Key);
        InorderKeys(node.Right, list);
        return list;
    }

    public List<int> InorderKeys() => InorderKeys(_root);

    private static void ResetColors(SplayNode? node)
    {
        if (node == null) return;
        node.CircleColor = SKColors.SteelBlue;
        ResetColors(node.Left);
        ResetColors(node.Right);
    }

    private static async Task HighlightAsync(
        SplayNode? node,
        int delay,
        bool debug,
        EventHandler? refresh,
        SKColor color,
        string message)
    {
        if (!debug) return;
        DataMessageHelper.SendMessage(RenderType.SplayTree, message);
        if (node != null)
        {
            node.CircleColor = color;
        }

        refresh?.Invoke(null, EventArgs.Empty);
        if (delay > 0) await Task.Delay(delay);
    }

    private async Task<SplayNode?> InsertBstAsync(
        SplayNode? node,
        int key,
        int delay,
        bool debug,
        EventHandler? refresh)
    {
        if (node == null)
        {
            return new SplayNode(key);
        }

        await HighlightAsync(node, delay, debug, refresh, SKColors.DodgerBlue, $"比较 {node.Key} 与 {key}");

        if (key < node.Key)
        {
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.SplayTree, $"{key} < {node.Key}，向左");
                refresh?.Invoke(null, EventArgs.Empty);
                if (delay > 0) await Task.Delay(delay);
            }

            node.Left = await InsertBstAsync(node.Left, key, delay, debug, refresh);
        }
        else
        {
            if (debug)
            {
                DataMessageHelper.SendMessage(RenderType.SplayTree, $"{key} > {node.Key}，向右");
                refresh?.Invoke(null, EventArgs.Empty);
                if (delay > 0) await Task.Delay(delay);
            }

            node.Right = await InsertBstAsync(node.Right, key, delay, debug, refresh);
        }

        return node;
    }

    private static SplayNode? InsertBst(SplayNode? node, int key)
    {
        if (node == null) return new SplayNode(key);
        if (key < node.Key) node.Left = InsertBst(node.Left, key);
        else node.Right = InsertBst(node.Right, key);
        return node;
    }

    private async Task<SplayNode?> SplayAsync(
        SplayNode? root,
        int key,
        int delay,
        bool debug,
        EventHandler? refresh)
    {
        if (root == null) return null;
        if (root.Key == key)
        {
            await HighlightAsync(root, delay, debug, refresh, SKColors.Orange, $"目标 {key} 已在当前节点");
            return root;
        }

        if (key < root.Key)
        {
            if (root.Left == null)
            {
                await HighlightAsync(root, delay, debug, refresh, SKColors.Gray, "左子为空，Zig 结束");
                return root;
            }

            if (key < root.Left.Key)
            {
                root.Left.Left = await SplayAsync(root.Left.Left, key, delay, debug, refresh);
                if (root.Left.Left != null)
                {
                    await HighlightAsync(root, delay, debug, refresh, SKColors.OrangeRed, "Zig-Zig（左-左），右旋");
                    root = RightRotate(root);
                }
            }
            else if (key > root.Left.Key)
            {
                root.Left.Right = await SplayAsync(root.Left.Right, key, delay, debug, refresh);
                if (root.Left.Right != null)
                {
                    await HighlightAsync(root, delay, debug, refresh, SKColors.OrangeRed, "Zig-Zag（左-右），先左旋子再右旋");
                    root.Left = LeftRotate(root.Left);
                }
            }

            if (root.Left != null)
            {
                await HighlightAsync(root, delay, debug, refresh, SKColors.Orange, "Zig（左），右旋");
                return RightRotate(root);
            }

            return root;
        }

        if (root.Right == null)
        {
            await HighlightAsync(root, delay, debug, refresh, SKColors.Gray, "右子为空，Zig 结束");
            return root;
        }

        if (key > root.Right.Key)
        {
            root.Right.Right = await SplayAsync(root.Right.Right, key, delay, debug, refresh);
            if (root.Right.Right != null)
            {
                await HighlightAsync(root, delay, debug, refresh, SKColors.OrangeRed, "Zig-Zig（右-右），左旋");
                root = LeftRotate(root);
            }
        }
        else if (key < root.Right.Key)
        {
            root.Right.Left = await SplayAsync(root.Right.Left, key, delay, debug, refresh);
            if (root.Right.Left != null)
            {
                await HighlightAsync(root, delay, debug, refresh, SKColors.OrangeRed, "Zig-Zag（右-左），先右旋子再左旋");
                root.Right = RightRotate(root.Right);
            }
        }

        if (root.Right != null)
        {
            await HighlightAsync(root, delay, debug, refresh, SKColors.Orange, "Zig（右），左旋");
            return LeftRotate(root);
        }

        return root;
    }

    private static SplayNode Splay(SplayNode root, int key)
    {
        if (root.Key == key) return root;

        if (key < root.Key)
        {
            if (root.Left == null) return root;
            if (key < root.Left.Key)
            {
                root.Left.Left = Splay(root.Left.Left!, key);
                root = RightRotate(root);
            }
            else if (key > root.Left.Key)
            {
                root.Left.Right = Splay(root.Left.Right!, key);
                if (root.Left.Right != null) root.Left = LeftRotate(root.Left);
            }

            return root.Left == null ? root : RightRotate(root);
        }

        if (root.Right == null) return root;
        if (key > root.Right.Key)
        {
            root.Right.Right = Splay(root.Right.Right!, key);
            root = LeftRotate(root);
        }
        else if (key < root.Right.Key)
        {
            root.Right.Left = Splay(root.Right.Left!, key);
            if (root.Right.Left != null) root.Right = RightRotate(root.Right);
        }

        return root.Right == null ? root : LeftRotate(root);
    }

    private static SplayNode RightRotate(SplayNode node)
    {
        var left = node.Left!;
        node.Left = left.Right;
        left.Right = node;
        return left;
    }

    private static SplayNode LeftRotate(SplayNode node)
    {
        var right = node.Right!;
        node.Right = right.Left;
        right.Left = node;
        return right;
    }
}
