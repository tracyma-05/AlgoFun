using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using SkiaSharp;
using System.Collections.ObjectModel;

namespace AlgoFun.Sorts;

[KeyedService("BucketSort", typeof(IVisualizationSort))]
public class BucketSort : VisualizationSortBase
{
    public override async void Run()
    {
        var n = GetCount();
        var min = Numbers.Min();
        var max = Numbers.Max();
        var bucketCount = Math.Clamp((int)Math.Sqrt(n), 3, 10);
        var buckets = new List<int>[bucketCount];
        for (var i = 0; i < bucketCount; i++)
        {
            buckets[i] = [];
        }

        RestoreMainChart();
        await Delay();

        for (var i = 0; i < n; i++)
        {
            var bucket = GetBucketIndex(Numbers[i], min, max, bucketCount);
            buckets[bucket].Add(Numbers[i]);
            await HighlightAssign(i, bucket);
        }

        await Delay();
        ShowBucketSizes(buckets.Select(b => b.Count).ToArray());
        await Delay();

        for (var b = 0; b < bucketCount; b++)
        {
            if (buckets[b].Count <= 1)
            {
                continue;
            }

            await SortBucketAsync(buckets[b], b);
        }

        RestoreMainChart();
        await Delay();

        var writeIndex = 0;
        for (var b = 0; b < bucketCount; b++)
        {
            foreach (var value in buckets[b])
            {
                Numbers[writeIndex] = value;
                await PlaceMerged(writeIndex, value, b);
                writeIndex++;
            }
        }

        ShowMainArray(Numbers, SortConfiguration.SortedColor);
        await Delay();
    }

    private static int GetBucketIndex(int value, int min, int max, int bucketCount)
    {
        if (max == min)
        {
            return 0;
        }

        var index = (value - min) * (bucketCount - 1) / (max - min);
        return Math.Clamp(index, 0, bucketCount - 1);
    }

    private static SKColor BucketColor(int bucket) =>
        bucket switch
        {
            0 => SKColors.Blue,
            1 => SKColors.Yellow,
            2 => SKColors.Orange,
            3 => SKColors.Brown,
            _ => SKColors.Red
        };

    private async Task SortBucketAsync(List<int> bucket, int bucketIndex)
    {
        ShowBucketElements(bucket, bucketIndex);
        await Delay();

        for (var i = 1; i < bucket.Count; i++)
        {
            var key = bucket[i];
            var j = i - 1;
            while (j >= 0 && bucket[j] > key)
            {
                bucket[j + 1] = bucket[j];
                j--;
                ShowBucketElements(bucket, bucketIndex, j + 1, i);
                await Delay();
            }

            bucket[j + 1] = key;
            ShowBucketElements(bucket, bucketIndex, j + 1, i);
            await Delay();
        }
    }

    private async Task HighlightAssign(int index, int bucket)
    {
        if (index < 0 || index >= ObservablePoints.Count)
        {
            return;
        }

        ObservablePoints[index].PaintColor = BucketColor(bucket);
        await Delay();
    }

    private void RestoreMainChart()
    {
        ShowMainArray(Numbers);
    }

    private void ShowMainArray(int[] values, SKColor? color = null)
    {
        var paint = color ?? SortConfiguration.UnSortColor;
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

    private void ShowBucketElements(List<int> bucket, int bucketIndex, int current = -1, int compare = -1)
    {
        ObservablePoints = new ObservableCollection<SortObservablePoint>();
        for (var i = 0; i < bucket.Count; i++)
        {
            var color = BucketColor(bucketIndex);
            if (i == current)
            {
                color = SortConfiguration.CurrentColor;
            }

            if (i == compare)
            {
                color = SortConfiguration.Blue;
            }

            ObservablePoints.Add(new SortObservablePoint
            {
                X = i,
                Y = bucket[i],
                PaintColor = color
            });
        }

        InitChart();
        NotifySeriesUpdated();
    }

    private void ShowBucketSizes(int[] sizes)
    {
        ObservablePoints = new ObservableCollection<SortObservablePoint>();
        for (var i = 0; i < sizes.Length; i++)
        {
            ObservablePoints.Add(new SortObservablePoint
            {
                X = i,
                Y = sizes[i],
                PaintColor = BucketColor(i)
            });
        }

        InitChart();
        NotifySeriesUpdated();
    }

    private async Task PlaceMerged(int index, int value, int bucket)
    {
        if (index < 0 || index >= ObservablePoints.Count)
        {
            await Delay();
            return;
        }

        var point = ObservablePoints[index];
        point.Y = value;
        point.PaintColor = BucketColor(bucket);
        await Delay();
    }

    protected override SortStaticAnalysis GenerateSortStaticAnalysis()
    {
        return new SortStaticAnalysis
        {
            Description = "桶排序：按数值范围分桶，桶内插入排序，再按桶序合并。",
            Complexity = new ComplexityAnalysis
            {
                Average = ComplexityType.ON,
                Best = ComplexityType.ON,
                Worst = ComplexityType.ON2,
                Space = ComplexityType.ON,
                OrderType = OrderType.OutPlace,
                IsStable = true
            },
            DataObjects = ["Array"]
        };
    }
}
