namespace AlgoFun.Sorts.Models
{
    public class ComplexityAnalysis
    {
        public ComplexityType Average { get; set; }

        public ComplexityType Best { get; set; }

        public ComplexityType Worst { get; set; }

        public ComplexityType Space { get; set; }

        public OrderType OrderType { get; set; }

        public bool IsStable { get; set; }
    }
}