using System.Text;

namespace AlgoFun.FractalDrawing;

public static class LSystemEngine
{
    public static string Expand(LSystemDefinition definition, int iterations)
    {
        var info = definition.Axiom;
        for (var i = 0; i < iterations; i++)
        {
            var builder = new StringBuilder(info.Length * 2);
            foreach (var symbol in info)
            {
                builder.Append(definition.Productions.TryGetValue(symbol, out var production)
                    ? production
                    : symbol.ToString());
            }

            info = builder.ToString();
        }

        return info;
    }

    public static List<(double X1, double Y1, double X2, double Y2)> GetLines(
        string expanded,
        double initialDirection,
        double turnAngle,
        double stepLength,
        HashSet<char> drawSymbols)
    {
        var direction = initialDirection;
        var x = 0.0;
        var y = 0.0;
        var lines = new List<(double X1, double Y1, double X2, double Y2)>();
        var stack = new Stack<(double X, double Y, double Direction)>();

        foreach (var symbol in expanded)
        {
            if (drawSymbols.Contains(symbol))
            {
                var radians = direction * Math.PI / 180.0;
                var nextX = x + stepLength * Math.Cos(radians);
                var nextY = y + stepLength * Math.Sin(radians);
                lines.Add((x, y, nextX, nextY));
                x = nextX;
                y = nextY;
            }
            else if (symbol == '+')
            {
                direction += turnAngle;
            }
            else if (symbol == '-')
            {
                direction -= turnAngle;
            }
            else if (symbol == '[')
            {
                stack.Push((x, y, direction));
            }
            else if (symbol == ']')
            {
                var state = stack.Pop();
                x = state.X;
                y = state.Y;
                direction = state.Direction;
            }
        }

        return lines;
    }
}
