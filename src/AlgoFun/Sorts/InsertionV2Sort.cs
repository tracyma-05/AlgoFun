using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using System.Diagnostics;

namespace AlgoFun.Sorts
{
    [KeyedService("InsertionSort", typeof(IVisualizationSort))]
    public class InsertionSort : VisualizationSortBase
    {
        public override async void Run()
        {
            long waitTime = 0;
            long swapCount = 0;
            var sw = Stopwatch.StartNew();
            for (int i = 0; i < SortConfiguration.Count; i++)
            {
                for (var j = i; j > 0 && Numbers[j] < Numbers[j - 1]; j--)
                {
                    var time1 = await RenderAsync(j, j - 1, i);
                    Swap(j, j - 1);
                    swapCount++;

                    var time2 = await RenderAsync(j, j - 1, i);
                    waitTime += time1;
                    waitTime += time2;
                }

                var time3 = await RenderAsync(i, null, i + 1);
                waitTime += time3;
            }

            sw.Stop();
            await RenderAsync(-1, null, SortConfiguration.Count, true);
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
                    item.PaintColor = SortConfiguration.UnSortColor;
                }

                if (item.X <= sortedIndex)
                {
                    item.PaintColor = SortConfiguration.SortedColor;
                }

                if (item.X == currentIndex)
                {
                    item.PaintColor = SortConfiguration.CurrentColor;
                }

                if (compareIndex.HasValue && item.X == compareIndex.Value)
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
                插入排序(直接插入排序)
                把待排序的记录按其关键码值的大小逐个插入到一个已经排好序的有序序列中，直到所有的记录插入完为止，得到一个新的有序序列。

                最坏情况双层循环次数：内循环次数 i=1(1),i=2(2),...,i=n-2(n-2)为等差数列，总次数=(n-2)*(1+n-2)/2=(n-2)*(n-1)/2
                最坏情况每次比较都需要交换，执行内循环一次时复杂度为2（比较一次+交换一次），所以复杂度=2*(n-2)*(n-1)/2,O=(n-1)(n-2)=O(n*n)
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
                void InsertionSort(int[] A)
                {
                    int n = A.Length;
                    for (int i = 1; i < n - 1; i++) //第一个当做有序序列
                    {
                        for (int j = i; j > 0 && A[j - 1] > A[j]; j--) //内循环使用冒泡方式对前面有序序列进行插入
                        {
                            Swap(ref A[j - 1], ref A[j]);
                        }
                    }
                }
                """,
                DataObjects = new System.Collections.Generic.List<string>
                {
                    "Array",
                    "LinkList"
                }
            };
        }
    }
}