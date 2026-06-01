using System.Collections.Generic;

namespace AlgoFun.Sorts.Models
{
    public class SortStaticAnalysis
    {
        public string? Description { get; set; }

        public ComplexityAnalysis Complexity { get; set; }

        public string? ExampleCode { get; set; }

        public List<string> DataObjects { get; set; }
    }
}