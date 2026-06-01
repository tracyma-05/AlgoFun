using AlgoFun.Extensions;
using Volo.Abp.DependencyInjection;
using AlgoFun.DataStructures.Visual;
using AlgoFun.Renders;
using AlgoFun.DataStructures.Models.AVL;
using SkiaSharp;
using static AlgoFun.DataStructures.Visual.TreeLayoutHelper;

namespace AlgoFun.DataStructures.DataRenders
{
    public class AVLTreeRender : LemonBaseRender<AVLTree<int, int>>, ITransientDependency
    {
        public override event EventHandler RefreshRequested;
        public override ICollection<int> Keys { get; set; } = new HashSet<int>();

        #region properties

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

        #endregion

        public override async Task AddAsync(int key)
        {
            Keys.Add(key);
            await CoreData.Add(key, 0, Delay, IsDebug, RefreshRequested);
            RefreshRequested?.Invoke(this, EventArgs.Empty);
        }

        public override async Task<bool> Contains(int key)
        {
            return await CoreData.Contains(key);
        }

        public async Task RebuildAsync(IReadOnlyList<int> keysInInsertionOrder)
        {
            CoreData = new AVLTree<int, int>();
            Keys = new List<int>();
            foreach (var key in keysInInsertionOrder)
            {
                await CoreData.Add(key, 0, IsDebug ? Delay : 0, IsDebug, RefreshRequested);
                Keys.Add(key);
            }

            ReInit = false;
            RefreshRequested?.Invoke(this, EventArgs.Empty);
        }

        public override void DrawInCanvas(SKCanvas canvas, SKImageInfo info)
        {
            var root = CoreData.GetRoot();
            if (root == null) return;

            var queue = new Queue<AVLNode<int, int>>();
            queue.Enqueue(root);
            while (queue.Count > 0)
            {
                var node = queue.Dequeue();
                var drawNode = new LemonSKPoint
                {
                    X = node.X,
                    Y = node.Y,
                    Key = node.Key,
                    Height = node.Height,
                    CircleColor = node.CircleSKColor,
                    LineColor = SKColors.Gray,
                    TextColor = SKColors.White,
                    HeightColor = SKColors.Blue
                };

                canvas.DrawLemonCircle(drawNode);
                canvas.DrawLemonHeight(drawNode);
                if (node.Left != null)
                {
                    queue.Enqueue(node.Left);
                    var leftNode = new LemonSKPoint
                    {
                        X = node.Left.X,
                        Y = node.Left.Y,
                        Key = node.Left.Key,
                        Height = node.Left.Height,
                        CircleColor = node.Left.CircleSKColor,
                        LineColor = SKColors.Gray,
                        TextColor = SKColors.White,
                    };

                    canvas.DrawLemonLine(drawNode, leftNode);
                }

                if (node.Right != null)
                {
                    queue.Enqueue(node.Right);
                    var rightNode = new LemonSKPoint
                    {
                        X = node.Right.X,
                        Y = node.Right.Y,
                        Key = node.Right.Key,
                        Height = node.Right.Height,
                        CircleColor = node.Right.CircleSKColor,
                        LineColor = SKColors.Gray,
                        TextColor = SKColors.White,
                    };

                    canvas.DrawLemonLine(drawNode, rightNode);
                }
            }
        }

        public override void InitCanvasData(SKCanvas canvas, SKImageInfo info)
        {
            var root = CoreData.GetRoot();
            if (root == null)
            {
                CanvasWidth = 900;
                CanvasHeight = 520;
                return;
            }

            (CanvasWidth, CanvasHeight) = LayoutBinaryTreeInOrder(
                root,
                n => n.Left,
                n => n.Right,
                (n, x, y, level) =>
                {
                    n.X = x;
                    n.Y = y;
                    n.Level = level;
                });
        }

        public override async void InitRawData()
        {
            if (ReInit && Keys.Any())
            {
                var ordered = Keys is IList<int> list ? list.ToList() : Keys.OrderBy(k => k).ToList();
                await RebuildAsync(ordered);
            }
            else if (CoreData.IsEmpty)
            {
                for (var i = 0; i < InitCount; i++)
                {
                    var random = Random.Next(RangeMin, RangeMax);
                    await CoreData.Add(random, 0, Delay, IsDebug, RefreshRequested);
                    Keys.Add(random);
                }
            }
        }

        public override bool IsEmpty()
        {
            return CoreData.IsEmpty;
        }

        public override async Task RemoveAsync(int key)
        {
            Keys.Remove(key);
            await CoreData.Remove(key, Delay, IsDebug, RefreshRequested);
            RefreshRequested?.Invoke(this, EventArgs.Empty);
        }
    }
}