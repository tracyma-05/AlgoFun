using System.IO;
using System.Reflection;

namespace AlgoFun.Games.MineSweepers.Data;

public class MineSweeperData
{
    private static readonly string ImageUrlBase = Path.Combine(AssemblyDirectory, "Games", "MineSweepers", "Resources");

    public static string BlockImageUrl => Path.Combine(ImageUrlBase, "block.png");
    public static string FlagImageUrl => Path.Combine(ImageUrlBase, "flag.png");
    public static string MineImageUrl => Path.Combine(ImageUrlBase, "mine.png");

    public static string NumberImageUrl(int num) => Path.Combine(ImageUrlBase, $"{num}.png");

    private static string AssemblyDirectory
    {
        get
        {
            var codeBase = Assembly.GetExecutingAssembly().Location;
            var uri = new UriBuilder(codeBase);
            return Path.GetDirectoryName(Uri.UnescapeDataString(uri.Path))!;
        }
    }

    private readonly int _width;
    private readonly int _height;
    private readonly bool[,] _mines;
    private readonly int[,] _numbers;
    private readonly Random _random = Random.Shared;

    public MineSweeperData(int width, int height, int mineNumber)
    {
        if (width <= 0 || height <= 0)
        {
            throw new ArgumentOutOfRangeException(nameof(width), "Grid size must be positive.");
        }

        if (mineNumber < 0 || mineNumber >= width * height)
        {
            throw new ArgumentOutOfRangeException(nameof(mineNumber), "Mine count is out of range.");
        }

        _width = width;
        _height = height;
        _mines = new bool[_width, _height];
        Flags = new bool[_width, _height];
        Opens = new bool[_width, _height];
        _numbers = new int[_width, _height];

        GenerateMines(mineNumber);
        CalculateNumbers();
        State = MineSweeperGameState.Playing;
    }

    public bool[,] Opens { get; }

    public bool[,] Flags { get; }

    public MineSweeperGameState State { get; private set; }

    public int Width => _width;

    public int Height => _height;

    public int RemainingMines(int mineCount) => mineCount - CountFlags();

    public bool InArea(int x, int y) => x >= 0 && x < _width && y >= 0 && y < _height;

    public bool IsMine(int x, int y) => _mines[x, y];

    public int GetNumber(int x, int y) => _numbers[x, y];

    public bool TryOpen(int x, int y)
    {
        if (State != MineSweeperGameState.Playing)
        {
            return false;
        }

        if (!InArea(x, y) || Flags[x, y] || Opens[x, y])
        {
            return false;
        }

        OpenCell(x, y);

        if (IsMine(x, y))
        {
            State = MineSweeperGameState.Lost;
            RevealAllMines();
            return true;
        }

        if (IsWin())
        {
            State = MineSweeperGameState.Won;
        }

        return true;
    }

    public bool TryToggleFlag(int x, int y)
    {
        if (State != MineSweeperGameState.Playing)
        {
            return false;
        }

        if (!InArea(x, y) || Opens[x, y])
        {
            return false;
        }

        Flags[x, y] = !Flags[x, y];
        return true;
    }

    private void OpenCell(int x, int y)
    {
        if (!InArea(x, y) || Opens[x, y] || Flags[x, y])
        {
            return;
        }

        Opens[x, y] = true;

        if (_numbers[x, y] != 0)
        {
            return;
        }

        for (var i = x - 1; i <= x + 1; i++)
        {
            for (var j = y - 1; j <= y + 1; j++)
            {
                if (InArea(i, j) && !Opens[i, j] && !_mines[i, j])
                {
                    OpenCell(i, j);
                }
            }
        }
    }

    private bool IsWin()
    {
        for (var i = 0; i < _width; i++)
        {
            for (var j = 0; j < _height; j++)
            {
                if (!_mines[i, j] && !Opens[i, j])
                {
                    return false;
                }
            }
        }

        return true;
    }

    private void RevealAllMines()
    {
        for (var i = 0; i < _width; i++)
        {
            for (var j = 0; j < _height; j++)
            {
                if (_mines[i, j])
                {
                    Opens[i, j] = true;
                }
            }
        }
    }

    private int CountFlags()
    {
        var count = 0;
        for (var i = 0; i < _width; i++)
        {
            for (var j = 0; j < _height; j++)
            {
                if (Flags[i, j])
                {
                    count++;
                }
            }
        }

        return count;
    }

    private void GenerateMines(int mineNumber)
    {
        for (var i = 0; i < mineNumber; i++)
        {
            var x = i / Width;
            var y = i % Width;
            _mines[x, y] = true;
        }

        for (var i = Width * Height - 1; i >= 0; i--)
        {
            var iX = i / Width;
            var iY = i % Width;
            var randomNumber = _random.Next(i + 1);
            var randomX = randomNumber / Width;
            var randomY = randomNumber % Width;
            SwapMines(iX, iY, randomX, randomY);
        }
    }

    private void SwapMines(int x1, int y1, int x2, int y2)
    {
        (_mines[x1, y1], _mines[x2, y2]) = (_mines[x2, y2], _mines[x1, y1]);
    }

    private void CalculateNumbers()
    {
        for (var i = 0; i < Width; i++)
        {
            for (var j = 0; j < Height; j++)
            {
                if (_mines[i, j])
                {
                    _numbers[i, j] = -1;
                    continue;
                }

                var count = 0;
                for (var m = i - 1; m <= i + 1; m++)
                {
                    for (var n = j - 1; n <= j + 1; n++)
                    {
                        if (InArea(m, n) && IsMine(m, n))
                        {
                            count++;
                        }
                    }
                }

                _numbers[i, j] = count;
            }
        }
    }
}
