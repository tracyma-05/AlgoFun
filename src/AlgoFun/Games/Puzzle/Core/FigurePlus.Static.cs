using AlgoFun.Games.Puzzle.Models;

namespace AlgoFun.Games.Puzzle.Core;

public partial class FigurePlus
{
    public static FigurePlus[] GetBundles(PuzzleType puzzleType) =>
        puzzleType switch
        {
            PuzzleType.WithOutWeek => WithOutWeekBundle,
            PuzzleType.WithWeek => WithWeekBundle,
            _ => throw new ArgumentOutOfRangeException(nameof(puzzleType))
        };

    private static readonly FigurePlus[] WithWeekBundle =
    [
        new FigurePlus(1, 1, 1, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0),
        new FigurePlus(1, 1, 1, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        new FigurePlus(0, 1, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0),
        new FigurePlus(1, 1, 1, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0),
        new FigurePlus(0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        new FigurePlus(1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        new FigurePlus(1, 1, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        new FigurePlus(0, 1, 1, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        new FigurePlus(1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0, 1, 0, 0, 0),
        new FigurePlus(1, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0)
    ];

    private static readonly FigurePlus[] WithOutWeekBundle =
    [
        new FigurePlus(1, 1, 1, 0, 1, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0),
        new FigurePlus(1, 1, 1, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        new FigurePlus(0, 1, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0),
        new FigurePlus(1, 1, 1, 1, 0, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        new FigurePlus(0, 0, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        new FigurePlus(1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        new FigurePlus(1, 1, 0, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0),
        new FigurePlus(1, 1, 1, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0)
    ];
}
