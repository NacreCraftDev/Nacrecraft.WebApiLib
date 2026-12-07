namespace Nacrecraft.WebApiLib;

// The server answered with an error status; Code is the server error code when the body had one
public sealed class NcwsException : Exception
{
    public NcwsException(int statusCode, string? code, string message)
        : base(message)
    {
        StatusCode = statusCode;
        Code = code;
    }

    public int StatusCode { get; }

    public string? Code { get; }
}
