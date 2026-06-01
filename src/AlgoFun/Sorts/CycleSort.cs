using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;

namespace AlgoFun.Sorts;

[KeyedService("CycleSort", typeof(IVisualizationSort))]
public class CycleSort : VisualizationSortBase
{
    public override async void Run()
    {
        var n = GetCount();
        var targetIndexAtPosition = BuildTargetIndexAtPosition();
        var visited = new bool[n];

        for (var start = 0; start < n; start++)
        {
            if (visited[start] || targetIndexAtPosition[start] == start)
            {
                continue;
            }

            var cycleStart = start;
            await RenderAsync(cycleStart, targetIndexAtPosition[start], false);

            var hold = Numbers[start];
            var current = start;

            while (true)
            {
                var next = targetIndexAtPosition[current];
                if (next == cycleStart)
                {
                    Numbers[current] = hold;
                    break;
                }

                await RenderAsync(cycleStart, next, false);
                Numbers[current] = Numbers[next];
                current = next;
            }

            MarkCycleVisited(start, targetIndexAtPosition, visited);
            await RenderAsync(cycleStart, cycleStart, false);
        }

        await RenderAsync(-1, -1, true);
    }

    /// <summary>
    /// targetIndexAtPosition[p] = 原数组中应放在位置 p 的元素下标（稳定排序）。
    /// </summary>
    private int[] BuildTargetIndexAtPosition()
    {
        var n = GetCount();
        var sortedOriginalIndices = Enumerable.Range(0, n)
            .OrderBy(i => Numbers[i])
            .ThenBy(i => i)
            .ToArray();

        var targetIndexAtPosition = new int[n];
        for (var position = 0; position < n; position++)
        {
            targetIndexAtPosition[position] = sortedOriginalIndices[position];
        }

        return targetIndexAtPosition;
    }

    private static void MarkCycleVisited(int start, int[] targetIndexAtPosition, bool[] visited)
    {
        var current = start;
        do
        {
            visited[current] = true;
            current = targetIndexAtPosition[current];
        } while (current != start);
    }

    private async Task RenderAsync(int cycleStart, int position, bool completed)
    {
        RePainting(cycleStart, position, completed);
        await Delay();
    }

    private void RePainting(int cycleStart, int position, bool completed)
    {
        foreach (var point in ObservablePoints)
        {
            var index = (int)point.X;
            point.PaintColor = SortConfiguration.UnSortColor;

            if (index < cycleStart)
            {
                point.PaintColor = SortConfiguration.SortedColor;
            }

            if (index == cycleStart)
            {
                point.PaintColor = SortConfiguration.Blue;
            }

            if (index == position)
            {
                point.PaintColor = SortConfiguration.CurrentColor;
            }

            if (position > cycleStart && index > cycleStart && index < position)
            {
                point.PaintColor = SortConfiguration.Orange;
            }

            if (completed)
            {
                point.PaintColor = SortConfiguration.SortedColor;
            }

            point.Y = Numbers[index];
        }

        NotifySeriesUpdated();
    }

    protected override SortStaticAnalysis GenerateSortStaticAnalysis()
    {
        return new SortStaticAnalysis
        {
            Description = "循环排序：按稳定排序目标位置分解置换环，沿环逐位写入，交换次数极少。",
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
