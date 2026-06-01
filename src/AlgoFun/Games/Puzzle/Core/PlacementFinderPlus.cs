using AlgoFun.Games.Puzzle.Helpers;
using AlgoFun.Games.Puzzle.Models;
using Serilog;

namespace AlgoFun.Games.Puzzle.Core;

public static unsafe class PlacementFinderPlus
{
    public static Task<List<ulong[]>> FindAllAsync(DateTime dateTime, PuzzleType puzzleType, int count = -1) =>
        Task.Run(() => FindAll(dateTime, puzzleType, count));

    public static Task<List<ulong[]>> FindScheduleAllAsync(ulong desk, FigurePlus[] bundles, int count = -1) =>
        Task.Run(() => FindScheduleAll(desk, bundles, count));

    public static unsafe List<ulong[]> FindScheduleAll(ulong desk, FigurePlus[] bundles, int count = -1)
    {
        var allFigurePlacements = new ulong*[bundles.Length];
        var allFigurePlacementsCounts = new int[bundles.Length];
        var result = new List<ulong[]>();
        var currentPlacements = new ulong[bundles.Length];

        for (var index = 0; index < bundles.Length; index++)
        {
            var figureKindsPlacements = DeskPlus.GetFigureKindsPlacements(desk, bundles[index], out var figurePlacementsCount);
#pragma warning disable CA2014
            var figurePlacements = stackalloc ulong[figurePlacementsCount];
#pragma warning restore CA2014
            Copy(figureKindsPlacements, figurePlacements);

            allFigurePlacements[index] = figurePlacements;
            allFigurePlacementsCounts[index] = figurePlacementsCount;
        }

        RecursivePlacement(result, desk, allFigurePlacements, allFigurePlacementsCounts, 0, currentPlacements, count);
        return result;
    }

    public static unsafe List<ulong[]> FindAll(DateTime dateTime, PuzzleType puzzleType, int count = -1)
    {
        var desk = DeskPlus.CreateDesk(dateTime.GetDateMarkedPoints(puzzleType), puzzleType);
        var bundles = FigurePlus.GetBundles(puzzleType);
        var allFigurePlacements = new ulong*[bundles.Length];
        var allFigurePlacementsCounts = new int[bundles.Length];
        var result = new List<ulong[]>();
        var currentPlacements = new ulong[bundles.Length];

        for (var index = 0; index < bundles.Length; index++)
        {
            var figureKindsPlacements = DeskPlus.GetFigureKindsPlacements(desk, bundles[index], out var figurePlacementsCount);
#pragma warning disable CA2014
            var figurePlacements = stackalloc ulong[figurePlacementsCount];
#pragma warning restore CA2014
            Copy(figureKindsPlacements, figurePlacements);

            allFigurePlacements[index] = figurePlacements;
            allFigurePlacementsCounts[index] = figurePlacementsCount;
        }

        RecursivePlacement(result, desk, allFigurePlacements, allFigurePlacementsCounts, 0, currentPlacements, count);
        return result;
    }

    private static unsafe void RecursivePlacement(
        List<ulong[]> result,
        ulong desk,
        ulong*[] figurePlacements,
        int[] figurePlacementsCounts,
        int depth,
        ulong[] currentPlacements,
        int count = -1)
    {
        if (count != -1 && result.Count == count)
        {
            return;
        }

        if (depth == figurePlacements.Length)
        {
            result.Add((ulong[])currentPlacements.Clone());
            Log.Information("Find one solution, total: {Count}", result.Count);
            return;
        }

        for (var i = 0; i < figurePlacementsCounts[depth]; i++)
        {
            if ((desk & figurePlacements[depth][i]) == 0)
            {
                desk |= figurePlacements[depth][i];
                currentPlacements[depth] = figurePlacements[depth][i];

                RecursivePlacement(result, desk, figurePlacements, figurePlacementsCounts, depth + 1, currentPlacements, count);

                desk &= ~figurePlacements[depth][i];
                currentPlacements[depth] = 0;
            }
        }
    }

    private static unsafe void Copy(List<ulong>[] source, ulong* destination)
    {
        var offset = 0;
        foreach (var figureKindPlacements in source)
        {
            foreach (var placement in figureKindPlacements)
            {
                destination[offset++] = placement;
            }
        }
    }
}
