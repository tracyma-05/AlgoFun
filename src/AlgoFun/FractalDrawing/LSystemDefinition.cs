namespace AlgoFun.FractalDrawing;

public sealed class LSystemDefinition
{
    public required string Axiom { get; init; }

    public required Dictionary<char, string> Productions { get; init; }

    public double InitialDirection { get; init; }

    public double TurnAngle { get; init; }

    public int Iterations { get; init; }

    public HashSet<char> DrawSymbols { get; init; } = ['F', 'f'];
}
