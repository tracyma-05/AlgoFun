namespace AlgoFun.Games.Maze.Datas;

internal static class MazeShapeMask
{
    public static bool[,] Create(int n, int m, MazeShape shape)
    {
        var mask = new bool[n, m];
        var centerX = n / 2.0;
        var centerY = m / 2.0;
        var radius = Math.Min(n, m) / 2.0 - 1.5;

        switch (shape)
        {
            case MazeShape.Rectangle:
                for (var i = 0; i < n; i++)
                {
                    for (var j = 0; j < m; j++)
                    {
                        mask[i, j] = true;
                    }
                }
                break;

            case MazeShape.Circle:
                for (var i = 0; i < n; i++)
                {
                    for (var j = 0; j < m; j++)
                    {
                        var dx = i - centerX;
                        var dy = j - centerY;
                        mask[i, j] = dx * dx + dy * dy <= radius * radius;
                    }
                }
                break;

            case MazeShape.Diamond:
                for (var i = 0; i < n; i++)
                {
                    for (var j = 0; j < m; j++)
                    {
                        mask[i, j] = Math.Abs(i - centerX) + Math.Abs(j - centerY) <= radius;
                    }
                }
                break;

            case MazeShape.Cross:
                var armWidth = Math.Max(3, (int)(radius / 3));
                for (var i = 0; i < n; i++)
                {
                    for (var j = 0; j < m; j++)
                    {
                        var onVertical = Math.Abs(j - centerY) <= armWidth;
                        var onHorizontal = Math.Abs(i - centerX) <= armWidth;
                        mask[i, j] = onVertical || onHorizontal;
                    }
                }
                break;

            case MazeShape.Donut:
                var innerRadius = radius * 0.45;
                for (var i = 0; i < n; i++)
                {
                    for (var j = 0; j < m; j++)
                    {
                        var dx = i - centerX;
                        var dy = j - centerY;
                        var distSq = dx * dx + dy * dy;
                        mask[i, j] = distSq <= radius * radius && distSq >= innerRadius * innerRadius;
                    }
                }
                break;

            case MazeShape.Cat:
            case MazeShape.Dog:
            case MazeShape.Horse:
                return AnimalShapeTemplates.Create(n, m, shape);
        }

        return mask;
    }
}
