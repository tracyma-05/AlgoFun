using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using System.Diagnostics;

namespace AlgoFun.Sorts
{
    [KeyedService("ShellSort", typeof(IVisualizationSort))]
    public class ShellSort : VisualizationSortBase
    {
        public override async void Run()
        {
            long waitTime = 0;
            long swapCount = 0;
            var sw = Stopwatch.StartNew();
            var gap = GetCount();
            while (gap > 1)
            {
                gap /= 2;
                for (int i = gap; i < GetCount(); i++)
                {
                    var j = i - gap;
                    waitTime += await RenderAsync(j, i);
                    for (; j >= 0; j -= gap)
                    {
                        waitTime += await RenderAsync(j, i);
                        if (Numbers[j] > Numbers[j + gap])
                        {
                            Swap(j, j + gap);
                            swapCount++;
                        }
                        else
                        {
                            break;
                        }
                    }

                    waitTime += await RenderAsync(j, i);
                }
            }

            waitTime += await RenderAsync(-1, -1, true);
            sw.Stop();
            Serilog.Log.Information( $"Execute Time:{sw.ElapsedMilliseconds - waitTime}ms, Exchange Count: {swapCount}");
        }

        private async Task<long> RenderAsync(int currentIndex, int gapIndex, bool completed = false)
        {
            var sw = Stopwatch.StartNew();
            RePainting(currentIndex, gapIndex, completed);
            await Delay();
            sw.Stop();
            return sw.ElapsedMilliseconds;
        }

        private void RePainting(int currentIndex, int gapIndex, bool completed = false)
        {
            foreach (var item in ObservablePoints)
            {
                if (item.X >= currentIndex && item.X <= gapIndex)
                {
                    item.PaintColor = SortConfiguration.CurrentColor;
                }
                else
                {
                    item.PaintColor = SortConfiguration.UnSortColor;
                }

                if (item.X == currentIndex)
                {
                    item.PaintColor = SortConfiguration.Blue;
                }

                if (item.X == gapIndex)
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
                Description =
                """
                先取一个小于n的整数d1作为第一个增量，把数组元素分组，
                所有距离为d1的倍数的记录放在同一个组中，先在各组内进行直接插入排序；
                然后，取第二个增量d2<d1重复上述的分组和排序，
                直至所取的增量  =1(  <  …<d2<d1)，即所有记录放在同一组中进行直接插入排序为止。
                """,
                Complexity = new ComplexityAnalysis
                {
                    Average = ComplexityType.ONLOGN,
                    Best = ComplexityType.ON2,
                    Worst = ComplexityType.ON2,
                    Space = ComplexityType.O1,
                    OrderType = OrderType.InPlace,
                    IsStable = false
                },

                ExampleCode =
                """
                while (gap > 1)
                {
                    gap /= 2;
                    for (int i = gap; i < GetCount(); i++)
                    {
                        var j = i - gap;
                        for (; j >= 0; j -= gap)
                        {
                            if (Numbers[j] > Numbers[j + gap])
                            {
                                Swap(j, j + gap);
                                swapCount++;
                            }
                            else
                            {
                                break;
                            }
                        }
                    }
                }
                """,
                DataObjects = new System.Collections.Generic.List<string>
                {
                    "Array"
                }
            };
        }
    }
}