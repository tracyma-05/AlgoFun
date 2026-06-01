using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using SkiaSharp;
using System.Collections.ObjectModel;

namespace AlgoFun.Sorts;

[KeyedService("RadixSort", typeof(IVisualizationSort))]
public class RadixSort : VisualizationSortBase
{
    private const int Radix = 10;

    public override async void Run()
    {
        var max = Numbers.Max();
        RestoreMainChart();

        for (var exp = 1; max / exp > 0; exp *= Radix)
        {
            await SortByDigitAsync(exp);
        }

        ShowMainArray(Numbers, SortConfiguration.SortedColor);
        await Delay();
    }

    private async Task SortByDigitAsync(int exp)
    {
        var n = GetCount();
        var output = new int[n];
        var count = new int[Radix];

        for (var i = 0; i < n; i++)
        {
            var digit = (Numbers[i] / exp) % Radix;
            count[digit]++;
            HighlightDigit(i, digit);
            await Delay();
        }

        ShowBucketArray(count);
        await Delay();

        for (var i = 1; i < Radix; i++)
        {
            count[i] += count[i - 1];
            if (count[i] > 0)
            {
                await SetBucketBar(i, count[i], SortConfiguration.Orange);
            }
        }

        await Delay();
        RestoreMainChart();

        for (var i = n - 1; i >= 0; i--)
        {
            var digit = (Numbers[i] / exp) % Radix;
            var index = count[digit] - 1;
            output[index] = Numbers[i];
            count[digit]--;
            await PlaceBar(index, output[index], digit);
        }

        Array.Copy(output, Numbers, n);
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

    private void ShowBucketArray(int[] counts)
    {
        ObservablePoints = new ObservableCollection<SortObservablePoint>();
        for (var i = 0; i < Radix; i++)
        {
            ObservablePoints.Add(new SortObservablePoint
            {
                X = i,
                Y = counts[i],
                PaintColor = SortConfiguration.Blue
            });
        }

        InitChart();
        NotifySeriesUpdated();
    }

    private async Task HighlightDigit(int index, int digit)
    {
        if (index < 0 || index >= ObservablePoints.Count)
        {
            return;
        }

        var point = ObservablePoints[index];
        point.PaintColor = SortConfiguration.Yellow;
        await Delay();
        point.PaintColor = SortConfiguration.UnSortColor;
    }

    private async Task SetBucketBar(int bucket, int value, SKColor color)
    {
        if (bucket < 0 || bucket >= ObservablePoints.Count)
        {
            await Delay();
            return;
        }

        var point = ObservablePoints[bucket];
        point.Y = value;
        point.PaintColor = color;
        await Delay();
    }

    private async Task PlaceBar(int index, int value, int digit)
    {
        if (index < 0 || index >= ObservablePoints.Count)
        {
            await Delay();
            return;
        }

        var point = ObservablePoints[index];
        point.Y = value;
        point.PaintColor = digit switch
        {
            0 => SortConfiguration.Blue,
            1 => SortConfiguration.Yellow,
            2 => SortConfiguration.Orange,
            3 => SortConfiguration.Brown,
            _ => SortConfiguration.CurrentColor
        };
        await Delay();
    }

    protected override SortStaticAnalysis GenerateSortStaticAnalysis()
    {
        return new SortStaticAnalysis
        {
            Description = "基数排序（LSD）：按个位、十位、百位…逐轮用计数排序稳定收集。",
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
