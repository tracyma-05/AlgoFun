namespace AlgoFun.Games.Puzzle.Models;

public sealed class PlacementUndoEntry(int pieceIndex, ulong placementMask, ulong deskBefore)
{
    public int PieceIndex { get; } = pieceIndex;

    public ulong PlacementMask { get; } = placementMask;

    public ulong DeskBefore { get; } = deskBefore;
}
