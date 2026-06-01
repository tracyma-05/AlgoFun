using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;

namespace AlgoFun.Sorts;

[KeyedService("CombSort", typeof(IVisualizationSort))]
public class CombSort : VisualizationSortBase
{
    public override async void Run()
    {
        var n = GetCount();
        var gap = n;
        var swapped = true;

        while (gap > 1 || swapped)
        {
            if (gap > 1)
            {
                gap = Math.Max(1, (int)(gap / 1.3));
            }

            swapped = false;
            for (var i = gap; i < n; i++)
            {
                var j = i - gap;
                await RenderAsync(j, i, gap);
                if (Numbers[j] > Numbers[i])
                {
                    Swap(j, i);
                    swapped = true;
                    await RenderAsync(j, i, gap);
                }
            }
        }

        await RenderAsync(-1, -1, -1, true);
    }

    private async Task RenderAsync(int leftIndex, int rightIndex, int gap, bool completed = false)
    {
        RePainting(leftIndex, rightIndex, gap, completed);
        await Delay();
    }

    private void RePainting(int leftIndex, int rightIndex, int gap, bool completed = false)
    {
        foreach (var item in ObservablePoints)
        {
            var index = (int)item.X;
            item.PaintColor = SortConfiguration.UnSortColor;

            if (index >= leftIndex && index <= rightIndex)
            {
                item.PaintColor = SortConfiguration.CurrentColor;
            }

            if (index == leftIndex)
            {
                item.PaintColor = SortConfiguration.Blue;
            }

            if (index == rightIndex)
            {
                item.PaintColor = SortConfiguration.Yellow;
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
            Description = "梳排序：间隔按 1.3 倍缩小，在相距 gap 的元素间比较交换，是冒泡与插入的折中。",
            Complexity = new ComplexityAnalysis
            {
                Average = ComplexityType.ONLOGN,
                Best = ComplexityType.ONLOGN,
                Worst = ComplexityType.ON2,
                Space = ComplexityType.O1,
                OrderType = OrderType.InPlace,
                IsStable = false
            },
            DataObjects = ["Array"]
        };
    }
}
