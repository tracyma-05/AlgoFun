using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using System.Diagnostics;

namespace AlgoFun.Sorts
{
    [KeyedService("QuickSort", typeof(IVisualizationSort))]
    public class QuickSort : VisualizationSortBase
    {
        public override async void Run()
        {
            await RenderAsync(-1, -1, -1, -1, -1);
            await QuickSortInternal(0, Numbers.Length - 1);
            await RenderAsync(-1, -1, -1, -1, -1, true);
        }

        private async Task QuickSortInternal(int l, int r)
        {
            if (l > r) return;
            if (l == r)
            {
                await RenderAsync(l, r, l, -1, -1);
                return;
            }

            await RenderAsync(l, r, -1, -1, -1);

            var p = await Partition(l, r);
            await QuickSortInternal(l, p - 1);
            await QuickSortInternal(p + 1, r);
        }


        private async Task<int> Partition(int l, int r)
        {
            var v = Numbers[l];
            await RenderAsync(l, r, l, l, -1);
            var j = l; //arr[l+1...j] < v; arr[j+1...i)>v
            for (int i = l + 1; i <= r; i++)
            {
                await RenderAsync(l, r, l, j, i);
                if (Numbers[i] < v)
                {
                    j++;
                    Swap(i, j);
                    await RenderAsync(l, r, l, j, i);
                }
            }

            Swap(l, j);
            await RenderAsync(l, r, j, -1, -1);
            return j;
        }

        private async Task<long> RenderAsync(int l, int r, int fixedPivot, int currentPivot, int current, bool completed = false)
        {
            var sw = Stopwatch.StartNew();
            RePainting(l, r, fixedPivot, currentPivot, current, completed);
            await Delay();
            sw.Stop();
            return sw.ElapsedMilliseconds;
        }

        private void RePainting(int l, int r, int fixedPivot, int currentPivot, int current, bool completed = false)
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

                if (item.X > l && item.X <= currentPivot)
                {
                    item.PaintColor = SortConfiguration.Orange;
                }

                if (item.X == fixedPivot)
                {
                    item.PaintColor = SortConfiguration.Blue;
                }

                if (item.X == currentPivot)
                {
                    item.PaintColor = SortConfiguration.Yellow;
                }

                if (item.X == current)
                {
                    item.PaintColor = SortConfiguration.Brown;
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
                简单说是给基准数找正确索引位置的过程
                快速排序是对冒泡排序的一种改进。

                首先选取一个初始值（一般选取待排序序列的第一个值），通过一趟排序将待排序序列分成两个子序列，使左子序列的所有数据都小于这个初始值，右子序列的所有数据都大于这个初始值，
                然后再按此方法分别对这两个子序列进行排序，递归的进行上面的步骤，
                直至每一个数据项都有如下性质：该数据项左边的数据都小于它，右边的数据都大于它，这样，整个序列就有序了。

                O(NLOGN)和归并排序推理类似
                """,
                Complexity = new ComplexityAnalysis
                {
                    Average = ComplexityType.ONLOGN,
                    Best = ComplexityType.ONLOGN,
                    Worst = ComplexityType.ON2,
                    Space = ComplexityType.OLOGN,
                    OrderType = OrderType.InPlace,
                    IsStable = false
                },

                ExampleCode =
                """     
                void QuickSort(int[] A, int low, int high)
                {
                    if (low >= high) return;
                    int pivot = Partition(A, low, high);
                    QuickSort(A, low, pivot - 1);
                    QuickSort(A, pivot + 1, high);
                }

                int Partition(int[] A, int low, int high)
                {
                    int pivot = A[low]; //基准数选取数组第一个元素（哨兵元素）
                    while (low < high)
                    {
                        while (low < high && A[high] >= pivot) --high;
                        A[low] = A[high];
                        while (low < high && A[low] <= pivot) ++low;
                        A[high] = A[low];
                    }
                    A[low] = pivot;
                    return low;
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