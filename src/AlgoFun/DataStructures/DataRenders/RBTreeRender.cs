using AlgoFun.Extensions;
using Volo.Abp.DependencyInjection;
using AlgoFun.DataStructures.Visual;
using AlgoFun.Renders;
using AlgoFun.DataStructures.Models.RB;
using SkiaSharp;
using static AlgoFun.DataStructures.Visual.TreeLayoutHelper;

namespace AlgoFun.DataStructures.DataRenders
{
    public class RBTreeRender : LemonBaseRender<RBTree<int, int>>, ITransientDependency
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
            await CoreData.Add(key, 0, Delay, IsDebug, RefreshRequested);
        }

        public override async Task<bool> Contains(int key)
        {
            throw new NotImplementedException();
        }

        public override void DrawInCanvas(SKCanvas canvas, SKImageInfo info)
        {
            var root = CoreData.GetRoot();
            if (root == null) return;

            var queue = new Queue<RBTreeNode<int, int>>();
            queue.Enqueue(root);
            while (queue.Count > 0)
            {
                var node = queue.Dequeue();
                var drawNode = new LemonSKPoint
                {
                    X = node.X,
                    Y = node.Y,
                    Key = node.Key,
                    CircleColor = ConvertColor(node.Color),
                    LineColor = SKColors.Gray,
                    TextColor = SKColors.White,
                    HeightColor = SKColors.Blue
                };

                canvas.DrawLemonCircle(drawNode);
                if (node.Left != null)
                {
                    queue.Enqueue(node.Left);
                    var leftNode = new LemonSKPoint
                    {
                        X = node.Left.X,
                        Y = node.Left.Y,
                        Key = node.Left.Key,
                        CircleColor = ConvertColor(node.Left.Color),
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
                        CircleColor = ConvertColor(node.Right.Color),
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
                CoreData = new RBTree<int, int>();
                foreach (var item in Keys)
                {
                    await CoreData.Add(item, 0, Delay, IsDebug, RefreshRequested);
                }

                ReInit = false;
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

        public override Task RemoveAsync(int key)
        {
            throw new NotImplementedException();
        }

        private SKColor ConvertColor(RBTreeColor color)
        {
            switch (color)
            {
                case RBTreeColor.Red:
                    return SKColors.Red;
                case RBTreeColor.Black:
                    return SKColors.Black;
                case RBTreeColor.Debug:
                default:
                    return SKColors.Orange;
            }
        }
    }
}