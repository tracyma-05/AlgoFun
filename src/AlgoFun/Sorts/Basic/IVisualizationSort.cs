using LiveChartsCore;
using AlgoFun.Sorts.Models;

namespace AlgoFun.Sorts.Basic
{
    public interface IVisualizationSort
    {
        ISeries[] GenerateSeries(int count, int bound, int delay, GenerationDataType generationDataType = GenerationDataType.Random);

        void UpdateDelay(int delay);

        void Run();

        SortStaticAnalysis SortStaticAnalysis { get; }
    }
}