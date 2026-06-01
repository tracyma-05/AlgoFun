using AlgoFun.Games.Puzzle.Core;
using CommunityToolkit.Mvvm.ComponentModel;
using System.Collections.ObjectModel;

namespace AlgoFun.Games.Puzzle.Models;

public partial class Desk : ObservableObject
{
    [ObservableProperty]
    private ObservableCollection<DeskModel> _deskItems = [];

    [ObservableProperty]
    private int _index;

    public FigurePlus[] AllKinds { get; set; } = [];

    public int KindIndex { get; set; }
}
