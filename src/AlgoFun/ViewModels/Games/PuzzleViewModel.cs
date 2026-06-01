using AlgoFun.Games.Puzzle.Core;
using AlgoFun.Games.Puzzle.Helpers;
using AlgoFun.Games.Puzzle.Models;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using Serilog;
using System.Collections.ObjectModel;
using System.Windows;
using System.Windows.Media;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.ViewModels.Games;

public partial class PuzzleViewModel : ObservableObject, ITransientDependency
{
    private const int DeskSize = 8;
    private ulong? _desk;
    private readonly HashSet<int> _placedIndex = [];
    private readonly Stack<PlacementUndoEntry> _placementUndoStack = new();

    public PuzzleViewModel()
    {
        PuzzleTypes = [.. Enum.GetNames<PuzzleType>()];
        SelectPuzzleTypeItem = PuzzleType.WithWeek.ToString();
        SelectedDate = DateTime.Now;
        InitPuzzleItems();
        InitDesks();
    }

    [ObservableProperty]
    private DateTime? _selectedDate;

    partial void OnSelectedDateChanged(DateTime? oldValue, DateTime? newValue)
    {
        if (newValue.HasValue)
        {
            ClearAll();
        }
    }

    [ObservableProperty]
    private ObservableCollection<string> _puzzleTypes = [];

    [ObservableProperty]
    private string _selectPuzzleTypeItem = string.Empty;

    partial void OnSelectPuzzleTypeItemChanged(string? oldValue, string newValue)
    {
        if (!string.IsNullOrEmpty(newValue))
        {
            ClearAll();
            InitDesks();
        }
    }

    [ObservableProperty]
    private ObservableCollection<DeskModel> _puzzleItems = [];

    [ObservableProperty]
    private ObservableCollection<Desk> _desks = [];

    [ObservableProperty]
    [NotifyCanExecuteChangedFor(nameof(ClearAllCommand))]
    [NotifyCanExecuteChangedFor(nameof(SearchScheduleAllCommand))]
    [NotifyCanExecuteChangedFor(nameof(SearchScheduleOneCommand))]
    private ObservableCollection<Desk> _updateDesks = [];

    [ObservableProperty]
    [NotifyCanExecuteChangedFor(nameof(NextCommand))]
    private List<ulong[]>? _results;

    [ObservableProperty]
    [NotifyCanExecuteChangedFor(nameof(PreCommand))]
    [NotifyCanExecuteChangedFor(nameof(NextCommand))]
    private int _resultIndex;

    [ObservableProperty]
    [NotifyCanExecuteChangedFor(nameof(SearchScheduleOneCommand))]
    [NotifyCanExecuteChangedFor(nameof(SearchScheduleAllCommand))]
    private bool _isSchedule;

    [ObservableProperty]
    private string _statusText = string.Empty;

    [ObservableProperty]
    private IList<DeskModel>? _previewOverlayItems;

    [ObservableProperty]
    private bool _isPlacementPreviewValid;

    [RelayCommand(CanExecute = nameof(CanUndoPlacement))]
    private void UndoLastPlacement()
    {
        if (_placementUndoStack.Count == 0)
        {
            return;
        }

        var entry = _placementUndoStack.Pop();
        _desk = entry.DeskBefore;
        _placedIndex.Remove(entry.PieceIndex);
        RefreshBoardFromDesk();
        UpdateDropDesk();
        UndoLastPlacementCommand.NotifyCanExecuteChanged();
        StatusText = "已撤回上一步放置。";
    }

    [RelayCommand]
    private async Task SearchRandomAll(CancellationToken token)
    {
        var models = await GetFigureModelAsync();
        UpdateDesk(models);
    }

    [RelayCommand]
    private async Task SearchRandomOne(CancellationToken token)
    {
        var models = await GetFigureModelAsync(count: 1);
        UpdateDesk(models);
    }

    [RelayCommand(CanExecute = nameof(CanScheduleExecute))]
    private async Task SearchScheduleAll(CancellationToken token)
    {
        var models = await GetScheduleFigureModelAsync();
        UpdateDesk(models, _desk);
    }

    [RelayCommand(CanExecute = nameof(CanScheduleExecute))]
    private async Task SearchScheduleOne(CancellationToken token)
    {
        var models = await GetScheduleFigureModelAsync(count: 1);
        UpdateDesk(models, _desk);
    }

    [RelayCommand]
    private void ClearAll()
    {
        _desk = null;
        _placedIndex.Clear();
        ClearPlacementUndo();
        ClearPlacementPreview();
        InitPuzzleItems();
        InitDesks();
        StatusText = string.Empty;
    }

    [RelayCommand(CanExecute = nameof(CanPreExecute))]
    private void Pre()
    {
        var models = GetDeskModels(--ResultIndex);
        UpdateDesk(models);
        ResultIndex = Math.Max(ResultIndex, 0);
        SendStatusMessage();
    }

    [RelayCommand(CanExecute = nameof(CanNextExecute))]
    private void Next()
    {
        var models = GetDeskModels(++ResultIndex);
        UpdateDesk(models);
        ResultIndex = Math.Min(ResultIndex, Results?.Count ?? 0);
        SendStatusMessage();
    }

    [RelayCommand]
    private void Rotate(int index)
    {
        var desk = Desks[index];
        var puzzles = CreateDemoDeskModels();
        var kindIndex = (desk.KindIndex + 1) % desk.AllKinds.Length;
        var rows = desk.AllKinds[kindIndex].FigurePoints;
        for (var i = 0; i < rows.Length; i++)
        {
            if (rows[i] == 1)
            {
                PuzzleConstants.ColorMapping.TryGetValue(desk.Index, out var color);
                puzzles[i].Background = color!;
            }
        }

        desk.DeskItems = [.. puzzles];
        desk.KindIndex = kindIndex;
        Desks[index] = desk;
    }

    public void UpdatePlacementPreview(Desk rawDesk, int row, int column)
    {
        if (string.IsNullOrEmpty(SelectPuzzleTypeItem) || !SelectedDate.HasValue)
        {
            ClearPlacementPreview();
            return;
        }

        if (_placedIndex.Contains(rawDesk.Index))
        {
            ClearPlacementPreview();
            return;
        }

        var puzzleType = Enum.Parse<PuzzleType>(SelectPuzzleTypeItem);
        var deskBase = _desk ?? DeskPlus.CreateDesk(SelectedDate.Value, puzzleType);
        var figure = rawDesk.AllKinds[rawDesk.KindIndex];
        var placement = DeskPlus.GetFigurePlacement(deskBase, figure, row, column);

        if (placement == null)
        {
            IsPlacementPreviewValid = false;
            PreviewOverlayItems = BuildPlacementOverlay(rawDesk.Index, row, column, figure, invalid: true);
            return;
        }

        IsPlacementPreviewValid = true;
        PreviewOverlayItems = BuildPlacementOverlay(rawDesk.Index, placement.Value, puzzleType, withLabels: false);
    }

    public void ClearPlacementPreview()
    {
        PreviewOverlayItems = null;
        IsPlacementPreviewValid = false;
    }

    public bool TryCommitDrop(Desk rawDesk, int row, int column)
    {
        ClearPlacementPreview();

        if (_desk == null && _placedIndex.Count == 0)
        {
            InitPuzzleItems();
        }

        if (string.IsNullOrEmpty(SelectPuzzleTypeItem) || !SelectedDate.HasValue)
        {
            return false;
        }

        if (_placedIndex.Contains(rawDesk.Index))
        {
            StatusText = "该拼图块已放置，请换一块。";
            return false;
        }

        var puzzleType = Enum.Parse<PuzzleType>(SelectPuzzleTypeItem);
        _desk ??= DeskPlus.CreateDesk(SelectedDate.Value, puzzleType);
        var deskBefore = _desk.Value;
        var figure = rawDesk.AllKinds[rawDesk.KindIndex];
        var placement = DeskPlus.GetFigurePlacement(_desk.Value, figure, row, column);
        if (placement == null)
        {
            StatusText = "无法放置在此处，请调整位置。";
            return false;
        }

        _placementUndoStack.Push(new PlacementUndoEntry(rawDesk.Index, placement.Value, deskBefore));
        _desk = deskBefore | placement.Value;
        _placedIndex.Add(rawDesk.Index);

        RefreshBoardFromDesk();
        UpdateDropDesk();
        UndoLastPlacementCommand.NotifyCanExecuteChanged();
        StatusText = "已放置拼图块。";
        return true;
    }

    private void RefreshBoardFromDesk()
    {
        if (!SelectedDate.HasValue || string.IsNullOrEmpty(SelectPuzzleTypeItem))
        {
            return;
        }

        var puzzleType = Enum.Parse<PuzzleType>(SelectPuzzleTypeItem);
        var baseItems = GetPuzzleItems(DeskPlus.CreateDesk(SelectedDate.Value, puzzleType));
        if (baseItems == null)
        {
            return;
        }

        var items = baseItems.ToArray();
        foreach (var entry in _placementUndoStack.Reverse())
        {
            ApplyPieceColorsToBoard(items, entry.PieceIndex, entry.PlacementMask, puzzleType);
        }

        PuzzleItems = [.. items];
        InitDesks();
    }

    private static void ApplyPieceColorsToBoard(DeskModel[] items, int pieceIndex, ulong placementMask, PuzzleType puzzleType)
    {
        PuzzleConstants.ColorMapping.TryGetValue(pieceIndex, out var color);
        var keyDic = puzzleType == PuzzleType.WithWeek ? PuzzleConstants.ItemWithWeek : PuzzleConstants.ItemWithOutWeek;
        var bin = placementMask.ToString("b").PadLeft(64, '0');

        for (var i = 0; i < bin.Length; i++)
        {
            if (bin[i] != '1')
            {
                continue;
            }

            var row = 7 - i / 8;
            var column = 7 - i % 8;
            var index = column + row * DeskSize;
            items[index].Background = color ?? Brushes.Gray;

            var label = keyDic.GetValueOrDefault($"{row}-{column}");
            if (!string.IsNullOrEmpty(label))
            {
                items[index].Content = label;
            }
        }
    }

    private void ClearPlacementUndo()
    {
        _placementUndoStack.Clear();
        UndoLastPlacementCommand.NotifyCanExecuteChanged();
    }

    private bool CanUndoPlacement() => _placementUndoStack.Count > 0;

    private List<DeskModel> BuildPlacementOverlay(int pieceIndex, ulong placementMask, PuzzleType puzzleType, bool withLabels)
    {
        var models = new List<DeskModel>();
        var bin = placementMask.ToString("b").PadLeft(64, '0');
        var keyDic = puzzleType == PuzzleType.WithWeek ? PuzzleConstants.ItemWithWeek : PuzzleConstants.ItemWithOutWeek;
        PuzzleConstants.ColorMapping.TryGetValue(pieceIndex, out var color);

        for (var i = 0; i < bin.Length; i++)
        {
            if (bin[i] != '1')
            {
                continue;
            }

            var itemRow = 7 - i / 8;
            var itemColumn = 7 - i % 8;
            models.Add(new DeskModel
            {
                RowNumber = itemRow,
                ColumnNumber = itemColumn,
                Background = color ?? Brushes.Gray,
                Content = withLabels ? keyDic.GetValueOrDefault($"{itemRow}-{itemColumn}") : null
            });
        }

        return models;
    }

    private List<DeskModel> BuildPlacementOverlay(int pieceIndex, int row, int column, FigurePlus figure, bool invalid)
    {
        var models = new List<DeskModel>();
        PuzzleConstants.ColorMapping.TryGetValue(pieceIndex, out var color);
        var brush = invalid
            ? Brushes.IndianRed
            : color ?? Brushes.Gray;

        var rows = figure.Height;
        var cols = figure.Width;
        for (var r = 0; r < rows; r++)
        {
            for (var c = 0; c < cols; c++)
            {
                if (!figure.IsMarked(r, c))
                {
                    continue;
                }

                models.Add(new DeskModel
                {
                    RowNumber = row + r,
                    ColumnNumber = column + c,
                    Background = brush
                });
            }
        }

        return models;
    }

    private void InitPuzzleItems()
    {
        ResultIndex = 0;
        Results = null;
        var data = GetPuzzleItems();
        if (data != null)
        {
            PuzzleItems = [.. data];
        }
    }

    private DeskModel[]? GetPuzzleItems(ulong? desk = null)
    {
        if (string.IsNullOrEmpty(SelectPuzzleTypeItem) || !SelectedDate.HasValue)
        {
            return null;
        }

        var puzzleType = Enum.Parse<PuzzleType>(SelectPuzzleTypeItem);
        var markedPoints = SelectedDate.Value.GetDateMarkedPoints(puzzleType);
        desk ??= DeskPlus.CreateDesk(markedPoints, puzzleType);

        var deskBinary = desk.Value.ToString("b").PadLeft(64, '0');
        var result = new List<DeskModel>();
        var keyDic = puzzleType == PuzzleType.WithWeek ? PuzzleConstants.ItemWithWeek : PuzzleConstants.ItemWithOutWeek;

        for (var i = deskBinary.Length - 1; i >= 0; i--)
        {
            var item = deskBinary[i];
            var row = 7 - i / 8;
            var column = 7 - i % 8;
            var currentPoint = new DeskPoint(row, column);
            result.Add(new DeskModel
            {
                RowNumber = row,
                ColumnNumber = column,
                Background = InitDeskBackground(item.ToString(), currentPoint, markedPoints),
                Content = keyDic.GetValueOrDefault($"{row}-{column}")
            });
        }

        return result.ToArray();
    }

    private static Brush InitDeskBackground(string val, DeskPoint currentPoint, IEnumerable<DeskPoint> markedPoints)
    {
        if (val == "0")
        {
            return Brushes.Transparent;
        }

        return markedPoints.Any(item => currentPoint.Row == item.Row && currentPoint.Column == item.Column + 1)
            ? Brushes.LightGray
            : Brushes.Gray;
    }

    private async Task<List<DeskModel>?> GetFigureModelAsync(int count = -1, int resultIndex = 0)
    {
        if (!SelectedDate.HasValue)
        {
            return null;
        }

        var puzzleType = Enum.Parse<PuzzleType>(SelectPuzzleTypeItem);
        var resultPlus = await PlacementFinderPlus.FindAllAsync(SelectedDate.Value, puzzleType, count);
        if (resultPlus.Count == 0)
        {
            return null;
        }

        Results = resultPlus;
        ResultIndex = 0;
        return BuildSolutionModels(Results[resultIndex], PuzzleConstants.ColorMapping);
    }

    private async Task<List<DeskModel>?> GetScheduleFigureModelAsync(int count = -1, int resultIndex = 0)
    {
        if (_desk == null)
        {
            return null;
        }

        var puzzleType = Enum.Parse<PuzzleType>(SelectPuzzleTypeItem);
        var bundles = new List<FigurePlus>();
        var colorMapping = new Dictionary<int, Brush>();
        var bundleIndex = 0;
        var colorIndex = 0;
        foreach (var item in FigurePlus.GetBundles(puzzleType))
        {
            if (!_placedIndex.Contains(bundleIndex))
            {
                bundles.Add(item);
                PuzzleConstants.ColorMapping.TryGetValue(bundleIndex, out var color);
                colorMapping.Add(colorIndex, color!);
                colorIndex++;
            }

            bundleIndex++;
        }

        var resultPlus = await PlacementFinderPlus.FindScheduleAllAsync(_desk.Value, bundles.ToArray(), count);
        if (resultPlus.Count == 0)
        {
            return null;
        }

        Results = resultPlus;
        ResultIndex = 0;
        return BuildSolutionModels(Results[resultIndex], colorMapping);
    }

    private static List<DeskModel> BuildSolutionModels(ulong[] solution, IReadOnlyDictionary<int, Brush> colorMapping)
    {
        var models = new List<DeskModel>();
        var index = 0;
        foreach (var placement in solution)
        {
            var bin = placement.ToString("b").PadLeft(64, '0');
            for (var i = 0; i < bin.Length; i++)
            {
                if (bin[i].ToString() == "1")
                {
                    var row = 7 - i / 8;
                    var column = 7 - i % 8;
                    colorMapping.TryGetValue(index, out var color);
                    models.Add(new DeskModel
                    {
                        RowNumber = row,
                        ColumnNumber = column,
                        Background = color!
                    });
                }
            }

            index++;
        }

        return models;
    }

    private IEnumerable<DeskModel> GetDeskModels(int currentIndex)
    {
        if (Results == null || currentIndex < 0 || currentIndex >= Results.Count)
        {
            return [];
        }

        var puzzleType = Enum.Parse<PuzzleType>(SelectPuzzleTypeItem);
        var current = Results[currentIndex];
        Dictionary<int, Brush> colorMapping;
        if (IsSchedule && _desk != null && _placedIndex.Count > 0)
        {
            colorMapping = [];
            var bundleIndex = 0;
            var colorIndex = 0;
            foreach (var item in FigurePlus.GetBundles(puzzleType))
            {
                _ = item;
                if (!_placedIndex.Contains(bundleIndex))
                {
                    PuzzleConstants.ColorMapping.TryGetValue(bundleIndex, out var color);
                    colorMapping.Add(colorIndex, color!);
                    colorIndex++;
                }

                bundleIndex++;
            }
        }
        else
        {
            colorMapping = PuzzleConstants.ColorMapping.ToDictionary();
        }

        return BuildSolutionModels(current, colorMapping);
    }

    private void UpdateDesk(IEnumerable<DeskModel>? models, ulong? desk = null)
    {
        if (models == null || !models.Any())
        {
            StatusText = "没有找到可行方案。";
            MessageBox.Show(StatusText, "Puzzle", MessageBoxButton.OK, MessageBoxImage.Information);
            return;
        }

        ClearPlacementUndo();
        ClearPlacementPreview();

        var puzzleItems = PuzzleItems.Select(x => x).ToArray();
        foreach (var item in models)
        {
            var modelIndex = item.ColumnNumber + item.RowNumber * DeskSize;
            puzzleItems[modelIndex].Background = item.Background;
        }

        PuzzleItems = [.. puzzleItems];
        InitDesks();
        SendStatusMessage();
    }

    private void InitDesks()
    {
        var puzzleType = Enum.Parse<PuzzleType>(SelectPuzzleTypeItem);
        var deskBundles = FigurePlus.GetBundles(puzzleType);
        var result = new List<Desk>();
        var colorIndex = 0;
        var itemIndex = 0;
        foreach (var item in deskBundles)
        {
            var puzzles = new DeskModel[16];
            for (var i = 0; i < 16; i++)
            {
                puzzles[i] = new DeskModel { Background = Brushes.Transparent };
            }

            var desk = new Desk
            {
                DeskItems = [.. puzzles],
                Index = itemIndex++,
                AllKinds = item.GetKinds().ToArray()
            };

            var rows = desk.AllKinds[0].FigurePoints;
            for (var i = 0; i < rows.Length; i++)
            {
                if (rows[i] == 1)
                {
                    PuzzleConstants.ColorMapping.TryGetValue(colorIndex, out var color);
                    puzzles[i].Background = color!;
                }
            }

            result.Add(desk);
            colorIndex++;
        }

        Desks = new ObservableCollection<Desk>(result);
        UpdateDesks = new ObservableCollection<Desk>(result);
    }

    private void UpdateDropDesk()
    {
        var result = new List<Desk>();
        for (var i = 0; i < Desks.Count; i++)
        {
            if (!_placedIndex.Contains(i))
            {
                result.Add(Desks[i]);
            }
        }

        UpdateDesks = new ObservableCollection<Desk>(result);
    }

    private bool CanPreExecute() => ResultIndex >= 1;

    private bool CanNextExecute() =>
        Results != null && ResultIndex < Results.Count - 1 && ResultIndex >= 0 && Results.Count >= 2;

    private bool CanScheduleExecute() => IsSchedule && _desk != null && _placedIndex.Count > 0;

    private void SendStatusMessage()
    {
        StatusText = $"{SelectedDate:yyyy-MM-dd} 共 {Results?.Count ?? 0} 种方案，当前第 {ResultIndex + 1} 种";
        Log.Information("{Status}", StatusText);
    }

    private static DeskModel[] CreateDemoDeskModels() =>
        Enumerable.Range(0, 16).Select(_ => new DeskModel { Background = Brushes.Transparent }).ToArray();
}
