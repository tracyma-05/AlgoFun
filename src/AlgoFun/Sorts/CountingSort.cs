using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using SkiaSharp;
using System.Collections.ObjectModel;

namespace AlgoFun.Sorts;

[KeyedService("CountingSort", typeof(IVisualizationSort))]
public class CountingSort : VisualizationSortBase
{
    public override async void Run()
    {
        var min = int.MaxValue;
        var max = int.MinValue;
        var sorting = new int[GetCount()];
        for (var i = 0; i < GetCount(); i++)
        {
            min = Math.Min(min, Numbers[i]);
            max = Math.Max(max, Numbers[i]);
        }

        var counting = new int[max - min + 1];

        // 1. 展示空计数桶，再逐个统计输入元素频次
        ShowCountingArray(new int[counting.Length]);
        await Delay();
        for (var i = 0; i < GetCount(); i++)
        {
            var bucket = Numbers[i] - min;
            counting[bucket]++;
            await SetCountingBar(bucket, counting[bucket], SortConfiguration.Yellow);
        }

        await Delay();

        // 2. 逐步构建前缀和（跳过仍为 0 的空桶）
        for (var i = 1; i < counting.Length; i++)
        {
            var before = counting[i];
            counting[i] += counting[i - 1];
            if (counting[i] == 0)
            {
                continue;
            }

            await SetCountingBar(i, counting[i], SortConfiguration.Orange);
        }

        await Delay();

        // 3. 按稳定计数排序逐步回填输出数组
        ShowSortingArray(new int[GetCount()]);
        await Delay();
        for (var i = GetCount() - 1; i >= 0; i--)
        {
            var bucket = Numbers[i] - min;
            var index = counting[bucket] - 1;
            sorting[index] = Numbers[i];
            counting[bucket]--;
            await SetSortingBar(index, sorting[index], SortConfiguration.Blue);
        }

        Array.Copy(sorting, Numbers, GetCount());

        // 4. 展示最终结果
        ShowSortingArray(Numbers, SortConfiguration.SortedColor);
        await Delay();
    }

    private void ShowCountingArray(int[] values)
    {
        ObservablePoints = new ObservableCollection<SortObservablePoint>();
        for (var i = 0; i < values.Length; i++)
        {
            ObservablePoints.Add(new SortObservablePoint
            {
                X = i,
                Y = values[i],
                PaintColor = SortConfiguration.Blue
            });
        }

        InitChart();
        NotifySeriesUpdated();
    }

    private void ShowSortingArray(int[] values, SKColor? color = null)
    {
        var paint = color ?? SortConfiguration.Blue;
        ObservablePoints = new ObservableCollection<SortObservablePoint>();
        for (var i = 0; i < values.Length; i++)
        {
            ObservablePoints.Add(new SortObservablePoint
            {
                X = i,
                Y = values[i],
                PaintColor = paint
            });
        }

        InitChart();
        NotifySeriesUpdated();
    }

    private async Task SetCountingBar(int index, int value, SKColor color)
    {
        if (index < 0 || index >= ObservablePoints.Count)
        {
            await Delay();
            return;
        }

        var point = ObservablePoints[index];
        point.Y = value;
        point.PaintColor = color;
        await Delay();
    }

    private async Task SetSortingBar(int index, int value, SKColor color)
    {
        if (index < 0 || index >= ObservablePoints.Count)
        {
            await Delay();
            return;
        }

        var point = ObservablePoints[index];
        point.Y = value;
        point.PaintColor = color;
        await Delay();
    }

    protected override SortStaticAnalysis GenerateSortStaticAnalysis()
    {
        return new SortStaticAnalysis
        {
            Description =
            """
            计数排序
            统计每个元素出现的次数，再按元素值顺序回填到输出数组。
            适用于元素值范围较小的整数排序场景。
            """,
            Complexity = new ComplexityAnalysis
            {
                Average = ComplexityType.ONK,
                Best = ComplexityType.ONK,
                Worst = ComplexityType.ONK,
                Space = ComplexityType.ONK,
                OrderType = OrderType.OutPlace,
                IsStable = true
            },
            DataObjects = ["Array"]
        };
    }
}
