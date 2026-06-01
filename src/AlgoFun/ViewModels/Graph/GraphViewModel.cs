using AlgoFun.Graph.Renders;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Microsoft.Extensions.DependencyInjection;
using SkiaSharp;
using System.Collections.ObjectModel;
using System.Reflection;
using System.Text;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels.Graph;

public partial class GraphViewModel : ObservableObject, ITransientDependency
{
    private readonly IServiceProvider _serviceProvider;

    public GraphViewModel(IServiceProvider serviceProvider)
    {
        _serviceProvider = serviceProvider;
        InitRawData();
        InitDependencyData();
        InitRenderData(Render);
    }

    [ObservableProperty]
    private IGraphRender _render = null!;

    [ObservableProperty]
    private int _width;

    [ObservableProperty]
    private int _height;

    [ObservableProperty]
    private int _delay;

    [ObservableProperty]
    private string _input = string.Empty;

    [ObservableProperty]
    private string _response = string.Empty;

    [ObservableProperty]
    private ObservableCollection<string> _algorithms = [];

    [ObservableProperty]
    private string _selectAlgorithmItem = string.Empty;

    partial void OnHeightChanged(int oldValue, int newValue)
    {
        if (Render != null)
        {
            Render.Height = newValue;
        }
    }

    partial void OnWidthChanged(int oldValue, int newValue)
    {
        if (Render != null)
        {
            Render.Width = newValue;
        }
    }

    partial void OnDelayChanged(int oldValue, int newValue)
    {
        if (Render != null)
        {
            Render.Delay = newValue;
        }
    }

    partial void OnSelectAlgorithmItemChanged(string? oldValue, string newValue)
    {
        if (string.IsNullOrEmpty(newValue) || oldValue == newValue)
        {
            return;
        }

        Render = GetKeyedService<IGraphRender>(newValue);
        InitRenderData(Render);
    }

    [RelayCommand]
    private void MouseLeftButtonDown(SKPoint sKPoint)
    {
        Render.MouseLeftButtonDown(sKPoint);
    }

    [RelayCommand]
    private void MouseRightButtonDown(SKPoint sKPoint)
    {
        Render.MouseRightButtonDown(sKPoint);
    }

    [RelayCommand]
    private void MouseLeftButtonUp(SKPoint sKPoint)
    {
        Render.MouseLeftButtonUp(sKPoint);
    }

    [RelayCommand]
    private void MouseMove(SKPoint sKPoint)
    {
        Render.MouseMove(sKPoint);
    }

    [RelayCommand]
    private void MouseWheel(SKPoint sKPoint)
    {
        Render.MouseWheel(sKPoint);
    }

    [RelayCommand]
    private async Task Dfs(CancellationToken token)
    {
        await Render.DfsAsync(token);
        Response = string.Empty;

        var sb = new StringBuilder();
        var pre = Render.GetPre();
        sb.Append("Pre: ");
        foreach (var item in pre)
        {
            sb.Append($"{item} ");
        }

        sb.Append(Environment.NewLine);

        var post = Render.GetPost();
        sb.Append("Post: ");
        foreach (var item in post)
        {
            sb.Append($"{item} ");
        }

        sb.Append(Environment.NewLine);

        sb.Append($"CcCount: {Render.GetCcCount()}");

        Response = sb.ToString();
    }

    [RelayCommand]
    private async Task Bfs(CancellationToken token)
    {
        await Render.BfsAsync(token);
        Response = string.Empty;

        var sb = new StringBuilder();
        var order = Render.GetBfsOrder();
        sb.Append("Order: ");
        foreach (var item in order)
        {
            sb.Append($"{item} ");
        }

        Response = sb.ToString();
    }

    [RelayCommand]
    public void Cancel()
    {
        if (DfsCommand.IsRunning)
        {
            DfsCommand.Cancel();
        }

        if (BfsCommand.IsRunning)
        {
            BfsCommand.Cancel();
        }
    }

    [RelayCommand]
    private async void Ssp()
    {
        await Render.SingleSourcePathAsync();
    }

    [RelayCommand]
    private void Reset()
    {
        Render.Reset();
    }

    [RelayCommand]
    private void Load()
    {
        InitRenderData(Render);
        Render.Load();
    }

    private void InitRawData()
    {
        Height = 625;
        Width = 940;
        Delay = 1000;

        Input = """
12 16
0 1
0 2
1 3
2 3
3 5
4 5
4 6
4 7
5 6
6 8
8 9
8 10
8 11
9 10
9 11
10 11
""";
    }

    private void InitDependencyData()
    {
        var types = GetRenderTypes();
        Algorithms = new ObservableCollection<string>(types);
        SelectAlgorithmItem = types.First();

        Render = GetKeyedService<IGraphRender>(SelectAlgorithmItem);
    }

    private void InitRenderData(IGraphRender render)
    {
        render.Width = Width;
        render.Height = Height;
        render.Delay = Delay;
        render.GraphString = Input;
    }

    private T GetKeyedService<T>(string name)
    {
        return _serviceProvider.GetKeyedService<T>(name)
               ?? throw new InvalidOperationException($"Can not find {name} service.");
    }

    private List<string> GetRenderTypes()
    {
        var result = new List<string>();
        var types = Assembly.GetExecutingAssembly()
            .GetTypes()
            .Where(x => typeof(IGraphRender).IsAssignableFrom(x)
                        && x.IsClass
                        && !x.IsAbstract);

        foreach (var item in types)
        {
            result.Add(item.Name);
        }

        return result;
    }
}
