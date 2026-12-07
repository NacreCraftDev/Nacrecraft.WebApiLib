using System.Net.Http.Json;
using System.Text.Json;

namespace Nacrecraft.WebApiLib;

// Public mod repository: browsing, downloads and the author publishing flow
public sealed class NcwsModsApi
{
    // Presigned urls point at storage; those requests carry no cookies, so one shared client is enough
    private static readonly HttpClient Direct = new();

    private readonly NcwsTransport _transport;

    internal NcwsModsApi(NcwsTransport transport) => _transport = transport;

    public async Task<IReadOnlyList<NcwsModSummary>> SearchAsync(
        string? query = null,
        CancellationToken cancellationToken = default)
    {
        var path = string.IsNullOrWhiteSpace(query)
            ? "/api/mods"
            : $"/api/mods?q={Uri.EscapeDataString(query.Trim())}";

        var result = await _transport.GetAsync<NcwsModSearch>(path, cancellationToken);
        return result?.Mods ?? [];
    }

    public Task<NcwsModDetail?> GetAsync(string projectId, CancellationToken cancellationToken = default) =>
        _transport.GetAsync<NcwsModDetail>($"/api/mods/{Uri.EscapeDataString(projectId)}", cancellationToken);

    public Task<NcwsModDetail?> GetByNameAsync(string name, CancellationToken cancellationToken = default) =>
        _transport.GetAsync<NcwsModDetail>(
            $"/api/mods/by-name/{Uri.EscapeDataString(name)}",
            cancellationToken);

    // Reads one field of a project without fetching the whole detail
    public async Task<JsonElement?> GetFieldAsync(
        string projectId,
        string field,
        CancellationToken cancellationToken = default)
    {
        var result = await _transport.GetAsync<FieldBody>(
            $"/api/mods/{Uri.EscapeDataString(projectId)}/field/{Uri.EscapeDataString(field)}",
            cancellationToken);
        return result?.Value;
    }

    public Task<Stream> OpenIconAsync(string projectId, CancellationToken cancellationToken = default) =>
        _transport.OpenStreamAsync($"/api/mods/{Uri.EscapeDataString(projectId)}/icon", cancellationToken);

    // The final download url: a storage presigned link or an external release asset
    public Task<Uri> GetFileUrlAsync(string versionId, CancellationToken cancellationToken = default) =>
        _transport.GetRedirectAsync(
            $"/api/mods/versions/{Uri.EscapeDataString(versionId)}/file",
            cancellationToken);

    public async Task<Stream> OpenFileAsync(string versionId, CancellationToken cancellationToken = default)
    {
        var url = await GetFileUrlAsync(versionId, cancellationToken);
        var response = await Direct.GetAsync(url, HttpCompletionOption.ResponseHeadersRead, cancellationToken);
        if (!response.IsSuccessStatusCode)
        {
            response.Dispose();
            throw new NcwsException((int)response.StatusCode, null, "The storage host rejected the download");
        }

        return await response.Content.ReadAsStreamAsync(cancellationToken);
    }

    public Task<NcwsModProject?> CreateProjectAsync(
        string name,
        string? description = null,
        CancellationToken cancellationToken = default) =>
        _transport.PostAsync<NcwsModProject>("/api/mods", new { name, description }, cancellationToken);

    // PATCH /api/mods/{id}; one field per call, the value keeps its json type
    public Task<NcwsModDetail?> UpdateFieldAsync(
        string projectId,
        string field,
        JsonElement value,
        CancellationToken cancellationToken = default) =>
        _transport.PatchAsync<NcwsModDetail>(
            $"/api/mods/{Uri.EscapeDataString(projectId)}",
            new { field, value },
            cancellationToken);

    public Task<NcwsModVersion?> CreateVersionAsync(
        string projectId,
        string versionNumber,
        string? versionName = null,
        string? releaseChannel = null,
        string? changelog = null,
        bool requiresModApi = false,
        IReadOnlyList<string>? gameVersions = null,
        IReadOnlyList<string>? loaderVersions = null,
        JsonElement? dependencies = null,
        CancellationToken cancellationToken = default) =>
        _transport.PostAsync<NcwsModVersion>(
            $"/api/mods/{Uri.EscapeDataString(projectId)}/versions",
            new
            {
                versionNumber,
                versionName,
                releaseChannel,
                changelog,
                requiresModApi,
                gameVersions = gameVersions ?? [],
                loaderVersions = loaderVersions ?? [],
                dependencies
            },
            cancellationToken);

    // Starts a hosted upload; the returned ticket says whether to use one PUT or multipart parts
    public Task<NcwsUploadTicket?> PrepareFileAsync(
        string versionId,
        long size,
        string contentType,
        string extension,
        CancellationToken cancellationToken = default) =>
        _transport.PostAsync<NcwsUploadTicket>(
            $"/api/mods/versions/{Uri.EscapeDataString(versionId)}/file",
            new { size, contentType, extension },
            cancellationToken);

    public async Task<Uri> GetFilePartUrlAsync(
        string versionId,
        int partNumber,
        CancellationToken cancellationToken = default)
    {
        var result = await _transport.GetAsync<PartBody>(
            $"/api/mods/versions/{Uri.EscapeDataString(versionId)}/file/parts/{partNumber}",
            cancellationToken);

        return result?.Url is { Length: > 0 } url
            ? new Uri(url)
            : throw new NcwsException(500, null, "The server returned no part url");
    }

    // Pushes the bytes straight to storage through the presigned urls
    public async Task UploadAsync(
        NcwsUploadTicket ticket,
        Stream content,
        string versionId,
        CancellationToken cancellationToken = default)
    {
        if (ticket.Mode == "single")
        {
            if (ticket.Url is not { Length: > 0 } url)
                throw new NcwsException(500, null, "The server returned no upload url");

            using var put = await Direct.PutAsync(url, new StreamContent(content), cancellationToken);
            if (!put.IsSuccessStatusCode)
                throw new NcwsException((int)put.StatusCode, null, "The storage host rejected the upload");
            return;
        }

        var buffer = new byte[ticket.PartSize];
        for (var part = 1; part <= ticket.PartCount; part++)
        {
            var read = await ReadFullAsync(content, buffer, cancellationToken);
            if (read == 0) throw new NcwsException(400, null, "The content ended before every part was sent");

            var partUrl = await GetFilePartUrlAsync(versionId, part, cancellationToken);
            using var body = new ByteArrayContent(buffer, 0, read);
            using var put = await Direct.PutAsync(partUrl, body, cancellationToken);
            if (!put.IsSuccessStatusCode)
                throw new NcwsException((int)put.StatusCode, null, $"Part {part} was rejected");
        }
    }

    public Task<NcwsModVersion?> CompleteFileAsync(string versionId, CancellationToken cancellationToken = default) =>
        _transport.PostAsync<NcwsModVersion>(
            $"/api/mods/versions/{Uri.EscapeDataString(versionId)}/file/complete",
            new { },
            cancellationToken);

    // Points the version at a file that lives outside the bucket, such as a github release asset
    public Task<NcwsModVersion?> RegisterExternalFileAsync(
        string versionId,
        string url,
        CancellationToken cancellationToken = default) =>
        _transport.PostAsync<NcwsModVersion>(
            $"/api/mods/versions/{Uri.EscapeDataString(versionId)}/file/external",
            new { url },
            cancellationToken);

    public Task AbortUploadAsync(string versionId, CancellationToken cancellationToken = default) =>
        _transport.DeleteAsync($"/api/mods/versions/{Uri.EscapeDataString(versionId)}/file", cancellationToken);

    public Task DeleteVersionAsync(string versionId, CancellationToken cancellationToken = default) =>
        _transport.DeleteAsync($"/api/mods/versions/{Uri.EscapeDataString(versionId)}", cancellationToken);

    private static async Task<int> ReadFullAsync(Stream source, byte[] buffer, CancellationToken cancellationToken)
    {
        var total = 0;
        while (total < buffer.Length)
        {
            var read = await source.ReadAsync(buffer.AsMemory(total), cancellationToken);
            if (read == 0) break;
            total += read;
        }

        return total;
    }

    private sealed record FieldBody(JsonElement? Value);
    private sealed record PartBody(string? Url);
}
