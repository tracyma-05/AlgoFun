using System.Text;

namespace AlgoFun.Graph.Models;

public class NextGraph
{
    private readonly int _v;
    private readonly int _e;
    private readonly List<SortedSet<int>> _adj = new();

    public NextGraph(List<string> graphString)
    {
        if (graphString == null || graphString.Count <= 1)
        {
            throw new InvalidOperationException("Graph format error.");
        }

        var graphInfo = graphString.First().Split(' ');
        _v = int.Parse(graphInfo.First());
        _e = int.Parse(graphInfo.Last());
        for (int i = 0; i < _v; i++)
        {
            _adj.Add(new SortedSet<int>());
        }

        for (int i = 1; i < graphString.Count; i++)
        {
            var item = graphString[i].Split(' ');
            if (item.Length != 2) throw new InvalidOperationException("Invalid graph string data.");

            var a = int.Parse(item[0]);
            var b = int.Parse(item[1]);

            ValidateVertex(a);
            ValidateVertex(b);

            if (a == b) throw new InvalidOperationException("Self loop is detected!");
            if (_adj[a].Contains(b)) throw new InvalidOperationException("Parallel edges are detected!");

            _adj[a].Add(b);
            _adj[b].Add(a);
        }
    }

    private void ValidateVertex(int v)
    {
        if (v < 0 || v > _v) throw new InvalidOperationException($"Vertex {v} is invalid!");
    }

    public int GetV() => _v;

    public int GetE() => _e;

    public bool HasEdge(int v, int w)
    {
        ValidateVertex(v);
        ValidateVertex(w);
        return _adj[v].Contains(w);
    }

    public int Degree(int v)
    {
        ValidateVertex(v);
        return _adj[v].Count;
    }

    public IEnumerable<int> Adj(int v)
    {
        ValidateVertex(v);
        return _adj[v];
    }

    public override string ToString()
    {
        var sb = new StringBuilder();
        sb.Append($"V={_v}, E={_e}\r\n");
        for (int i = 0; i < _v; i++)
        {
            sb.Append($"{i} : ");
            foreach (var item in _adj[i])
            {
                sb.Append($"{item} ");
            }

            sb.Append("\r\n");
        }

        return sb.ToString();
    }
}
