using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Infrastructures.Exceptions;
using System.Drawing;

namespace AlgoFun.Games.Maze.Algorithms
{

    [KeyedService("RandomLinkedListQueue", typeof(INextQueue))]
    public class RandomLinkedListQueue : INextQueue
    {
        private readonly LinkedList<Point> _queue = new LinkedList<Point>();
        private readonly Random _random = new Random();

        public void Add(Point item)
        {
            if (_random.NextDouble() < 0.5)
            {
                _queue.AddFirst(item);
            }
            else
            {
                _queue.AddLast(item);
            }
        }

        public bool IsEmpty() => Size() == 0;

        public Point Remove()
        {
            if (IsEmpty()) throw new BusinessException("There's no element to remove in Random Queue");
            if (_random.NextDouble() < 0.5)
            {
                var element = _queue.First;
                _queue.RemoveFirst();
                return element.Value;
            }
            else
            {
                var element = _queue.Last;
                _queue.RemoveLast();
                return element.Value;
            }
        }

        public int Size() => _queue.Count;
    }
}