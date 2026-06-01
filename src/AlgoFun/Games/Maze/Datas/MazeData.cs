using AlgoFun.Infrastructures.Exceptions;
using System.Drawing;

namespace AlgoFun.Games.Maze.Datas;

public class MazeData
{
    public const char ROAD = ' ';
    public const char WALL = '#';

    private static readonly int[,] Directions = { { -1, 0 }, { 0, 1 }, { 1, 0 }, { 0, -1 } };

    private readonly int _n, _m;
    public char[,] Maze { get; set; }
    public bool[,] Visited { get; set; }
    public bool[,] InMist { get; set; }
    public bool[,] Path { get; set; }
    public bool[,] InShape { get; set; }

    private int _entranceX, _entranceY;
    private int _exitX, _exitY;
    private Point _exitRoom;

    public MazeData(int n, int m, MazeShape shape = MazeShape.Rectangle)
    {
        if (n % 2 == 0 || m % 2 == 0)
        {
            throw new BusinessException("Our Maze Generalization Algorithm requires the width and height of the maze are odd numbers.");
        }

        _n = n;
        _m = m;
        InShape = MazeShapeMask.Create(n, m, shape);

        Maze = new char[_n, _m];
        Visited = new bool[_n, _m];
        InMist = new bool[_n, _m];
        Path = new bool[_n, _m];

        for (var i = 0; i < _n; i++)
        {
            for (var j = 0; j < _m; j++)
            {
                if (!InShape[i, j])
                {
                    Maze[i, j] = WALL;
                }
                else if (i % 2 == 1 && j % 2 == 1)
                {
                    Maze[i, j] = ROAD;
                }
                else
                {
                    Maze[i, j] = WALL;
                }

                Visited[i, j] = false;
                InMist[i, j] = true;
                Path[i, j] = false;
            }
        }
    }

    /// <summary>
    /// Places entrance/exit on the shape boundary and returns the interior room used as the maze seed.
    /// </summary>
    public Point PrepareEntranceAndExit(Random random)
    {
        ResetEntranceAndExit();
        var boundaryRooms = GetBoundaryRooms();
        if (boundaryRooms.Count < 2)
        {
            ApplyFallbackEntranceAndExit();
            return GetEntranceRoom();
        }

        var entranceRoom = boundaryRooms[random.Next(boundaryRooms.Count)];
        boundaryRooms.Remove(entranceRoom);

        Point exitRoom;
        if (boundaryRooms.Count == 1)
        {
            exitRoom = boundaryRooms[0];
        }
        else
        {
            var farthest = boundaryRooms
                .OrderByDescending(r => DistanceSquared(r, entranceRoom))
                .Take(Math.Max(1, boundaryRooms.Count / 4))
                .ToList();
            exitRoom = farthest[random.Next(farthest.Count)];
        }

        OpenBoundary(entranceRoom.X, entranceRoom.Y, random, isEntrance: true);
        OpenBoundary(exitRoom.X, exitRoom.Y, random, isEntrance: false);
        _exitRoom = exitRoom;
        return entranceRoom;
    }

    /// <summary>
    /// Reopens exit on a carved boundary room when the original exit lies in an unreachable region.
    /// </summary>
    public void EnsureExitReachable(Random random)
    {
        if (IsRoomVisited(_exitRoom))
        {
            return;
        }

        var reachableBoundary = GetBoundaryRooms()
            .Where(IsRoomVisited)
            .OrderByDescending(r => DistanceSquared(r, new Point(_entranceX, _entranceY)))
            .ToList();

        if (reachableBoundary.Count == 0)
        {
            return;
        }

        CloseExit();
        var exitRoom = reachableBoundary[random.Next(Math.Min(3, reachableBoundary.Count))];
        OpenBoundary(exitRoom.X, exitRoom.Y, random, isEntrance: false);
        _exitRoom = exitRoom;
    }

    public bool InBounds(int x, int y) => x >= 0 && x < _n && y >= 0 && y < _m;

    public bool IsInShape(int x, int y) => InBounds(x, y) && InShape[x, y];

    public bool InArea(int x, int y) => IsInShape(x, y);

    public bool IsPassable(int x, int y) => InBounds(x, y) && Maze[x, y] == ROAD;

    public bool IsRoom(int x, int y) => IsInShape(x, y) && x % 2 == 1 && y % 2 == 1;

    public bool IsRoomVisited(int x, int y) => IsRoom(x, y) && Visited[x, y];

    public bool IsRoomVisited(Point room) => IsRoomVisited(room.X, room.Y);

    public int GetN() => _n;
    public int GetM() => _m;
    public int GetEntranceX() => _entranceX;
    public int GetEntranceY() => _entranceY;
    public int GetExitX() => _exitX;
    public int GetExitY() => _exitY;

    public void OpenMist(int x, int y)
    {
        if (!InBounds(x, y)) throw new BusinessException("x or y is out of index!");
        for (var i = x - 1; i <= x + 1; i++)
        {
            for (var j = y - 1; j <= y + 1; j++)
            {
                if (InBounds(i, j))
                {
                    InMist[i, j] = false;
                }
            }
        }
    }

    public Point GetEntranceRoom()
    {
        for (var d = 0; d < 4; d++)
        {
            var nx = _entranceX + Directions[d, 0];
            var ny = _entranceY + Directions[d, 1];
            if (IsRoom(nx, ny))
            {
                return new Point(nx, ny);
            }
        }

        throw new BusinessException("Could not locate the interior room adjacent to the entrance.");
    }

    private void ResetEntranceAndExit()
    {
        _entranceX = -1;
        _entranceY = -1;
        _exitX = -1;
        _exitY = -1;
        _exitRoom = Point.Empty;
    }

    private void ApplyFallbackEntranceAndExit()
    {
        _entranceX = 1;
        _entranceY = 0;
        _exitX = _n - 2;
        _exitY = _m - 1;
        InShape[_entranceX, _entranceY] = true;
        InShape[_exitX, _exitY] = true;
        Maze[_entranceX, _entranceY] = ROAD;
        Maze[_exitX, _exitY] = ROAD;
        _exitRoom = new Point(_exitX, _exitY - 1);
    }

    private List<Point> GetBoundaryRooms()
    {
        var boundaryRooms = new List<Point>();
        for (var i = 1; i < _n - 1; i += 2)
        {
            for (var j = 1; j < _m - 1; j += 2)
            {
                if (IsRoom(i, j) && GetOutwardDirections(i, j).Count > 0)
                {
                    boundaryRooms.Add(new Point(i, j));
                }
            }
        }

        return boundaryRooms;
    }

    private void CloseExit()
    {
        if (_exitX >= 0 && _exitY >= 0 && InBounds(_exitX, _exitY))
        {
            var isOddRoom = _exitX % 2 == 1 && _exitY % 2 == 1;
            Maze[_exitX, _exitY] = isOddRoom ? ROAD : WALL;
        }
    }

    private void OpenBoundary(int roomX, int roomY, Random random, bool isEntrance)
    {
        var outwardDirs = GetOutwardDirections(roomX, roomY);
        var dir = outwardDirs[random.Next(outwardDirs.Count)];
        var wallX = roomX + Directions[dir, 0];
        var wallY = roomY + Directions[dir, 1];
        InShape[wallX, wallY] = true;
        Maze[wallX, wallY] = ROAD;

        if (isEntrance)
        {
            _entranceX = wallX;
            _entranceY = wallY;
        }
        else
        {
            _exitX = wallX;
            _exitY = wallY;
        }
    }

    private List<int> GetOutwardDirections(int roomX, int roomY)
    {
        var dirs = new List<int>();
        for (var d = 0; d < 4; d++)
        {
            var acrossX = roomX + Directions[d, 0] * 2;
            var acrossY = roomY + Directions[d, 1] * 2;
            if (!InBounds(acrossX, acrossY) || !IsInShape(acrossX, acrossY))
            {
                dirs.Add(d);
            }
        }

        return dirs;
    }

    private static double DistanceSquared(Point a, Point b)
    {
        var dx = a.X - b.X;
        var dy = a.Y - b.Y;
        return dx * dx + dy * dy;
    }
}
