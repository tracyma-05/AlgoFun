using AlgoFun.Games.Puzzle.Helpers;
using AlgoFun.Games.Puzzle.Models;
using System.Text;

namespace AlgoFun.Games.Puzzle.Core;

/// <summary>
/// Board on which the pieces are placed
/// </summary>
public static class DeskPlus
{
    public const int Size = 8;

    /// <summary>
    /// 00011111 ... seed board with week row
    /// </summary>
    private static readonly ulong SeedWithWeek = 2234067993975947649UL;

    /// <summary>
    /// 11111111 ... seed board without week row
    /// </summary>
    private static readonly ulong SeedWithOutWeek = 18442523052882362753UL;

    public static ulong CreateDesk(DateTime dateTime, PuzzleType puzzleType)
    {
        var markedPoints = dateTime.GetDateMarkedPoints(puzzleType);
        return CreateDesk(markedPoints, puzzleType);
    }

    public static ulong CreateDesk(IEnumerable<DeskPoint> markedPoints, PuzzleType puzzle)
    {
        var result = puzzle == PuzzleType.WithWeek ? SeedWithWeek : SeedWithOutWeek;
        if (!markedPoints.Any())
        {
            return result;
        }

        const ulong raw = 1;
        foreach (var item in markedPoints)
        {
            result |= raw << item.Row * Size + item.Column + Size - 7;
        }

        return result;
    }

    public static List<ulong>[] GetFigureKindsPlacements(ulong desk, FigurePlus figure, out int allPlacementsCount)
    {
        var figureKinds = figure.GetKinds();
        var figureKindsPlacements = new List<ulong>[figureKinds.Count];
        allPlacementsCount = 0;
        for (var i = 0; i < figureKinds.Count; i++)
        {
            var placements = GetFigurePlacements(desk, figureKinds[i]);
            allPlacementsCount += placements.Count;
            figureKindsPlacements[i] = placements;
        }

        return figureKindsPlacements;
    }

    public static List<ulong> GetFigurePlacements(ulong desk, FigurePlus figure)
    {
        var rows = Size + 1 - figure.Height;
        var columns = Size + 1 - figure.Width;

        var placements = new List<ulong>(rows * columns);
        for (var row = 0; row < rows; row++)
        {
            for (var column = 0; column < columns; column++)
            {
                var figureMask = figure.GetMask(row, column);
                if ((desk & figureMask) == 0)
                {
                    placements.Add(figureMask);
                }
            }
        }

        return placements;
    }

    public static ulong? GetFigurePlacement(ulong desk, FigurePlus figure, int row, int column)
    {
        var figureMask = figure.GetMask(row, column);
        return (desk & figureMask) == 0 ? figureMask : null;
    }

    public static bool CanPlaceFigure(ulong desk, FigurePlus figure, int row, int column) =>
        (desk & figure.GetMask(row, column)) == 0;

    public static ulong PlaceFigure(ulong desk, FigurePlus figure, int row, int column) =>
        desk | figure.GetMask(row, column);

    public static string ToString(ulong[] placements)
    {
        var board = new char[Size * Size];
        for (var i = 0; i < board.Length; i++)
        {
            board[i] = ' ';
        }

        for (var i = 0; i < placements.Length; i++)
        {
            var figureTemplate = (char)('A' + i);
            var placementBitmask = placements[i];

            for (var j = 0; j < Size * Size; j++)
            {
                var mask = 1UL << j;
                if ((placementBitmask & mask) == mask)
                {
                    board[j] = figureTemplate;
                }
            }
        }

        var builder = new StringBuilder();
        for (var i = 0; i <= Size; i++)
        {
            for (var j = 0; j <= Size; j++)
            {
                builder.Append(GetCornerChar(board, i, j));
            }

            builder.AppendLine();
        }

        return builder.ToString();
    }

    private static string GetCornerChar(char[] board, int row, int column)
    {
        const char absent = ' ';

        var topLeft = row == 0 || column == 0 ? absent : board[(row - 1) * Size + column - 1];
        var topRight = row == 0 || column == Size ? absent : board[(row - 1) * Size + column];
        var bottomLeft = row == Size || column == 0 ? absent : board[row * Size + column - 1];
        var bottomRight = row == Size || column == Size ? absent : board[row * Size + column];

        if (topLeft == topRight)
        {
            if (bottomLeft == bottomRight)
            {
                return topLeft == bottomLeft ? "  " : "──";
            }

            if (topLeft == bottomLeft)
            {
                return "┌─";
            }

            return topRight == bottomRight ? "┐ " : "┬─";
        }

        if (bottomLeft == bottomRight)
        {
            if (topLeft == bottomLeft)
            {
                return "└─";
            }

            return topRight == bottomRight ? "┘ " : "┴─";
        }

        if (topLeft == bottomLeft)
        {
            return topRight == bottomRight ? "│ " : "├─";
        }

        return topRight == bottomRight ? "┤ " : "┼─";
    }
}
