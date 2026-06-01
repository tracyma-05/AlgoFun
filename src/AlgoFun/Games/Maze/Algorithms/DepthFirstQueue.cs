using AlgoFun.Infrastructures.Attributes;
using AlgoFun.Infrastructures.Exceptions;
using System.Drawing;

namespace AlgoFun.Games.Maze.Algorithms
{
    [KeyedService("DepthFirstQueue", typeof(INextQueue))]
    public class DepthFirstQueue : INextQueue
    {
        private readonly Stack<Point> _queue = new Stack<Point>();
        public void Add(Point item)
        {
            _queue.Push(item);
        }

        public bool IsEmpty() => Size() == 0;

        public Point Remove()
        {
            if (IsEmpty()) throw new BusinessException("There's no element to remove in Random Queue");
            return _queue.Pop();
        }

        public int Size() => _queue.Count;
    }
}