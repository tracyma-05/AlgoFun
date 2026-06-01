using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Infrastructures.Exceptions;
using System.Drawing;

namespace AlgoFun.Games.Maze.Algorithms
{
    [KeyedService("RandomListQueue", typeof(INextQueue))]
    public class RandomListQueue : INextQueue
    {
        private readonly List<Point> _queue = new List<Point>();
        private readonly Random _random = new Random();

        public void Add(Point item)
        {
            _queue.Add(item);
        }

        public bool IsEmpty() => Size() == 0;

        public Point Remove()
        {
            if (IsEmpty()) throw new BusinessException("There's no element to remove in Random Queue");
            var randomIndex = _random.Next(Size());
            var element = _queue[randomIndex];
            _queue.RemoveAt(randomIndex);

            return element;
        }

        public int Size() => _queue.Count;
    }
}