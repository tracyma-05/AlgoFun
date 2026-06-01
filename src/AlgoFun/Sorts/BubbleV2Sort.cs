using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using System.Diagnostics;

namespace AlgoFun.Sorts
{
    [KeyedService("BubbleV2Sort", typeof(IVisualizationSort))]
    public class BubbleV2Sort : VisualizationSortBase
    {
        public override async void Run()
        {
            long waitTime = 0;
            long swapCount = 0;
            var sw = Stopwatch.StartNew();
            var sorted = false;
            var n = Numbers.Length - 1;
            var count = 0;
            while (!sorted)
            {
                sorted = true;
                for (var i = 0; i < n; i++)
                {
                    if (Numbers[i] > Numbers[i + 1])
                    {
                        Swap(i, i + 1);
                        sorted = false;
                        swapCount++;
                    }

                    waitTime += await RenderAsync(i, i + 1, Numbers.Length - 1 - count);
                }

                count++;
                n--;
            }

            sw.Stop();
            await RenderAsync(-1, null, 0, true);
            Serilog.Log.Information( $"Execute Time:{sw.ElapsedMilliseconds - waitTime}ms, Exchange Count: {swapCount}");
        }

        private async Task<long> RenderAsync(int currentIndex, int? compareIndex, int sortedIndex, bool completed = false)
        {
            var sw = Stopwatch.StartNew();
            RePainting(currentIndex, compareIndex, sortedIndex, completed);
            await Delay();
            sw.Stop();
            return sw.ElapsedMilliseconds;
        }

        private void RePainting(int currentIndex, int? compareIndex, int sortedIndex, bool completed = false)
        {
            foreach (var item in ObservablePoints)
            {
                if (item.X > sortedIndex)
                {
                    item.PaintColor = SortConfiguration.SortedColor;
                }

                if (item.X <= sortedIndex)
                {
                    item.PaintColor = SortConfiguration.UnSortColor;
                }

                if (item.X == currentIndex || item.X == compareIndex)
                {
                    item.PaintColor = SortConfiguration.CurrentColor;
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
                冒泡排序（E版本）(最优版本)
                最优的时间复杂度：当数据本身是有序的时候，只会比较但是不会交换，内循环执行一圈就结束了，复杂度O=n-1=O(n)
                最坏的时间复杂度：O=n(n-1)=O(n*n)
                """,
                Complexity = new ComplexityAnalysis
                {
                    Average = ComplexityType.ON2,
                    Best = ComplexityType.ON,
                    Worst = ComplexityType.ON2,
                    Space = ComplexityType.O1,
                    OrderType = OrderType.InPlace,
                    IsStable = true
                },

                ExampleCode =
                """ 
                void BubbleSort_E(int[] A)
                {
                    int n = A.Length;
                    bool sorted = false; //整体排序标志，首先假定尚未排序
                    while (!sorted)
                    {
                        sorted = true;//假定有序
                        for (int i = 0; i < n - 1; i++)
                        {
                            if (A[i] > A[i + 1])
                            {
                                Swap(ref A[i + 1], ref A[i]);
                                sorted = false;
                            }
                        }
                        n--;//因整体排序不能保证，需要清除排序标志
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