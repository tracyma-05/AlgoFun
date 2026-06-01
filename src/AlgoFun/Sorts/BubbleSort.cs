using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using System.Diagnostics;

namespace AlgoFun.Sorts
{
    [KeyedService("BubbleSort", typeof(IVisualizationSort))]
    public class BubbleSort : VisualizationSortBase
    {
        public override async void Run()
        {
            long waitTime = 0;
            long swapCount = 0;
            var sw = Stopwatch.StartNew();
            for (var i = 0; i < Numbers.Length - 1; i++)
            {
                for (var j = 0; j < Numbers.Length - 1 - i; j++)
                {
                    if (Numbers[j] > Numbers[j + 1])
                    {
                        Swap(j, j + 1);
                        swapCount++;
                    }

                    waitTime += await RenderAsync(j, j + 1, Numbers.Length - 1 - i);
                }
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
                冒泡排序(A版本)
                从后往前扫描待排序序列，如果前一个元素比后一个元素大，就交换它们两个，对每一对相邻元素作同样的工作；
                这样，第一次扫描待排序的序列会找到一个最小值并将其放置在第一位，
                第二次扫描待排序的序列会找到一个第二小的值并将其放置在第二位，
                第三次扫描待排序的序列会找到一个第三小的值并将其放置在第三位，
                以此类推，直到将所有元素排序完毕；排序的过程就像泡泡不断的往上冒，
                总是小的泡泡在最上面，大的泡泡在最下面。

                双层循环次数：内循环次数 i=0(n-1),i=1(n-2),i=2(n-3),...,i=n-3(2),i=n-2(1)为等差数列，总次数=n*(0+n-1)/2=n*(n-1)/2
                假设每次比较都需要交换，执行内循环一次时复杂度为2（比较一次+交换一次），所以复杂度=2*n(n-1)/2=n(n-1)
                当n非常大时，多项式以幂次方最大的为标准所以复杂度O=n(n-1)=O(n*n)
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
                void BubbleSort(int[] A)
                {
                    int n = A.Length;
                    for (int i = 0; i < n - 1; i++)
                    {
                        for (int j = 0; j < n - 1 - i; j++)
                        {
                            if (A[j] > A[j + 1])
                            {
                                Swap(ref A[j + 1], ref A[j]);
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