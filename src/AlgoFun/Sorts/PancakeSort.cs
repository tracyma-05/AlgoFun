using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;

namespace AlgoFun.Sorts;

[KeyedService("PancakeSort", typeof(IVisualizationSort))]
public class PancakeSort : VisualizationSortBase
{
    public override async void Run()
    {
        for (var size = GetCount(); size > 1; size--)
        {
            var maxIndex = 0;
            for (var i = 0; i < size; i++)
            {
                if (Numbers[i] > Numbers[maxIndex])
                {
                    maxIndex = i;
                }

                await RenderAsync(maxIndex, i, size, -1, -1);
            }

            if (maxIndex == size - 1)
            {
                continue;
            }

            if (maxIndex != 0)
            {
                await ReverseAsync(0, maxIndex, size);
            }

            await ReverseAsync(0, size - 1, size);
        }

        await RenderAsync(-1, -1, -1, -1, -1, true);
    }

    private async Task ReverseAsync(int left, int right, int sortedSize)
    {
        var l = left;
        var r = right;
        while (l < r)
        {
            await RenderAsync(-1, -1, sortedSize, l, r);
            Swap(l, r);
            await RenderAsync(-1, -1, sortedSize, l, r);
            l++;
            r--;
        }
    }

    private async Task RenderAsync(
        int maxIndex,
        int scanIndex,
        int sortedSize,
        int flipLeft = -1,
        int flipRight = -1,
        bool completed = false)
    {
        RePainting(maxIndex, scanIndex, sortedSize, flipLeft, flipRight, completed);
        await Delay();
    }

    private void RePainting(
        int maxIndex,
        int scanIndex,
        int sortedSize,
        int flipLeft,
        int flipRight,
        bool completed = false)
    {
        foreach (var item in ObservablePoints)
        {
            var index = (int)item.X;
            item.PaintColor = SortConfiguration.UnSortColor;

            if (index >= sortedSize)
            {
                item.PaintColor = SortConfiguration.SortedColor;
            }

            if (flipLeft >= 0 && flipRight >= 0 && index >= flipLeft && index <= flipRight)
            {
                item.PaintColor = SortConfiguration.Orange;
            }

            if (maxIndex >= 0 && index == maxIndex)
            {
                item.PaintColor = SortConfiguration.Blue;
            }

            if (scanIndex >= 0 && index == scanIndex)
            {
                item.PaintColor = SortConfiguration.Yellow;
            }

            if (flipLeft >= 0 && index == flipLeft)
            {
                item.PaintColor = SortConfiguration.CurrentColor;
            }

            if (flipRight >= 0 && index == flipRight)
            {
                item.PaintColor = SortConfiguration.Brown;
            }

            if (completed)
            {
                item.PaintColor = SortConfiguration.SortedColor;
            }

            item.Y = Numbers[item.MetaData.EntityIndex];
        }
    }

    protected override SortStaticAnalysis GenerateSortStaticAnalysis()
    {
        return new SortStaticAnalysis
        {
            Description = "煎饼排序：每次找出前缀最大值，翻转两次把它送到正确位置，像翻煎饼。",
            Complexity = new ComplexityAnalysis
            {
                Average = ComplexityType.ON2,
                Best = ComplexityType.ON2,
                Worst = ComplexityType.ON2,
                Space = ComplexityType.O1,
                OrderType = OrderType.InPlace,
                IsStable = false
            },
            DataObjects = ["Array"]
        };
    }
}
