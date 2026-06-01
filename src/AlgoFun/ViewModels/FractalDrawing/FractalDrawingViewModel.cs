using AlgoFun.FractalDrawing;
using AlgoFun.FractalDrawing.Renders;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Microsoft.Extensions.DependencyInjection;
using System.Collections.ObjectModel;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels.FractalDrawing;

public partial class FractalDrawingViewModel : ObservableObject, ITransientDependency
{
    private readonly IServiceProvider _serviceProvider;

    public FractalDrawingViewModel(IServiceProvider serviceProvider)
    {
        _serviceProvider = serviceProvider;
        Depth = 3;
        Height = 500;
        Width = 500;

        var types = FractalAlgorithmNames.GetOrderedTypeNames();
        Algorithms = new ObservableCollection<FractalAlgorithmItem>(
            types.Select(t => new FractalAlgorithmItem(t, FractalAlgorithmNames.GetDisplayName(t))));
        SelectAlgorithmItem = Algorithms.First();

        Render = GetKeyedService(SelectAlgorithmItem.Key);
        Render.ExpectDepth = Depth;
        Render.Width = Width;
        Render.Height = Height;
    }

    [ObservableProperty]
    private INextRender? _render;

    [ObservableProperty]
    private int _depth;

    [ObservableProperty]
    private int _width;

    [ObservableProperty]
    private int _height;

    [ObservableProperty]
    private ObservableCollection<FractalAlgorithmItem> _algorithms = [];

    [ObservableProperty]
    private FractalAlgorithmItem? _selectAlgorithmItem;

    partial void OnSelectAlgorithmItemChanged(FractalAlgorithmItem? oldValue, FractalAlgorithmItem? newValue)
    {
        if (newValue == null || oldValue?.Key == newValue.Key || Render == null)
        {
            return;
        }

        Depth = 3;
        Render = GetKeyedService(newValue.Key);
        Render.ExpectDepth = Depth;
        Render.Width = Width;
        Render.Height = Height;
    }

    partial void OnDepthChanged(int oldValue, int newValue)
    {
        if (oldValue != newValue && Render != null)
        {
            Render.ExpectDepth = Depth;
        }
    }

    [RelayCommand]
    private void AddDepth()
    {
        Depth++;
    }

    [RelayCommand]
    private void SubDepth()
    {
        if (Depth >= 1)
        {
            Depth--;
        }
    }

    private INextRender GetKeyedService(string name)
    {
        return _serviceProvider.GetKeyedService<INextRender>(name)
               ?? throw new InvalidOperationException($"Can not find {name} service.");
    }

}

public sealed class FractalAlgorithmItem(string key, string displayName)
{
    public string Key { get; } = key;
    public string DisplayName { get; } = displayName;
}
