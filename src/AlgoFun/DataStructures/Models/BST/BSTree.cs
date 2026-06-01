using AlgoFun.DataStructures.Helpers;
using AlgoFun.DataStructures.Messages;
using SkiaSharp;

namespace AlgoFun.DataStructures.Models.BST;

public class BSTree<TKey, TValue> where TKey : IComparable<TKey>
{
    private BSTNode<TKey, TValue>? _root;
    private int _size;

    public BSTNode<TKey, TValue>? GetRoot() => _root;

    public bool IsEmpty => _size == 0;

    public async Task Add(TKey key, TValue value, int delay, bool isDebug, EventHandler? eventHandler)
    {
        _root = await Add(_root, key, value, delay, isDebug, eventHandler);
    }

    private async Task DebugNodeAsync(BSTNode<TKey, TValue>? node, int delay, bool isDebug, EventHandler? eventHandler, SKColor color)
    {
        if (!isDebug || node == null || eventHandler == null) return;
        node.CircleSKColor = color;
        eventHandler.Invoke(this, EventArgs.Empty);
        await Task.Delay(delay);
    }

    private async Task<BSTNode<TKey, TValue>> Add(
        BSTNode<TKey, TValue>? node,
        TKey key,
        TValue value,
        int delay,
        bool isDebug,
        EventHandler? eventHandler)
    {
        if (node == null)
        {
            _size++;
            return new BSTNode<TKey, TValue>(key, value);
        }

        DataMessageHelper.SendMessage(RenderType.BSTree, $"{node.Key} - 比较 {key}");
        node.CircleSKColor = SKColors.DodgerBlue;
        await DebugNodeAsync(node, delay, isDebug, eventHandler, SKColors.Orange);

        if (key.CompareTo(node.Key) < 0)
        {
            DataMessageHelper.SendMessage(RenderType.BSTree, $"{node.Key} - 向左插入");
            node.Left = await Add(node.Left, key, value, delay, isDebug, eventHandler);
        }
        else if (key.CompareTo(node.Key) > 0)
        {
            DataMessageHelper.SendMessage(RenderType.BSTree, $"{node.Key} - 向右插入");
            node.Right = await Add(node.Right, key, value, delay, isDebug, eventHandler);
        }
        else
        {
            DataMessageHelper.SendMessage(RenderType.BSTree, $"{node.Key} - 更新值");
            node.Value = value;
        }

        node.CircleSKColor = SKColors.SteelBlue;
        return node;
    }

    public async Task<bool> Contains(TKey key, int delay, bool isDebug, EventHandler? eventHandler)
    {
        var node = _root;
        while (node != null)
        {
            DataMessageHelper.SendMessage(RenderType.BSTree, $"{node.Key} - 查找 {key}");
            node.CircleSKColor = SKColors.DodgerBlue;
            eventHandler?.Invoke(this, EventArgs.Empty);
            if (isDebug) await Task.Delay(delay);

            var cmp = key.CompareTo(node.Key);
            if (cmp == 0)
            {
                node.CircleSKColor = SKColors.LimeGreen;
                eventHandler?.Invoke(this, EventArgs.Empty);
                return true;
            }

            node.CircleSKColor = SKColors.SteelBlue;
            node = cmp < 0 ? node.Left : node.Right;
        }

        return false;
    }

    public async Task Remove(TKey key, int delay, bool isDebug, EventHandler? eventHandler)
    {
        _root = await Remove(_root, key, delay, isDebug, eventHandler);
    }

    private async Task<BSTNode<TKey, TValue>?> Remove(
        BSTNode<TKey, TValue>? node,
        TKey key,
        int delay,
        bool isDebug,
        EventHandler? eventHandler)
    {
        if (node == null) return null;

        DataMessageHelper.SendMessage(RenderType.BSTree, $"{node.Key} - 删除 {key}");
        node.CircleSKColor = SKColors.DodgerBlue;
        await DebugNodeAsync(node, delay, isDebug, eventHandler, SKColors.Orange);

        if (key.CompareTo(node.Key) < 0)
        {
            node.Left = await Remove(node.Left, key, delay, isDebug, eventHandler);
        }
        else if (key.CompareTo(node.Key) > 0)
        {
            node.Right = await Remove(node.Right, key, delay, isDebug, eventHandler);
        }
        else
        {
            if (node.Left == null)
            {
                _size--;
                return node.Right;
            }

            if (node.Right == null)
            {
                _size--;
                return node.Left;
            }

            var successor = GetMinimum(node.Right);
            node.Key = successor.Key;
            node.Value = successor.Value;
            node.Right = await Remove(node.Right, successor.Key, delay, false, eventHandler);
        }

        node.CircleSKColor = SKColors.SteelBlue;
        return node;
    }

    private static BSTNode<TKey, TValue> GetMinimum(BSTNode<TKey, TValue> node)
    {
        while (node.Left != null)
        {
            node = node.Left;
        }

        return node;
    }
}
