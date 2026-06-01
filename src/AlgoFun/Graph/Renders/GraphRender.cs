using AlgoFun.Graph.Models;
using SkiaSharp;
using System;
using System.Collections.Generic;
using System.Linq;
using System.Threading;
using System.Threading.Tasks;

using AlgoFun.Infrastructures.Attributes;

namespace AlgoFun.Graph.Renders
{
    [KeyedService(nameof(GraphRender), typeof(IGraphRender))]
    public class GraphRender : IGraphRender
    {
        public event EventHandler? RefreshRequested;

        private Vertex? draggedBall;
        private Dictionary<Vertex, List<Edge>> _nextGraph;
        private NextGraph? _graph;
        private Vertex? _destinationBall;
        private Vertex? _sourceBall;

        private bool[] _visited;
        private List<int> _pre;
        private List<int> _post;

        private const string DESTINATION = "Target";
        private const string SOURCE = "Source";

        private int _ccCount;

        public void PaintSurface(SKSurface surface, SKImageInfo info)
        {
            SKCanvas canvas = surface.Canvas;
            canvas.Clear();

            if (string.IsNullOrWhiteSpace(GraphString))
            {
                return;
            }

            InitVertex();
            if (_nextGraph == null)
            {
                return;
            }

            DrawGraph(canvas);
        }

        public IEnumerable<int> GetPre()
        {
            return _pre;
        }

        public IEnumerable<int> GetPost()
        {
            return _post;
        }

        public void Load()
        {
            _ccCount = 0;
            _nextGraph = null;
            _graph = null;
            _sourceBall = null;
            _destinationBall = null;
            RefreshRequested?.Invoke(this, EventArgs.Empty);
        }

        public void Reset()
        {
            _ccCount = 0;
            foreach (var item in _nextGraph)
            {
                item.Key.VertexColor = SKColors.Blue;
                item.Key.Information = null;
                if (_sourceBall != null && _sourceBall.VertexNumber == item.Key.VertexNumber)
                {
                    item.Key.VertexColor = SKColors.Green;
                    item.Key.Information = SOURCE;
                }

                if (_destinationBall != null && _destinationBall.VertexNumber == item.Key.VertexNumber)
                {
                    item.Key.VertexColor = SKColors.Orange;
                    item.Key.Information = DESTINATION;
                }

                foreach (var edge in item.Value)
                {
                    edge.LineColor = SKColors.Gray;
                }
            }

            RefreshRequested?.Invoke(this, EventArgs.Empty);
        }

        public void MouseLeftButtonDown(SKPoint sKPoint)
        {
            foreach (var item in _nextGraph.Keys)
            {
                if (item.CheckPoint(sKPoint))
                {
                    item.Dragged = true;
                    draggedBall = item;
                }
                else
                {
                    item.Dragged = false;
                }
            }
        }

        public void MouseRightButtonDown(SKPoint sKPoint)
        {
            foreach (var item in _nextGraph.Keys)
            {
                if (item.CheckPoint(sKPoint))
                {
                    if (_sourceBall != null && item.VertexNumber == _sourceBall.VertexNumber)
                    {
                        break;
                    }

                    item.VertexColor = SKColors.Orange;
                    item.Information = DESTINATION;
                    _destinationBall = item;
                }
                else
                {
                    if (_sourceBall != null && _sourceBall.VertexNumber != item.VertexNumber)
                    {
                        item.VertexColor = SKColors.Blue;
                        item.Information = null;
                    }
                }
            }

            RefreshRequested?.Invoke(this, EventArgs.Empty);
        }

        public void MouseWheel(SKPoint sKPoint)
        {
            foreach (var item in _nextGraph.Keys)
            {
                if (item.CheckPoint(sKPoint))
                {
                    if (_destinationBall != null && item.VertexNumber == _destinationBall.VertexNumber)
                    {
                        break;
                    }

                    item.VertexColor = SKColors.Green;
                    item.Information = SOURCE;
                    _sourceBall = item;
                }
                else
                {
                    if (_destinationBall != null && _destinationBall.VertexNumber != item.VertexNumber)
                    {
                        item.VertexColor = SKColors.Blue;
                        item.Information = null;
                    }
                }
            }

            RefreshRequested?.Invoke(this, EventArgs.Empty);
        }

        public void MouseMove(SKPoint sKPoint)
        {
            if (draggedBall != null)
            {
                draggedBall.X = sKPoint.X;
                draggedBall.Y = sKPoint.Y;

                RefreshRequested?.Invoke(this, EventArgs.Empty);
            }
        }

        public void MouseLeftButtonUp(SKPoint sKPoint)
        {
            draggedBall = null;
            foreach (var item in _nextGraph.Keys)
            {
                item.Dragged = false;
            }
        }

        public int GetCcCount() => _ccCount;

        private int[] _sSPPre;
        public async Task SingleSourcePathAsync()
        {
            var v = _graph.GetV();
            _visited = new bool[v];
            _sSPPre = new int[v];
            var start = _sourceBall?.VertexNumber ?? 0;
            await SingleSourcePathDfsAsync(start, start);
        }

        private async Task SingleSourcePathDfsAsync(int v, int parent)
        {
            _visited[v] = true;
            _sSPPre[v] = parent;
            foreach (var item in _nextGraph)
            {
                if (item.Key.VertexNumber == v)
                {
                    item.Key.VertexColor = SKColors.Red;
                    RefreshRequested?.Invoke(this, EventArgs.Empty);
                    await Task.Delay(Delay);
                }
            }

            foreach (int item in _graph.Adj(v))
            {
                if (!_visited[item])
                {
                    foreach (var kv in _nextGraph)
                    {
                        if (kv.Key.VertexNumber == v)
                        {
                            Edge? edge = null;
                            if (v < item)
                            {
                                edge = kv.Value.FirstOrDefault(x => x.From == v && x.To == item);
                            }
                            else //only draw v < item edge
                            {
                                var v2 = _nextGraph.Keys.FirstOrDefault(x => x.VertexNumber == item);
                                edge = _nextGraph!.GetValueOrDefault(v2)?.FirstOrDefault(x => x.From == item && x.To == v);
                            }

                            if (edge == null) continue;
                            edge.LineColor = SKColors.Red;
                        }

                        if (_destinationBall != null && _destinationBall.VertexNumber == item)
                        {
                            _destinationBall.VertexColor = SKColors.Red;
                            return;
                        }
                    }

                    await SingleSourcePathDfsAsync(item, v);
                }
            }
        }

        public async Task DfsAsync(CancellationToken cancellationToken)
        {
            _ccCount = 0;
            _pre = new List<int>();
            _post = new List<int>();
            var v = _graph.GetV();
            _visited = new bool[v];
            for (int i = 0; i < v; i++)
            {
                if (!_visited[i])
                {
                    if (!cancellationToken.IsCancellationRequested)
                    {
                        await DfsAsync(i, i, cancellationToken);
                        _ccCount++;
                    }
                }
            }
        }

        private async Task DfsAsync(int v, int parent, CancellationToken cancellationToken)
        {
            _visited[v] = true;
            _pre.Add(v);

            foreach (var item in _nextGraph)
            {
                if (item.Key.VertexNumber == parent)
                {
                    item.Key.VertexColor = SKColors.Red;
                }

                if (item.Key.VertexNumber == v)
                {
                    item.Key.VertexColor = SKColors.Green;
                    RefreshRequested?.Invoke(this, EventArgs.Empty);
                    await Task.Delay(Delay, cancellationToken);
                }
            }

            foreach (int item in _graph.Adj(v))
            {
                if (!_visited[item])
                {
                    foreach (var kv in _nextGraph)
                    {
                        if (kv.Key.VertexNumber == v)
                        {
                            Edge? edge = null;
                            if (v < item)
                            {
                                edge = kv.Value.FirstOrDefault(x => x.From == v && x.To == item);
                            }
                            else //only draw v < item edge
                            {
                                var v2 = _nextGraph.Keys.FirstOrDefault(x => x.VertexNumber == item);
                                edge = _nextGraph!.GetValueOrDefault(v2)?.FirstOrDefault(x => x.From == item && x.To == v);
                            }

                            if (edge == null) continue;
                            edge.LineColor = SKColors.Green;
                        }
                    }

                    await DfsAsync(item, v, cancellationToken);

                    foreach (var kv in _nextGraph)
                    {
                        if (kv.Key.VertexNumber == v)
                        {
                            Edge? edge = null;
                            if (v < item)
                            {
                                edge = kv.Value.FirstOrDefault(x => x.From == v && x.To == item);
                            }
                            else //only draw v < item edge
                            {
                                var v2 = _nextGraph.Keys.FirstOrDefault(x => x.VertexNumber == item);
                                edge = _nextGraph!.GetValueOrDefault(v2)?.FirstOrDefault(x => x.From == item && x.To == v);
                            }

                            if (edge == null) continue;
                            edge.LineColor = SKColors.Red;
                        }
                    }
                }
            }

            foreach (var item in _nextGraph)
            {
                if (item.Key.VertexNumber == parent)
                {
                    item.Key.VertexColor = SKColors.Green;
                }

                if (item.Key.VertexNumber == v)
                {
                    item.Key.VertexColor = SKColors.Red;
                    RefreshRequested?.Invoke(this, EventArgs.Empty);
                    await Task.Delay(Delay, cancellationToken);
                }
            }

            _post.Add(v);
        }

        private List<int> _order;
        public async Task BfsAsync(CancellationToken cancellationToken)
        {
            _ccCount = 0;
            _pre = new List<int>();
            _post = new List<int>();

            _order = new List<int>();
            var v = _graph.GetV();
            _visited = new bool[v];
            for (int i = 0; i < v; i++)
            {
                if (!_visited[i])
                {
                    if (!cancellationToken.IsCancellationRequested)
                    {
                        await BfsAsync(i, cancellationToken);
                        _ccCount++;
                    }
                }
            }
        }

        private async Task BfsAsync(int s, CancellationToken cancellationToken)
        {
            var queue = new Queue<int>();
            queue.Enqueue(s);
            _visited[s] = true;
            foreach (var item in _nextGraph)
            {
                if (item.Key.VertexNumber == s)
                {
                    item.Key.VertexColor = SKColors.Red;
                    RefreshRequested?.Invoke(this, EventArgs.Empty);
                    await Task.Delay(Delay, cancellationToken);
                }
            }

            while (queue.Count > 0)
            {
                var v = queue.Dequeue();
                _order.Add(v);
                foreach (var item in _graph.Adj(v))
                {
                    if (!_visited[item])
                    {
                        queue.Enqueue(item);
                        _visited[item] = true;

                        foreach (var g in _nextGraph)
                        {
                            if (g.Key.VertexNumber == item)
                            {
                                g.Key.VertexColor = SKColors.Red;
                            }
                        }

                        Edge? edge = null;
                        if (v < item)
                        {
                            var v2 = _nextGraph.Keys.FirstOrDefault(x => x.VertexNumber == v);
                            edge = _nextGraph!.GetValueOrDefault(v2)?.FirstOrDefault(x => x.From == v && x.To == item);
                        }
                        else //only draw v < item edge
                        {
                            var v2 = _nextGraph.Keys.FirstOrDefault(x => x.VertexNumber == item);
                            edge = _nextGraph!.GetValueOrDefault(v2)?.FirstOrDefault(x => x.From == item && x.To == v);
                        }

                        if (edge == null) continue;
                        edge.LineColor = SKColors.Red;

                        RefreshRequested?.Invoke(this, EventArgs.Empty);
                        await Task.Delay(Delay, cancellationToken);
                    }
                }
            }
        }

        public IEnumerable<int> GetBfsOrder() => _order;

        #region Field

        private int _delay;
        public int Delay
        {
            get => _delay;
            set
            {
                if (_delay != value)
                {
                    _delay = value;
                    RefreshRequested?.Invoke(this, EventArgs.Empty);
                }
            }
        }

        private int _width;
        public int Width
        {
            get => _width;
            set
            {
                if (_width != value)
                {
                    _width = value;
                    RefreshRequested?.Invoke(this, EventArgs.Empty);
                }
            }
        }

        private int _height;
        public int Height
        {
            get => _height;
            set
            {
                if (_height != value)
                {
                    _height = value;
                    RefreshRequested?.Invoke(this, EventArgs.Empty);
                }
            }
        }

        public string GraphString { get; set; } = string.Empty;

        #endregion

        #region Private

        private void InitVertex()
        {
            if (_nextGraph != null && _graph != null)
            {
                return;
            }

            var lines = ParseGraphLines(GraphString);
            if (lines.Count <= 1)
            {
                return;
            }

            _nextGraph = new Dictionary<Vertex, List<Edge>>();
            _graph = new NextGraph(lines);
            var v = _graph.GetV();

                var vertices = GetVertices(v);

                // Create edges
                foreach (var vertex in vertices)
                {
                    if (_sourceBall == null && vertex.VertexNumber == 0)
                    {
                        vertex.Information = SOURCE;
                        vertex.VertexColor = SKColors.Green;
                        _sourceBall = vertex;
                    }

                    if (_destinationBall == null && vertex.VertexNumber == v - 1)
                    {
                        vertex.Information = DESTINATION;
                        vertex.VertexColor = SKColors.Orange;
                        _destinationBall = vertex;
                    }

                    var edges = new List<Edge>();
                    var adj = _graph.Adj(vertex.VertexNumber);
                    foreach (var item in adj)
                    {
                        edges.Add(new Edge
                        {
                            From = vertex.VertexNumber,
                            To = item
                        });
                    }

                    _nextGraph.Add(vertex, edges);
                }
        }

        private List<Vertex> GetVertices(int v)
        {
            var random = new Random((int)DateTime.Now.Ticks);
            var vertices = new List<Vertex>();

            for (int i = 0; i < v; i++)
            {
                Vertex vertex;
                do
                {
                    vertex = new Vertex
                    {
                        Radius = 20,
                        X = random.Next(10, Width - 10),
                        Y = random.Next(10, Height - 10),
                        VertexNumber = i,
                    };
                } while (vertices.Any(v => Math.Sqrt(Math.Pow(v.X - vertex.X, 2) + Math.Pow(v.Y - vertex.Y, 2)) < 100));

                vertices.Add(vertex);
            }

            // Parameters
            float minAdjacentDistance = 200; // Minimum distance between adjacent vertices
            float minNonAdjacentDistance = 350; // Minimum distance between non-adjacent vertices

            // Simple force-directed layout
            for (int iteration = 0; iteration < 100; iteration++) // Run for a number of iterations
            {
                foreach (var vertex in vertices)
                {
                    float dx = 0;
                    float dy = 0;

                    // Repulsion between all vertices
                    foreach (var other in vertices)
                    {
                        if (vertex == other) continue;
                        float deltaX = vertex.X - other.X;
                        float deltaY = vertex.Y - other.Y;
                        float distance = Math.Max(1, (float)Math.Sqrt(deltaX * deltaX + deltaY * deltaY));

                        if (!_graph.Adj(vertex.VertexNumber).Contains(other.VertexNumber) && distance < minNonAdjacentDistance)
                        {
                            float repulsiveForce = 1000 / (distance * distance);
                            dx += (deltaX / distance) * repulsiveForce;
                            dy += (deltaY / distance) * repulsiveForce;
                        }
                    }

                    // Attraction between adjacent vertices
                    foreach (var neighborIndex in _graph.Adj(vertex.VertexNumber))
                    {
                        var neighbor = vertices.First(v => v.VertexNumber == neighborIndex);
                        float deltaX = neighbor.X - vertex.X;
                        float deltaY = neighbor.Y - vertex.Y;
                        float distance = Math.Max(1, (float)Math.Sqrt(deltaX * deltaX + deltaY * deltaY));
                        float attractiveForce = (distance - minAdjacentDistance) * 0.1f;

                        dx += (deltaX / distance) * attractiveForce;
                        dy += (deltaY / distance) * attractiveForce;
                    }

                    // Update positions
                    vertex.X += dx * 0.1f;
                    vertex.Y += dy * 0.1f;

                    // Keep within bounds
                    vertex.X = Math.Max(10, Math.Min(Width - 10, vertex.X));
                    vertex.Y = Math.Max(10, Math.Min(Height - 10, vertex.Y));
                }
            }

            return vertices;
        }

        private void DrawGraph(SKCanvas canvas)
        {
            foreach (var item in _nextGraph)
            {
                var vertex = item.Key;
                var edges = item.Value;

                if (_sourceBall != null && item.Key.VertexNumber == _sourceBall.VertexNumber)
                {
                    vertex = _sourceBall;
                }

                if (_destinationBall != null && item.Key.VertexNumber == _destinationBall.VertexNumber)
                {
                    vertex = _destinationBall;
                }

                if (edges.Any())
                {
                    foreach (var edge in edges)
                    {
                        if (vertex.VertexNumber < edge.To)
                        {
                            var nextV = _nextGraph.Keys.FirstOrDefault(x => x.VertexNumber == edge.To);
                            if (nextV == null) continue;
                            DrawNextLine(canvas, vertex, nextV, edge.LineColor, ArrowType.None);
                        }
                    }
                }

                DrawCircle(canvas, vertex);
            }
        }

        private void DrawNextLine(SKCanvas canvas, Vertex ball1, Vertex ball2, SKColor color, ArrowType arrowType = ArrowType.None)
        {
            SKPoint center1 = new SKPoint { X = ball1.X, Y = ball1.Y };
            SKPoint center2 = new SKPoint { X = ball2.X, Y = ball2.Y };

            using var linePaint = new SKPaint
            {
                Color = color,
                Style = SKPaintStyle.Fill,
                StrokeWidth = 3,
                StrokeCap = SKStrokeCap.Round,
                IsAntialias = true
            };

            // Calculate the direction vector
            var direction = new SKPoint(center2.X - center1.X, center2.Y - center1.Y);
            var length = SKPoint.Distance(center1, center2);

            // Normalize the direction vector
            var unitDirection = new SKPoint(direction.X / length, direction.Y / length);

            // Calculate the points on the edge of each circle
            var start = new SKPoint(center1.X + unitDirection.X * ball1.Radius, center1.Y + unitDirection.Y * ball1.Radius);
            var end = new SKPoint(center2.X - unitDirection.X * ball2.Radius, center2.Y - unitDirection.Y * ball2.Radius);

            // Draw the line
            canvas.DrawLine(start, end, linePaint);

            // Draw arrows at both ends
            switch (arrowType)
            {
                case ArrowType.None:
                    break;
                case ArrowType.Right:
                    DrawArrow(canvas, linePaint, end, unitDirection, false);
                    break;
                case ArrowType.Left:
                    DrawArrow(canvas, linePaint, start, unitDirection, true);
                    break;
                case ArrowType.Double:
                    DrawArrow(canvas, linePaint, start, unitDirection, true);
                    DrawArrow(canvas, linePaint, end, unitDirection, false);
                    break;
                default:
                    break;
            }
        }

        private void DrawArrow(SKCanvas canvas, SKPaint paint, SKPoint point, SKPoint unitDirection, bool reverse)
        {
            var arrowSize = 10;
            var arrowAngle = 30 * (float)(Math.PI / 180);

            if (reverse)
            {
                unitDirection = new SKPoint(-unitDirection.X, -unitDirection.Y);
            }

            var leftWing = new SKPoint(
                point.X - arrowSize * (float)Math.Cos(arrowAngle) * unitDirection.X + arrowSize * (float)Math.Sin(arrowAngle) * unitDirection.Y,
                point.Y - arrowSize * (float)Math.Cos(arrowAngle) * unitDirection.Y - arrowSize * (float)Math.Sin(arrowAngle) * unitDirection.X
            );

            var rightWing = new SKPoint(
                point.X - arrowSize * (float)Math.Cos(arrowAngle) * unitDirection.X - arrowSize * (float)Math.Sin(arrowAngle) * unitDirection.Y,
                point.Y - arrowSize * (float)Math.Cos(arrowAngle) * unitDirection.Y + arrowSize * (float)Math.Sin(arrowAngle) * unitDirection.X
            );

            using var arrowPath = new SKPath();
            arrowPath.MoveTo(point);
            arrowPath.LineTo(leftWing);
            arrowPath.LineTo(rightWing);
            arrowPath.Close();

            canvas.DrawPath(arrowPath, paint);
        }

        private void DrawCircle(SKCanvas canvas, Vertex ball)
        {
            using var circlePaint = new SKPaint
            {
                Color = ball.VertexColor,
                Style = SKPaintStyle.Fill,
                IsAntialias = true,
                StrokeWidth = 2
            };

            canvas.DrawCircle((float)ball.X, (float)ball.Y, ball.Radius, circlePaint);

            using var textPaint = new SKPaint
            {
                Color = SKColors.White,
                IsAntialias = true,
                TextSize = 24,
                TextAlign = SKTextAlign.Center
            };

            var text = ball.VertexNumber.ToString();
            var textBounds = new SKRect();
            textPaint.MeasureText(text, ref textBounds);
            var textX = (float)ball.X;
            var textY = (float)(ball.Y - textBounds.MidY);

            canvas.DrawText(text, textX, textY, textPaint);

            if (!string.IsNullOrEmpty(ball.Information))
            {
                using var infoPaint = new SKPaint
                {
                    Color = SKColors.Black,
                    IsAntialias = true,
                    TextSize = 12,
                    TextAlign = SKTextAlign.Center
                };

                var infoBounds = new SKRect();
                infoPaint.MeasureText(ball.Information, ref infoBounds);
                var infoX = ball.X;
                var infoY = ball.Y - ball.Radius - 3;

                canvas.DrawText(ball.Information, infoX, infoY, infoPaint);
            }
        }

        private static List<string> ParseGraphLines(string str)
        {
            return str
                .Split(['\r', '\n'], StringSplitOptions.RemoveEmptyEntries)
                .Select(line => line.Trim())
                .Where(line => line.Length > 0)
                .ToList();
        }

        #endregion
    }
}