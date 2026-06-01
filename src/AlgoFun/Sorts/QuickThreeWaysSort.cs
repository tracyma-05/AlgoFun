using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using System.Diagnostics;

namespace AlgoFun.Sorts
{
    [KeyedService("QuickThreeWaysSort", typeof(IVisualizationSort))]
    public class QuickThreeWaysSort : VisualizationSortBase
    {
        public override async void Run()
        {
            await RenderAsync(-1, -1, -1, -1, -1, -1);
            await QuickSort3Way(0, Numbers.Length - 1);
            await RenderAsync(-1, -1, -1, -1, -1, -1, true);
        }

        public async Task QuickSort3Way(int l, int r)
        {
            if (l > r) return;
            if (l == r)
            {
                await RenderAsync(l, r, l, -1, -1, -1);
                return;
            }

            await RenderAsync(l, r, -1, -1, -1, -1);

            var p = Random.Next(l, r) + 1;
            await RenderAsync(l, r, l, p, -1, -1);
            Swap(l, p);
            var v = Numbers[l];

            await RenderAsync(l, r, l, l, -1, -1);

            var lt = l;
            var gt = r + 1;
            var i = l;
            await RenderAsync(l, r, l, l, lt, gt);

            while (i < gt)
            {
                if (Numbers[i] < v)
                {
                    Swap(i, lt);
                    lt++;
                    i++;
                }
                else if (Numbers[i] > v)
                {
                    gt--;
                    Swap(i, gt);
                }
                else
                {
                    i++;
                }

                await RenderAsync(l, r, l, i, lt, gt);
            }

            await RenderAsync(l, r, l, -1, lt, gt);

            await QuickSort3Way(l, lt - 1);
            await QuickSort3Way(gt, r);
        }

        private async Task<long> RenderAsync(int l, int r, int fixedPivot, int currentPivot, int currentL, int currentR, bool completed = false)
        {
            var sw = Stopwatch.StartNew();
            RePainting(l, r, fixedPivot, currentPivot, currentL, currentR, completed);
            await Delay();
            sw.Stop();
            return sw.ElapsedMilliseconds;
        }

        private void RePainting(int l, int r, int fixedPivot, int currentPivot, int currentL, int currentR, bool completed = false)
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

                if (item.X >= l && item.X <= currentL)
                {
                    item.PaintColor = SortConfiguration.Brown;
                }

                if (item.X >= currentR && item.X <= r)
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