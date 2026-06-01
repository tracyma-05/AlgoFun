using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using System.Diagnostics;

namespace AlgoFun.Sorts
{
    [KeyedService("HeapSort", typeof(IVisualizationSort))]
    public class HeapSort : VisualizationSortBase
    {
        public override async void Run()
        {
            await RenderAsync(Numbers.Length, -1, -1);
            //建堆
            for (int i = (Numbers.Length - 1 - 1) / 2; i >= 0; i--)
            {
                await ShiftDown(Numbers.Length, i);
            }

            //堆排序
            for (int i = Numbers.Length - 1; i > 0; i--)
            {
                Swap(0, i);
                await ShiftDown(i, 0);
                await RenderAsync(i, -1, -1);
            }

            await RenderAsync(0, -1, -1, true);
        }

        private async Task ShiftDown(int n, int k)
        {
            while (2 * k + 1 < n)
            {
                var j = 2 * k + 1;
                await RenderAsync(n, k, j);
                if (j + 1 < n && Numbers[j + 1] > Numbers[j])
                {
                    j += 1;
                    await RenderAsync(n, k, j);
                }

                if (Numbers[k] >= Numbers[j])
                {
                    break;
                }

                Swap(k, j);
                k = j;
                await RenderAsync(n, k, j);
            }
        }

        private async Task<long> RenderAsync(int heapIndex, int i, int j, bool completed = false)
        {
            var sw = Stopwatch.StartNew();
            RePainting(heapIndex, i, j, completed);
            await Delay();
            sw.Stop();
            return sw.ElapsedMilliseconds;
        }

        private void RePainting(int heapIndex, int i, int j, bool completed = false)
        {
            foreach (var item in ObservablePoints)
            {
                if (item.X >= heapIndex)
                {
                    item.PaintColor = SortConfiguration.SortedColor;
                }
                else
                {
                    item.PaintColor = SortConfiguration.UnSortColor;
                }

                if (item.X == i)
                {
                    item.PaintColor = SortConfiguration.Blue;
                }

                if (item.X == j)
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
            throw new System.NotImplementedException();
        }
    }
}