using AlgoFun.DataStructures.Models.Trie;
using AlgoFun.DataStructures.Visual;
using AlgoFun.Extensions;
using AlgoFun.Renders;
using SkiaSharp;
using static AlgoFun.DataStructures.Visual.MultiWayTreeLayoutHelper;
using Volo.Abp.DependencyInjection;

namespace AlgoFun.DataStructures.DataRenders;

public class TrieTreeRender : LemonBaseRender<TrieTree>, ITransientDependency
{
  public override event EventHandler? RefreshRequested;
  public override ICollection<int> Keys { get; set; } = new List<int>();

  private readonly List<string> _words = [];

  private bool _reInit;
  public override bool ReInit
  {
    get => _reInit;
    set
    {
      if (_reInit == value) return;
      _reInit = value;
      RefreshRequested?.Invoke(this, EventArgs.Empty);
    }
  }

  private int _delay;
  public override int Delay
  {
    get => _delay;
    set
    {
      if (_delay == value) return;
      _delay = value;
      RefreshRequested?.Invoke(this, EventArgs.Empty);
    }
  }

  private bool _isDebug;
  public override bool IsDebug
  {
    get => _isDebug;
    set
    {
      if (_isDebug == value) return;
      _isDebug = value;
      RefreshRequested?.Invoke(this, EventArgs.Empty);
    }
  }

  public IReadOnlyList<string> Words => _words;

  public override Task AddAsync(int key)
  {
    return AddWordAsync(key.ToString());
  }

  public Task AddWordAsync(string word)
  {
    if (string.IsNullOrWhiteSpace(word)) return Task.CompletedTask;
    if (!_words.Contains(word)) _words.Add(word);
    CoreData.Insert(word, IsDebug);
    if (int.TryParse(word, out var n)) Keys.Add(n);
    RefreshRequested?.Invoke(this, EventArgs.Empty);
    return Task.CompletedTask;
  }

  public override Task<bool> Contains(int key)
  {
    return Task.FromResult(CoreData.Contains(key.ToString(), IsDebug));
  }

  public Task<bool> ContainsWord(string word)
  {
    return Task.FromResult(CoreData.Contains(word, IsDebug));
  }

  public override Task RemoveAsync(int key)
  {
    return RemoveWordAsync(key.ToString());
  }

  public Task RemoveWordAsync(string word)
  {
    _words.Remove(word);
    CoreData.Remove(word, IsDebug);
    if (int.TryParse(word, out var n))
    {
      Keys.Remove(n);
    }
    RefreshRequested?.Invoke(this, EventArgs.Empty);
    return Task.CompletedTask;
  }

  public override bool IsEmpty() => CoreData.IsEmpty;

  public override void DrawInCanvas(SKCanvas canvas, SKImageInfo info)
  {
    var root = CoreData.Root;
    if (root.Children.Count > 0 || root.IsEnd)
    {
      var rootPoint = new LemonSKPoint
      {
        X = root.X,
        Y = root.Y,
        Key = 0,
        Label = "◎",
        CircleColor = SKColors.DarkSlateBlue,
        TextColor = SKColors.White,
        LineColor = SKColors.Gray
      };
      canvas.DrawLemonCircle(rootPoint);
      foreach (var child in root.Children.Values.OrderBy(c => c.IncomingChar))
      {
        var childPoint = ToPoint(child);
        canvas.DrawLemonCircle(childPoint);
        DrawEdgeWithLabel(canvas, rootPoint, childPoint, child.IncomingChar);
        DrawTrieChildren(canvas, child);
      }
    }
  }

  private static void DrawTrieChildren(SKCanvas canvas, TrieNode node)
  {
    var self = ToPoint(node);
    foreach (var child in node.Children.Values.OrderBy(c => c.IncomingChar))
    {
      var childPoint = ToPoint(child);
      canvas.DrawLemonCircle(childPoint);
      DrawEdgeWithLabel(canvas, self, childPoint, child.IncomingChar);
      DrawTrieChildren(canvas, child);
    }
  }

  public override void InitCanvasData(SKCanvas canvas, SKImageInfo info)
  {
    (CanvasWidth, CanvasHeight) = LayoutByBreadthFirst(
      CoreData.Root,
      n => n.Children.Values,
      (n, x, y, level) =>
      {
        n.X = x;
        n.Y = y;
        n.Level = level;
        if (!n.IsEnd)
        {
          n.CircleColor = SKColors.MediumPurple;
        }
      },
      rowHeight: 72,
      minNodeGap: 72);
  }

  public override void InitRawData()
  {
    if (ReInit && InputWordsBuffer.Count > 0)
    {
      CoreData = new TrieTree();
      _words.Clear();
      Keys = new List<int>();
      foreach (var word in InputWordsBuffer)
      {
        AddWordAsync(word);
      }

      ReInit = false;
    }
    else if (CoreData.IsEmpty)
    {
      for (var i = 0; i < Math.Min(InitCount, 8); i++)
      {
        var word = Random.Next(RangeMin, RangeMax).ToString();
        AddWordAsync(word);
      }
    }
  }

  internal List<string> InputWordsBuffer { get; set; } = [];

  private static void DrawEdgeWithLabel(SKCanvas canvas, LemonSKPoint from, LemonSKPoint to, char? label)
  {
    var start = new LemonSKPoint { X = from.X, Y = from.Y + 18, LineColor = SKColors.Gray, CircleColor = from.CircleColor, TextColor = SKColors.White };
    var end = new LemonSKPoint { X = to.X, Y = to.Y - 18, LineColor = SKColors.Gray, CircleColor = to.CircleColor, TextColor = SKColors.White };
    canvas.DrawLemonLine(start, end);
    if (label.HasValue)
    {
      using var paint = new SKPaint
      {
        Color = SKColors.LightGray,
        TextSize = 12,
        IsAntialias = true,
        TextAlign = SKTextAlign.Center
      };
      var mx = (start.X + end.X) / 2;
      var my = (start.Y + end.Y) / 2 - 6;
      canvas.DrawText(label.Value.ToString(), mx, my, paint);
    }
  }

  private static LemonSKPoint ToPoint(TrieNode node)
  {
    var label = node.IsEnd
      ? (node.IncomingChar.HasValue ? $"{node.IncomingChar}✓" : "✓")
      : node.IncomingChar?.ToString() ?? "◎";
    return new LemonSKPoint
    {
      X = node.X,
      Y = node.Y,
      Key = node.Value ?? 0,
      Label = label,
      CircleColor = node.CircleColor,
      LineColor = SKColors.Gray,
      TextColor = SKColors.White
    };
  }
}
