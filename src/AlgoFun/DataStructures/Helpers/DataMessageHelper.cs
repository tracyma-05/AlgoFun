using CommunityToolkit.Mvvm.Messaging;
using AlgoFun.DataStructures.Messages;

namespace AlgoFun.DataStructures.Helpers
{
    internal class DataMessageHelper
    {
        internal static void SendMessage(RenderType type, string message)
        {
            WeakReferenceMessenger.Default.Send(new RenderMessage
            {
                Type = type,
                Message = message
            });
        }
    }
}