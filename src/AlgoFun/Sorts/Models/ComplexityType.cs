using System.ComponentModel;

namespace AlgoFun.Sorts.Models
{
    public enum ComplexityType
    {
        [Description("O(1)")]
        O1,
        [Description("O(logn)")]
        OLOGN,
        [Description("O(n)")]
        ON,
        [Description("O(nlogn)")]
        ONLOGN,
        [Description("O(N^2)")]
        ON2,
        [Description("O(N^3)")]
        ON3,
        [Description("O(N^K)")]
        ONK,
        [Description("O(2^N)")]
        O2N
    }
}