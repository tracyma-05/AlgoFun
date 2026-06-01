using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using System.Diagnostics;

namespace AlgoFun.Sorts
{
    [KeyedService("InsertionV2Sort", typeof(IVisualizationSort))]
    public class InsertionV2Sort : VisualizationSortBase
    {
        public override async void Run()
        {
            long waitTime = 0;
            long swapCount = 0;
            var sw = Stopwatch.StartNew();
            int j, tmp;
            for (int i = 0; i < SortConfiguration.Count; i++)
            {
                tmp = Numbers[i];
                for (j = i; j > 0 && tmp < Numbers[j - 1]; j--)
                {
                    var time1 = await RenderAsync(j, j - 1, i);
                    //Swap(j, j - 1);
                    Numbers[j] = Numbers[j - 1];
                    //swapCount++;

                    var time2 = await RenderAsync(j, j - 1, i);
                    waitTime += time1;
                    waitTime += time2;
                }

                Numbers[j] = tmp;
                swapCount++;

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
                插入排序(E版本)(优化版本)
                减少交换的次数！
                时间复杂度:
                    最优情况双层循环次数：内循环次数 i=1(1),i=2(1),...,i=n-2(1)，总次数=(n-2) 
                    最优情况每次比较都不需要交换，执行内循环一次时复杂度为1（比较一次），所以复杂度=2*(n-2),O=2(n-2)=O(n)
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
                int j, tmp;
                for (int i = 0; i < SortConfiguration.Count; i++)
                {
                    tmp = Numbers[i];
                    for (j = i; j > 0 && tmp < Numbers[j - 1]; j--)
                    {
                        Numbers[j] = Numbers[j - 1];
                    }

                    Numbers[j] = tmp;

                    waitTime += time3;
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