using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;

namespace AlgoFun.Sorts
{
    [KeyedService("MergeNoRecursionSort", typeof(IVisualizationSort))]
    public class MergeNoRecursionSort : VisualizationSortBase
    {
        public override async void Run()
        {
            await RenderAsync(-1, -1, -1);
            await MergeSortIterative(Numbers);
            await RenderAsync(0, Numbers.Length - 1, Numbers.Length - 1, true);
        }

        public async Task MergeSortIterative(int[] arr)
        {
            int n = arr.Length;
            int currentSize;

            for (currentSize = 1; currentSize <= n - 1; currentSize = 2 * currentSize)
            {
                for (int leftStart = 0; leftStart < n - 1; leftStart += 2 * currentSize)
                {
                    var mid = Math.Min(leftStart + currentSize - 1, n - 1);
                    var rightEnd = Math.Min(leftStart + 2 * currentSize - 1, n - 1);

                    await RenderAsync(leftStart, rightEnd, mid);
                    Merge(arr, leftStart, mid, rightEnd);
                }
            }
        }

        public static void Merge(int[] arr, int left, int mid, int right)
        {
            var n1 = mid - left + 1;
            var n2 = right - mid;

            var L = new int[n1];
            var R = new int[n2];

            for (var i = 0; i < n1; i++)
            {
                L[i] = arr[left + i];
            }

            for (var j = 0; j < n2; j++)
            {
                R[j] = arr[mid + 1 + j];
            }

            var k = left;
            int x = 0, y = 0;

            while (x < n1 && y < n2)
            {
                if (L[x] <= R[y])
                {
                    arr[k] = L[x];
                    x++;
                }
                else
                {
                    arr[k] = R[y];
                    y++;
                }
                k++;
            }

            while (x < n1)
            {
                arr[k] = L[x];
                x++;
                k++;
            }

            while (y < n2)
            {
                arr[k] = R[y];
                y++;
                k++;
            }
        }

        private async Task RenderAsync(int l, int r, int mergeIndex, bool completed = false)
        {
            RePainting(l, r, mergeIndex, completed);
            await Delay();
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
            throw new System.NotImplementedException();
        }
    }
}