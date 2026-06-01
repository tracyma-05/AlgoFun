using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using System.Diagnostics;

namespace AlgoFun.Sorts
{
    [KeyedService("QuickTwoWaysSort", typeof(IVisualizationSort))]
    public class QuickTwoWaysSort : VisualizationSortBase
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
            var p = Random.Next(l, r) + 1;
            await RenderAsync(l, r, l, p, -1);
            Swap(l, p);
            var v = Numbers[l];
            int i = l + 1, j = r;
            await RenderAsync(l, r, l, i, j);
            while (true)
            {
                await RenderAsync(l, r, l, j, i);
                while (i <= r && Numbers[i] < v)
                {
                    i++;
                    await RenderAsync(l, r, l, i, j);
                }

                while (j >= l + 1 && Numbers[j] > v)
                {
                    j--;
                    await RenderAsync(l, r, l, i, j);
                }

                if (i > j) break;
                Swap(i, j);
                await RenderAsync(l, r, l, j, i);
                i++;
                j--;

                await RenderAsync(l, r, l, i, j);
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
            throw new System.NotImplementedException();
        }
    }
}