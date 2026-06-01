using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using System.Diagnostics;

namespace AlgoFun.Sorts
{
    [KeyedService("BubbleCockTailSort", typeof(IVisualizationSort))]
    public class BubbleCockTailSort : VisualizationSortBase
    {
        public override async void Run()
        {
            long waitTime = 0;
            long swapCount = 0;
            var sw = Stopwatch.StartNew();
            int j = -1, k = -1;
            for (int i = 0; i < GetCount() / 2; i++)
            {
                waitTime += await RenderAsync(i, -1, -1);
                var flag = true;
                for (j = 0; j < GetCount() - i - 1; j++)
                {
                    waitTime += await RenderAsync(i, j, k);
                    if (Numbers[j] > Numbers[j + 1])
                    {
                        Swap(j, j + 1);
                        swapCount++;
                        flag = false;
                    }
                }

                waitTime += await RenderAsync(i, j, k);
                if (flag) break;

                flag = true;
                for (k = GetCount() - i - 1; k > i; k--)
                {
                    waitTime += await RenderAsync(i, j, k);
                    if (Numbers[k] < Numbers[k - 1])
                    {
                        Swap(k, k - 1);
                        swapCount++;
                        flag = false;
                    }
                }

                waitTime += await RenderAsync(i, j, k);
                if (flag) break;
            }

            waitTime += await RenderAsync(-1, -1, -1, true);
            sw.Stop();
            Serilog.Log.Information( $"Execute Time:{sw.ElapsedMilliseconds - waitTime}ms, Exchange Count: {swapCount}");
        }

        private async Task<long> RenderAsync(int i, int j, int k, bool completed = false)
        {
            var sw = Stopwatch.StartNew();
            RePainting(i, j, k, completed);
            await Delay();
            sw.Stop();
            return sw.ElapsedMilliseconds;
        }

        private void RePainting(int i, int j, int k, bool completed = false)
        {
            foreach (var item in ObservablePoints)
            {
                item.PaintColor = SortConfiguration.UnSortColor;
                if (item.X == i)
                {
                    item.PaintColor = SortConfiguration.Blue;
                }

                if (item.X == j)
                {
                    item.PaintColor = SortConfiguration.Yellow;
                }

                if (item.X == k)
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