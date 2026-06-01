using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using System.Diagnostics;

namespace AlgoFun.Sorts
{
    [KeyedService("SelectionSort", typeof(IVisualizationSort))]
    public class SelectionSort : VisualizationSortBase
    {
        public override async void Run()
        {
            long waitTime = 0;
            long swapCount = 0;
            var sw = Stopwatch.StartNew();
            for (var i = 0; i < SortConfiguration.Count; i++)
            {
                var minIndex = i;
                waitTime += await RenderAsync(i, minIndex, i);
                for (var j = i + 1; j < SortConfiguration.Count; j++)
                {
                    waitTime += await RenderAsync(j, minIndex, i);
                    if (Numbers[j] < Numbers[minIndex])
                    {
                        minIndex = j;
                        waitTime += await RenderAsync(j, minIndex, i);
                    }
                }

                Swap(i, minIndex);
                swapCount++;
                waitTime += await RenderAsync(i, minIndex, i + 1);
            }

            waitTime += await RenderAsync(-1, -1, -1, true);
            sw.Stop();
            Serilog.Log.Information( $"Execute Time:{sw.ElapsedMilliseconds - waitTime}ms, Exchange Count: {swapCount}");
        }

        private async Task<long> RenderAsync(int currentIndex, int minIndex, int sortedIndex, bool completed = false)
        {
            var sw = Stopwatch.StartNew();
            RePainting(currentIndex, minIndex, sortedIndex, completed);
            await Delay();
            sw.Stop();
            return sw.ElapsedMilliseconds;
        }

        private void RePainting(int currentIndex, int minIndex, int sortedIndex, bool completed = false)
        {
            foreach (var item in ObservablePoints)
            {
                if (item.X >= sortedIndex)
                {
                    item.PaintColor = SortConfiguration.UnSortColor;
                }

                if (item.X < sortedIndex)
                {
                    item.PaintColor = SortConfiguration.SortedColor;
                }

                if (item.X == currentIndex)
                {
                    item.PaintColor = SortConfiguration.CurrentColor;
                }

                if (item.X == minIndex)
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
                Description =
                """
                一次从待排序的序列中选出最小（或最大）的一个元素，存放在已排好序的序列的后一个位置，直到全部待排序的数据元素排完。

                双层循环次数：内循环次数 i=0(n),i=1(n-1),i=2(n-2),...,i=n-2(2),i=n-1(1)为等差数列，总次数=(n-1)*(0+n)/2=n*(n-1)/2
                最坏情况每次比较都需要交换，执行内循环一次时复杂度为2（比较一次+交换一次），所以复杂度=2*n(n-1)/2=n(n-1),O=n(n-1)=O(n*n)
                最优情况每次比较都不需要交换,执行内循环一次时复杂度为1（比较一次），，所以复杂度=n(n-1)/2,O=n(n-1)/2=O(n*n)
                """,
                Complexity = new ComplexityAnalysis
                {
                    Average = ComplexityType.ON2,
                    Best = ComplexityType.ON2,
                    Worst = ComplexityType.ON2,
                    Space = ComplexityType.O1,
                    OrderType = OrderType.InPlace,
                    IsStable = false
                },

                ExampleCode =
                """
                void SelectionSort(int[] A)
                {
                    int n = A.Length;
                    int min;
                    for (int i = 0; i < n - 1; i++)
                    {
                        min = i;
                        for (int j = i; j < n; j++)
                        {
                            if (A[min] > A[j])
                            {
                                min = j;
                            }
                        }
                        Swap(ref A[min], ref A[i]);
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