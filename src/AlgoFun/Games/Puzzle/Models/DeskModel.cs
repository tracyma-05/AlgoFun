using CommunityToolkit.Mvvm.ComponentModel;
using System.Windows.Media;

namespace AlgoFun.Games.Puzzle.Models;

public partial class DeskModel : ObservableObject
{
    public int RowNumber { get; set; }

    public int ColumnNumber { get; set; }

    [ObservableProperty]
    private Brush _background = Brushes.Transparent;

    [ObservableProperty]
    private string? _content;
}
