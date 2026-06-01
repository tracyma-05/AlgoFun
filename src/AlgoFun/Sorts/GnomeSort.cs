using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;

namespace AlgoFun.Sorts;

[KeyedService("GnomeSort", typeof(IVisualizationSort))]
public class GnomeSort : VisualizationSortBase
{
    public override async void Run()
    {
        var index = 0;
        while (index < GetCount())
        {
            if (index == 0 || Numbers[index] >= Numbers[index - 1])
            {
                await RenderAsync(index, null);
                index++;
            }
            else
            {
                Swap(index, index - 1);
                await RenderAsync(index, index - 1);
                index--;
            }
        }

        await RenderAsync(-1, null, true);
    }

    private async Task RenderAsync(int index, int? prevIndex, bool completed = false)
    {
        RePainting(index, prevIndex, completed);
        await Delay();
    }

    private void RePainting(int index, int? prevIndex, bool completed = false)
    {
        foreach (var item in ObservablePoints)
        {
            item.PaintColor = SortConfiguration.UnSortColor;

            if (item.X == index)
            {
                item.PaintColor = SortConfiguration.CurrentColor;
            }

            if (prevIndex.HasValue && item.X == prevIndex.Value)
            {
                item.PaintColor = SortConfiguration.Blue;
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
            Description = "地精排序：像整理花盆，顺序不对就与前一个交换并后退，对了再前进。",
            Complexity = new ComplexityAnalysis
            {
                Average = ComplexityType.ON2,
                Best = ComplexityType.ON,
                Worst = ComplexityType.ON2,
                Space = ComplexityType.O1,
                OrderType = OrderType.InPlace,
                IsStable = true
            },
            DataObjects = ["Array"]
        };
    }
}
