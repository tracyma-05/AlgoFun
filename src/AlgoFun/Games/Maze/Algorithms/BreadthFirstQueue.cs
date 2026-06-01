using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Infrastructures.Exceptions;
using System.Drawing;

namespace AlgoFun.Games.Maze.Algorithms
{
    [KeyedService("BreadthFirstQueue", typeof(INextQueue))]
    public class BreadthFirstQueue : INextQueue
    {
        private readonly Queue<Point> _queue = new Queue<Point>();
        public void Add(Point item)
        {
            _queue.Enqueue(item);
        }

        public bool IsEmpty() => Size() == 0;

        public Point Remove()
        {
            if (IsEmpty()) throw new BusinessException("There's no element to remove in Random Queue");
            return _queue.Dequeue();
        }

        public int Size() => _queue.Count;
    }
}