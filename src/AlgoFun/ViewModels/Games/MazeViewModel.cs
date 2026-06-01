using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using AlgoFun.Games.Maze.Algorithms;
using AlgoFun.Games.Maze.Datas;
using AlgoFun.Helpers;
using AlgoFun.Infrastructures.Exceptions;
using AlgoFun.Models.Graph;
using Microsoft.Extensions.DependencyInjection;
using SkiaSharp;
using System.Collections.ObjectModel;
using System.ComponentModel.DataAnnotations;
using System.Reflection;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels.Games;

public partial class MazeViewModel : ObservableValidator, ITransientDependency
{
    private MazeData _mazeData = null!;
    private readonly int[,] _distance = { { -1, 0 }, { 0, 1 }, { 1, 0 }, { 0, -1 } };
    private readonly IServiceProvider _serviceProvider;
    private readonly Random _random = Random.Shared;

    public MazeViewModel(IServiceProvider serviceProvider)
    {
        _serviceProvider = serviceProvider;
        var types = GetQueueTypes();
        Algorithms = new(types);
        SelectAlgorithmItem = nameof(RandomListQueue);
        Shapes = new(Enum.GetNames<MazeShape>());
        SelectShapeItem = nameof(MazeShape.Rectangle);

        Count = 101;
        BlockSide = 6;
        Delay = 5;

        GenerateMaze();
    }

    [ObservableProperty]
    private ImageSource? _imageSource;

    [ObservableProperty]
    [Range(0, int.MaxValue)]
    private int _delay;

    [ObservableProperty]
    [Range(1, int.MaxValue)]
    private int _blockSide;

    [ObservableProperty]
    [Range(1, int.MaxValue)]
    private int _count;

    [NotifyCanExecuteChangedFor(nameof(ResolveCommand))]
    [ObservableProperty]
    private bool _isInited;

    [ObservableProperty]
    private int _width;

    [ObservableProperty]
    private int _height;

    [ObservableProperty]
    private ObservableCollection<string> _algorithms = [];

    [ObservableProperty]
    private string _selectAlgorithmItem = string.Empty;

    [ObservableProperty]
    private ObservableCollection<string> _shapes = [];

    [ObservableProperty]
    private string _selectShapeItem = string.Empty;

    partial void OnSelectAlgorithmItemChanged(string? oldValue, string newValue)
    {
        if (string.CompareOrdinal(oldValue, newValue) != 0 && _mazeData != null)
        {
            GenerateMaze();
        }
    }

    partial void OnCountChanged(int oldValue, int newValue)
    {
        if (newValue <= 0) newValue = 5;
        if (oldValue != newValue && newValue > 0 && _mazeData != null)
        {
            GenerateMaze();
        }
    }

    partial void OnBlockSideChanged(int oldValue, int newValue)
    {
        if (newValue <= 0) newValue = 1;
        if (oldValue != newValue && newValue > 0 && _mazeData != null)
        {
            GenerateMaze();
        }
    }

    partial void OnSelectShapeItemChanged(string? oldValue, string newValue)
    {
        if (string.CompareOrdinal(oldValue, newValue) != 0 && _mazeData != null)
        {
            GenerateMaze();
        }
    }

    [RelayCommand]
    private async Task Generate()
    {
        await RunAsync();
    }

    [RelayCommand(CanExecute = nameof(CanMazeResolve))]
    private async Task Resolve()
    {
        await ResolveMazeAsync();
    }

    private bool CanMazeResolve() => _mazeData != null && IsInited;

    private async Task RunAsync()
    {
        GenerateMaze();

        var startCell = _mazeData.PrepareEntranceAndExit(_random);
        var queue = GetKeyedNextQueueService(SelectAlgorithmItem);

        queue.Add(startCell);
        _mazeData.Visited[startCell.X, startCell.Y] = true;
        _mazeData.OpenMist(startCell.X, startCell.Y);
        var directionOrder = new[] { 0, 1, 2, 3 };
        while (!queue.IsEmpty())
        {
            var currentPoint = queue.Remove();
            ShuffleDirections(directionOrder);
            foreach (var i in directionOrder)
            {
                var newX = currentPoint.X + _distance[i, 0] * 2;
                var newY = currentPoint.Y + _distance[i, 1] * 2;
                var wallX = currentPoint.X + _distance[i, 0];
                var wallY = currentPoint.Y + _distance[i, 1];
                if (_mazeData.IsRoom(newX, newY)
                    && !_mazeData.Visited[newX, newY]
                    && _mazeData.Maze[newX, newY] == MazeData.ROAD
                    && _mazeData.IsInShape(wallX, wallY))
                {
                    queue.Add(new System.Drawing.Point(newX, newY));
                    _mazeData.Visited[newX, newY] = true;
                    _mazeData.OpenMist(newX, newY);
                    await SetRoadDataAsync(wallX, wallY);
                }
            }
        }

        _mazeData.EnsureExitReachable(_random);
        _mazeData.OpenMist(_mazeData.GetEntranceX(), _mazeData.GetEntranceY());
        _mazeData.OpenMist(_mazeData.GetExitX(), _mazeData.GetExitY());
        Render();

        IsInited = true;
    }

    private async Task ResolveMazeAsync()
    {
        for (var i = 0; i < _mazeData.GetN(); i++)
        {
            for (var j = 0; j < _mazeData.GetM(); j++)
            {
                _mazeData.Visited[i, j] = false;
                _mazeData.Path[i, j] = false;
            }
        }

        await GoAsync(_mazeData.GetEntranceX(), _mazeData.GetEntranceY());
    }

    private async Task<bool> GoAsync(int x, int y)
    {
        if (!_mazeData.IsPassable(x, y)) return false;
        _mazeData.Visited[x, y] = true;
        await SetPathDataAsync(x, y, true);
        if (x == _mazeData.GetExitX() && y == _mazeData.GetExitY())
        {
            return true;
        }

        for (var i = 0; i < 4; i++)
        {
            var newX = x + _distance[i, 0];
            var newY = y + _distance[i, 1];
            if (_mazeData.IsPassable(newX, newY) && !_mazeData.Visited[newX, newY])
            {
                var canGo = await GoAsync(newX, newY);
                if (canGo) return true;
            }
        }

        await SetPathDataAsync(x, y, false);
        return false;
    }

    private async Task SetRoadDataAsync(int x, int y)
    {
        if (_mazeData.InArea(x, y))
        {
            _mazeData.Maze[x, y] = MazeData.ROAD;
        }

        Render();
        await Task.Delay(Delay);
    }

    private async Task SetPathDataAsync(int x, int y, bool isPath)
    {
        if (_mazeData.InBounds(x, y))
        {
            _mazeData.Path[x, y] = isPath;
        }

        Render();
        await Task.Delay(Delay);
    }

    private void Render()
    {
        var writeableBitmap = new WriteableBitmap(Width, Height, 96, 96, PixelFormats.Bgra32, null);
        var width = (int)writeableBitmap.Width;
        var height = (int)writeableBitmap.Height;

        writeableBitmap.Lock();
        var imageInfo = new SKImageInfo
        {
            Width = width,
            Height = height,
            AlphaType = SKAlphaType.Opaque,
            ColorType = SKColorType.Bgra8888,
            ColorSpace = SKColorSpace.CreateSrgb()
        };

        using var surface = SKSurface.Create(imageInfo, writeableBitmap.BackBuffer, width * 4);
        var canvas = surface.Canvas;
        for (var i = 0; i < _mazeData.GetN(); i++)
        {
            for (var j = 0; j < _mazeData.GetM(); j++)
            {
                var rect = new NextRectangle
                {
                    X = j * BlockSide,
                    Y = i * BlockSide,
                    Height = BlockSide,
                    Width = BlockSide,
                };

                if (!_mazeData.InShape[i, j])
                {
                    rect.SKColor = SKColors.Black;
                }
                else if (_mazeData.InMist[i, j])
                {
                    rect.SKColor = SKColors.Black;
                }
                else if (_mazeData.Maze[i, j] == MazeData.WALL)
                {
                    rect.SKColor = SKColors.LightBlue;
                }
                else
                {
                    rect.SKColor = SKColors.White;
                }

                if (_mazeData.Path[i, j])
                {
                    rect.SKColor = SKColors.Red;
                }

                VisualizationHelper.FillRect(canvas, rect);
            }
        }

        writeableBitmap.AddDirtyRect(new Int32Rect(0, 0, width, height));
        writeableBitmap.Unlock();

        ImageSource = writeableBitmap;
    }

    private static List<string> GetQueueTypes()
    {
        return Assembly.GetExecutingAssembly()
            .GetTypes()
            .Where(x => typeof(INextQueue).IsAssignableFrom(x) && x is { IsClass: true, IsAbstract: false })
            .Select(x => x.Name)
            .ToList();
    }

    private INextQueue GetKeyedNextQueueService(string name)
    {
        return _serviceProvider.GetKeyedService<INextQueue>(name)
               ?? throw new BusinessException($"Can not find {name} service.");
    }

    private void GenerateMaze()
    {
        Width = Height = BlockSide * Count;
        var shape = Enum.Parse<MazeShape>(SelectShapeItem);
        _mazeData = new MazeData(Count, Count, shape);
        Render();
        IsInited = false;
    }

    private void ShuffleDirections(int[] directions)
    {
        for (var i = directions.Length - 1; i > 0; i--)
        {
            var j = _random.Next(i + 1);
            (directions[i], directions[j]) = (directions[j], directions[i]);
        }
    }
}
