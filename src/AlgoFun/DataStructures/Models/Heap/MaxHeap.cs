using AlgoFun.DataStructures.Helpers;
using AlgoFun.DataStructures.Messages;
using SkiaSharp;

namespace AlgoFun.DataStructures.Models.Heap;

public class MaxHeap
{
    private readonly List<int> _items = new();

    public IReadOnlyList<int> Items => _items;

    public bool IsEmpty => _items.Count == 0;

    public MaxHeapNode? BuildVisualRoot()
    {
        if (_items.Count == 0) return null;

        var nodes = new MaxHeapNode[_items.Count];
        for (var i = 0; i < _items.Count; i++)
        {
            nodes[i] = new MaxHeapNode
            {
                Key = _items[i],
                Index = i,
                CircleSKColor = i == 0 ? SKColors.DarkGreen : SKColors.SeaGreen
            };
        }

        for (var i = 0; i < _items.Count; i++)
        {
            var left = 2 * i + 1;
            var right = 2 * i + 2;
            if (left < _items.Count) nodes[i].Left = nodes[left];
            if (right < _items.Count) nodes[i].Right = nodes[right];
        }

        return nodes[0];
    }

    public async Task Add(int key, int delay, bool isDebug, EventHandler? eventHandler)
    {
        _items.Add(key);
        DataMessageHelper.SendMessage(RenderType.MaxHeap, $"插入 {key} 到堆尾，索引 {_items.Count - 1}");
        HighlightAll(isDebug, eventHandler, SKColors.LightGray);
        await SiftUp(_items.Count - 1, delay, isDebug, eventHandler);
    }

    public async Task<int?> ExtractMax(int delay, bool isDebug, EventHandler? eventHandler)
    {
        if (_items.Count == 0) return null;

        var max = _items[0];
        DataMessageHelper.SendMessage(RenderType.MaxHeap, $"删除堆顶最大值 {max}");
        _items[0] = _items[^1];
        _items.RemoveAt(_items.Count - 1);

        if (_items.Count > 0)
        {
            HighlightAll(isDebug, eventHandler, SKColors.LightGray);
            await SiftDown(0, delay, isDebug, eventHandler);
        }

        return max;
    }

    public async Task<bool> Contains(int key, int delay, bool isDebug, EventHandler? eventHandler)
    {
        foreach (var value in _items)
        {
            if (isDebug)
            {
                DataMessageHelper.SendMessage(RenderType.MaxHeap, $"检查 {value}");
                eventHandler?.Invoke(this, EventArgs.Empty);
                await Task.Delay(delay);
            }

            if (value == key)
            {
                DataMessageHelper.SendMessage(RenderType.MaxHeap, $"找到 {key}");
                return true;
            }
        }

        return false;
    }

    public void Load(IEnumerable<int> values)
    {
        _items.Clear();
        _items.AddRange(values);
        for (var i = _items.Count / 2 - 1; i >= 0; i--)
        {
            SiftDownSync(i);
        }
    }

    private void SiftDownSync(int index)
    {
        while (true)
        {
            var largest = index;
            var left = 2 * index + 1;
            var right = 2 * index + 2;

            if (left < _items.Count && _items[left] > _items[largest]) largest = left;
            if (right < _items.Count && _items[right] > _items[largest]) largest = right;
            if (largest == index) break;

            (_items[index], _items[largest]) = (_items[largest], _items[index]);
            index = largest;
        }
    }

    private async Task SiftUp(int index, int delay, bool isDebug, EventHandler? eventHandler)
    {
        while (index > 0)
        {
            var parent = (index - 1) / 2;
            if (_items[index] <= _items[parent]) break;

            DataMessageHelper.SendMessage(RenderType.MaxHeap, $"上浮：交换 {_items[index]} 与父节点 {_items[parent]}");
            (_items[index], _items[parent]) = (_items[parent], _items[index]);
            eventHandler?.Invoke(this, EventArgs.Empty);
            if (isDebug) await Task.Delay(delay);
            index = parent;
        }
    }

    private async Task SiftDown(int index, int delay, bool isDebug, EventHandler? eventHandler)
    {
        while (true)
        {
            var largest = index;
            var left = 2 * index + 1;
            var right = 2 * index + 2;

            if (left < _items.Count && _items[left] > _items[largest]) largest = left;
            if (right < _items.Count && _items[right] > _items[largest]) largest = right;
            if (largest == index) break;

            DataMessageHelper.SendMessage(RenderType.MaxHeap, $"下沉：交换 {_items[index]} 与子节点 {_items[largest]}");
            (_items[index], _items[largest]) = (_items[largest], _items[index]);
            eventHandler?.Invoke(this, EventArgs.Empty);
            if (isDebug) await Task.Delay(delay);
            index = largest;
        }
    }

    private void HighlightAll(bool isDebug, EventHandler? eventHandler, SKColor _)
    {
        if (!isDebug) return;
        eventHandler?.Invoke(this, EventArgs.Empty);
    }
}
