using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using LiveChartsCore;
using LiveChartsCore.SkiaSharpView;
using AlgoFun.Infrastructures.Exceptions;
using AlgoFun.Infrastructures.Navigations;
using AlgoFun.Sorts;
using AlgoFun.Sorts.Basic;
using AlgoFun.Sorts.Models;
using Microsoft.Extensions.DependencyInjection;
using System.Collections.ObjectModel;
using System.ComponentModel.DataAnnotations;
using System.Windows;
using AlgoFun.Views.Algo;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels.Algo;

public partial class SortVisualizationViewModel : ObservableValidator, INavigationAware, ITransientDependency
{
    private IVisualizationSort? _visualizationSort;
    private readonly IServiceProvider _serviceProvider;
    private string _algorithmName = string.Empty;

    public SortVisualizationViewModel(IServiceProvider serviceProvider)
    {
        _serviceProvider = serviceProvider;

        var names = Enum.GetNames<GenerationDataType>();
        DataTypes = new(names);
        SelectDataTypeItem = GenerationDataType.Random.ToString();

        Count = 100;
        Bound = 500;
        Delay = 20;
        Series = [];
        Y = [new Axis { MinLimit = 0 }];
    }

    [ObservableProperty]
    private string _algorithmTitle = string.Empty;

    [ObservableProperty]
    private ISeries[] _series;

    [ObservableProperty]
    [Range(1, int.MaxValue)]
    private int _count;

    [ObservableProperty]
    [Range(1, int.MaxValue)]
    private int _bound;

    [ObservableProperty]
    [Range(0, int.MaxValue)]
    private int _delay;

    [ObservableProperty]
    private Axis[] _y;

    [ObservableProperty]
    private ObservableCollection<string> _dataTypes = [];

    [ObservableProperty]
    private string _selectDataTypeItem = string.Empty;

    public void OnNavigatedTo(NavigationContext navigationContext)
    {
        if (string.Equals(_algorithmName, navigationContext.RouteName, StringComparison.Ordinal))
        {
            return;
        }

        _algorithmName = navigationContext.RouteName;
        AlgorithmTitle = SortAlgorithmNames.GetDisplayName(_algorithmName);
        LoadAlgorithm();
    }

    public void OnNavigatedFrom(NavigationContext navigationContext)
    {
    }

    partial void OnCountChanged(int oldValue, int newValue) => ConfigurationChanged(oldValue, newValue);

    partial void OnBoundChanged(int oldValue, int newValue) => ConfigurationChanged(oldValue, newValue);

    partial void OnDelayChanged(int oldValue, int newValue)
    {
        if (oldValue != newValue && _visualizationSort != null)
        {
            _visualizationSort.UpdateDelay(newValue);
        }
    }

    partial void OnSelectDataTypeItemChanged(string? oldValue, string newValue)
    {
        if (string.CompareOrdinal(oldValue, newValue) != 0 && _visualizationSort != null)
        {
            RegenerateSeries();
        }
    }

    [RelayCommand]
    private void Run()
    {
        _visualizationSort?.Run();
    }

    [RelayCommand]
    private void ShowGuide()
    {
        if (string.IsNullOrEmpty(_algorithmName))
        {
            return;
        }

        var title = SortAlgorithmNames.GetDisplayName(_algorithmName);
        var guide = SortAlgorithmGuides.GetGuide(_algorithmName);
        var window = new SortAlgorithmGuideWindow(title, guide);

        if (Application.Current.MainWindow is { IsVisible: true } mainWindow)
        {
            window.Owner = mainWindow;
        }

        window.Show();
    }

    private void LoadAlgorithm()
    {
        _visualizationSort = GetKeyedService<IVisualizationSort>(_algorithmName);

        if (_visualizationSort is VisualizationSortBase sortBase)
        {
            sortBase.SeriesUpdated = series => Series = series;
        }

        RegenerateSeries();
    }

    private void RegenerateSeries()
    {
        if (_visualizationSort == null)
        {
            return;
        }

        Series = _visualizationSort.GenerateSeries(
            Count,
            Bound,
            Delay,
            Enum.Parse<GenerationDataType>(SelectDataTypeItem));
    }

    private void ConfigurationChanged(int oldValue, int newValue)
    {
        if (oldValue != newValue && _visualizationSort != null)
        {
            RegenerateSeries();
        }
    }

    private T GetKeyedService<T>(string name)
    {
        return _serviceProvider.GetKeyedService<T>(name)
               ?? throw new BusinessException($"Can not find {name} service.");
    }
}
