using System.Drawing;

namespace AlgoFun.Games.Maze.Algorithms
{
    public interface INextQueue
    {
        void Add(Point item);

        Point Remove();

        int Size();

        bool IsEmpty();
    }
}