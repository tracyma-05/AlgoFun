using AlgoFun.Commons;
using AlgoFun.Infrastructures.Attributes;
using Microsoft.Extensions.DependencyInjection;
using System.Windows.Controls;

namespace AlgoFun.Views.Algo;

[NavigationRegister(Constants.AlgoBubbleSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 1)]
[NavigationRegister(Constants.AlgoBubbleV2Sort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 2)]
[NavigationRegister(Constants.AlgoBubbleCockTailSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 3)]
[NavigationRegister(Constants.AlgoSelectionSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 4)]
[NavigationRegister(Constants.AlgoInsertionSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 5)]
[NavigationRegister(Constants.AlgoInsertionV2Sort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 6)]
[NavigationRegister(Constants.AlgoShellSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 7)]
[NavigationRegister(Constants.AlgoHeapSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 8)]
[NavigationRegister(Constants.AlgoMergeRecursionSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 9)]
[NavigationRegister(Constants.AlgoMergeNoRecursionSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 10)]
[NavigationRegister(Constants.AlgoQuickSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 11)]
[NavigationRegister(Constants.AlgoQuickRandomPivotSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 12)]
[NavigationRegister(Constants.AlgoQuickTwoWaysSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 13)]
[NavigationRegister(Constants.AlgoQuickThreeWaysSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 14)]
[NavigationRegister(Constants.AlgoCountingSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 15)]
[NavigationRegister(Constants.AlgoRadixSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 16)]
[NavigationRegister(Constants.AlgoCombSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 17)]
[NavigationRegister(Constants.AlgoGnomeSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 18)]
[NavigationRegister(Constants.AlgoPancakeSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 19)]
[NavigationRegister(Constants.AlgoBucketSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 20)]
[NavigationRegister(Constants.AlgoCycleSort, Constants.MainRegion, typeof(UserControl), Constants.AlgoIcon, DisplayOrder = 21)]
public partial class SortVisualizationView : UserControl
{
    public SortVisualizationView()
    {
        InitializeComponent();
    }
}
