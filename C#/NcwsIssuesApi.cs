using System.Net.Http.Json;
using System.Text.Json;

namespace Nacrecraft.WebApiLib;

// Issue tracker: list and file reports, comments and the per-viewer read state
public sealed class NcwsIssuesApi
{
    private readonly NcwsTransport _transport;

    internal NcwsIssuesApi(NcwsTransport transport) => _transport = transport;

    // The list also carries the caller's grants and the product list
    public Task<NcwsIssueList?> ListAsync(CancellationToken cancellationToken = default) =>
        _transport.GetAsync<NcwsIssueList>("/api/issues", cancellationToken);

    // Returns the new issue id; the report needs a turnstile answer when the server asks for one
    public async Task<long> SubmitAsync(
        string title,
        string description,
        string? steps = null,
        string? product = null,
        string? contact = null,
        string? severity = null,
        string? challengeAnswer = null,
        CancellationToken cancellationToken = default)
    {
        var result = await _transport.PostAsync<SubmitBody>(
            "/api/issues/submit",
            new { title, description, steps, product, contact, severity, challengeAnswer },
            cancellationToken);

        return result?.Id ?? 0;
    }

    public Task SetStatusAsync(long issueId, string status, CancellationToken cancellationToken = default) =>
        _transport.PostAsync("/api/issues/status", new { id = issueId, status }, cancellationToken);

    public Task EditAsync(
        long issueId,
        string title,
        string description,
        string? steps = null,
        string? product = null,
        string? contact = null,
        string? severity = null,
        CancellationToken cancellationToken = default) =>
        _transport.PostAsync(
            "/api/issues/edit",
            new { id = issueId, title, description, steps, product, contact, severity },
            cancellationToken);

    public Task DeleteAsync(long issueId, CancellationToken cancellationToken = default) =>
        _transport.PostAsync("/api/issues/delete", new { id = issueId }, cancellationToken);

    public Task<NcwsIssueComments?> ListCommentsAsync(long issueId, CancellationToken cancellationToken = default) =>
        _transport.GetAsync<NcwsIssueComments>($"/api/issues/comments?issueId={issueId}", cancellationToken);

    public async Task<long> CommentAsync(long issueId, string body, CancellationToken cancellationToken = default)
    {
        var result = await _transport.PostAsync<CommentBody>(
            "/api/issues/comments",
            new { issueId, body },
            cancellationToken);
        return result?.Id ?? 0;
    }

    // Marks every comment of the issue read for the caller and confirms its notification
    public Task MarkReadAsync(long issueId, CancellationToken cancellationToken = default) =>
        _transport.PostAsync("/api/issues/comments/read", new { issueId }, cancellationToken);

    public Task DeleteCommentAsync(long commentId, CancellationToken cancellationToken = default) =>
        _transport.DeleteAsync($"/api/issues/comments/{commentId}", cancellationToken);

    private sealed record SubmitBody(long Id);
    private sealed record CommentBody(long Id);
}
