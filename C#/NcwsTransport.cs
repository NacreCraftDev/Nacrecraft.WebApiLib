using System.Net;
using System.Net.Http.Json;
using System.Text.Json;
using System.Text.Json.Serialization;

namespace Nacrecraft.WebApiLib;

// Wire-level plumbing shared by every api class; never exposed directly
internal sealed class NcwsTransport
{
    internal static readonly JsonSerializerOptions Json = new(JsonSerializerDefaults.Web);

    private readonly HttpClient _http;
    private readonly bool _ownsHttp;

    public NcwsTransport(Uri baseAddress, HttpClient? httpClient)
    {
        BaseAddress = baseAddress;
        _ownsHttp = httpClient is null;
        _http = httpClient ?? new HttpClient(new HttpClientHandler { CookieContainer = new CookieContainer() });
        _http.BaseAddress = baseAddress;
    }

    public Uri BaseAddress { get; }

    public async Task<T?> GetAsync<T>(string path, CancellationToken cancellationToken)
    {
        using var response = await _http.GetAsync(path, cancellationToken);
        return await ReadAsync<T>(response, cancellationToken);
    }

    // A 401 on an endpoint that probes sign-in state answers null instead of throwing
    public async Task<T?> GetOrNullOnUnauthorizedAsync<T>(string path, CancellationToken cancellationToken)
    {
        using var response = await _http.GetAsync(path, cancellationToken);
        if (response.StatusCode == HttpStatusCode.Unauthorized) return default;
        return await ReadAsync<T>(response, cancellationToken);
    }

    public async Task<T?> PostAsync<T>(string path, object? body, CancellationToken cancellationToken)
    {
        using var response = await _http.PostAsJsonAsync(path, body, Json, cancellationToken);
        return await ReadAsync<T>(response, cancellationToken);
    }

    public async Task PostAsync(string path, object? body, CancellationToken cancellationToken)
    {
        using var response = await _http.PostAsJsonAsync(path, body, Json, cancellationToken);
        await ReadAsync<object>(response, cancellationToken);
    }

    public async Task DeleteAsync(string path, CancellationToken cancellationToken)
    {
        using var response = await _http.DeleteAsync(path, cancellationToken);
        await ReadAsync<object>(response, cancellationToken);
    }

    public async Task<T?> PatchAsync<T>(string path, object? body, CancellationToken cancellationToken)
    {
        using var content = JsonContent.Create(body, options: Json);
        using var response = await _http.PatchAsync(path, content, cancellationToken);
        return await ReadAsync<T>(response, cancellationToken);
    }

    // Returns the redirect target of a download endpoint without following it
    public async Task<Uri> GetRedirectAsync(string path, CancellationToken cancellationToken)
    {
        using var request = new HttpRequestMessage(HttpMethod.Get, path);
        using var response = await _http.SendAsync(request, HttpCompletionOption.ResponseHeadersRead, cancellationToken);

        if (response.StatusCode is HttpStatusCode.Redirect or HttpStatusCode.Found or HttpStatusCode.TemporaryRedirect)
        {
            return response.Headers.Location
                   ?? throw new NcwsException((int)response.StatusCode, null, "The server returned no location");
        }

        await ReadAsync<object>(response, cancellationToken);
        throw new NcwsException((int)response.StatusCode, null, "The download endpoint did not redirect");
    }

    // Streams a file response; the caller owns the returned stream
    public async Task<Stream> OpenStreamAsync(string path, CancellationToken cancellationToken)
    {
        var request = new HttpRequestMessage(HttpMethod.Get, path);
        var response = await _http.SendAsync(request, HttpCompletionOption.ResponseHeadersRead, cancellationToken);
        if (!response.IsSuccessStatusCode)
        {
            var error = await ReadErrorAsync(response, cancellationToken);
            response.Dispose();
            throw error;
        }

        return new OwnedStream(await response.Content.ReadAsStreamAsync(cancellationToken), response);
    }

    private static async Task<T?> ReadAsync<T>(HttpResponseMessage response, CancellationToken cancellationToken)
    {
        if (!response.IsSuccessStatusCode)
            throw await ReadErrorAsync(response, cancellationToken);

        if (typeof(T) == typeof(object) || response.Content.Headers.ContentLength == 0)
            return default;

        return await response.Content.ReadFromJsonAsync<T>(Json, cancellationToken);
    }

    private static async Task<NcwsException> ReadErrorAsync(
        HttpResponseMessage response,
        CancellationToken cancellationToken)
    {
        string? code = null;
        string message = response.ReasonPhrase ?? $"HTTP {(int)response.StatusCode}";

        try
        {
            var body = await response.Content.ReadFromJsonAsync<ErrorBody>(Json, cancellationToken);
            if (body is not null)
            {
                code = body.Code;
                if (!string.IsNullOrWhiteSpace(body.Message)) message = body.Message;
            }
        }
        catch
        {
            // A non JSON error body keeps the status line as the message
        }

        return new NcwsException((int)response.StatusCode, code, message);
    }

    public void Dispose()
    {
        if (_ownsHttp) _http.Dispose();
    }

    private sealed record ErrorBody(string? Code, string? Message);

    // Disposing the stream releases the underlying response as well
    private sealed class OwnedStream(Stream inner, HttpResponseMessage response) : Stream
    {
        public override bool CanRead => inner.CanRead;
        public override bool CanSeek => false;
        public override bool CanWrite => false;
        public override long Length => throw new NotSupportedException();

        public override long Position
        {
            get => throw new NotSupportedException();
            set => throw new NotSupportedException();
        }

        public override int Read(byte[] buffer, int offset, int count) => inner.Read(buffer, offset, count);
        public override ValueTask<int> ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken = default) =>
            inner.ReadAsync(buffer, cancellationToken);

        public override Task<int> ReadAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken) =>
            inner.ReadAsync(buffer, offset, count, cancellationToken);

        public override void Flush() { }
        public override long Seek(long offset, SeekOrigin origin) => throw new NotSupportedException();
        public override void SetLength(long value) => throw new NotSupportedException();
        public override void Write(byte[] buffer, int offset, int count) => throw new NotSupportedException();

        protected override void Dispose(bool disposing)
        {
            if (disposing)
            {
                inner.Dispose();
                response.Dispose();
            }

            base.Dispose(disposing);
        }
    }
}
