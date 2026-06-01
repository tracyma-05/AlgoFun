using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using System.Diagnostics;

namespace AlgoFun.Sorts
{
    [KeyedService("MergeRecursionSort", typeof(IVisualizationSort))]
    public class MergeRecursionSort : VisualizationSortBase
    {
        public override async void Run()
        {
            long waitTime = 0;
            long swapCount = 0;
            var sw = Stopwatch.StartNew();
            waitTime += await RenderAsync(-1, -1, -1);
            await SortInternal(Numbers, 0, Numbers.Length - 1);
            waitTime += await RenderAsync(0, Numbers.Length - 1, Numbers.Length - 1, true);

            sw.Stop();
            Serilog.Log.Information( $"Execute Time:{sw.ElapsedMilliseconds - waitTime}ms, Exchange Count: {swapCount}");
        }

        /// <summary>
        /// 递归使用归并排序，对 arr[l...r] 的范围内进行排序
        /// </summary>
        /// <param name="arr"></param>
        /// <param name="l"></param>
        /// <param name="r"></param>
        private async Task SortInternal(int[] arr, int l, int r)
        {
            //只有一个数据，无需排序
            if (l >= r) return;

            await RenderAsync(l, r, -1);

            var mid = (r + l) / 2;
            await SortInternal(arr, l, mid);
            await SortInternal(arr, mid + 1, r);
            Merge(arr, l, mid, r);
        }

        /// <summary>
        /// 将 arr[l...mid] 以及 arr[mid+1...r] 进行归并排序
        /// </summary>
        /// <param name="arr"></param>
        /// <param name="l"></param>
        /// <param name="mid"></param>
        /// <param name="r"></param>
        private void Merge(int[] arr, int l, int mid, int r)
        {
            var n1 = mid - l + 1;
            var n2 = r - mid;

            int[] lArr = new int[n1];
            int[] rArr = new int[n2];

            for (int i = 0; i < n1; i++)
            {
                lArr[i] = arr[l + i];
            }

            for (int j = 0; j < n2; j++)
            {
                rArr[j] = arr[mid + 1 + j];
            }

            var k = l;
            var x = 0;
            var y = 0;

            while (x < n1 && y < n2)
            {
                if (lArr[x] <= rArr[y])
                {
                    arr[k] = lArr[x];
                    x++;
                }
                else
                {
                    arr[k] = rArr[y];
                    y++;
                }

                k++;
            }

            while (x < n1)
            {
                arr[k] = lArr[x];
                x++;
                k++;
            }

            while (y < n2)
            {
                arr[k] = rArr[y];
                y++;
                k++;
            }
        }

        private async Task<long> RenderAsync(int l, int r, int mergeIndex, bool completed = false)
        {
            var sw = Stopwatch.StartNew();
            RePainting(l, r, mergeIndex, completed);
            await Delay();
            sw.Stop();
            return sw.ElapsedMilliseconds;
        }

        private void RePainting(int l, int r, int mergeIndex, bool completed = false)
        {
            foreach (var item in ObservablePoints)
            {
                if (item.X >= l && item.X <= r)
                {
                    item.PaintColor = SortConfiguration.CurrentColor;
                }
                else
                {
                    item.PaintColor = SortConfiguration.UnSortColor;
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