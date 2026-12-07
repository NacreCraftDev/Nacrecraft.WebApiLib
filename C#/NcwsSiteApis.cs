namespace Nacrecraft.WebApiLib;

// Public member pages
public sealed class NcwsUsersApi
{
    private readonly NcwsTransport _transport;

    internal NcwsUsersApi(NcwsTransport transport) => _transport = transport;

    public Task<NcwsPublicProfile?> GetAsync(string userName, CancellationToken cancellationToken = default) =>
        _transport.GetAsync<NcwsPublicProfile>(
            $"/api/users/{Uri.EscapeDataString(userName)}",
            cancellationToken);

    public Task<Stream> OpenAvatarAsync(string userName, CancellationToken cancellationToken = default) =>
        _transport.OpenStreamAsync(
            $"/api/users/{Uri.EscapeDataString(userName)}/avatar",
            cancellationToken);
}

// Hand-picked contributor list with the derived avatar and profile links
public sealed class NcwsContributorsApi
{
    private readonly NcwsTransport _transport;

    internal NcwsContributorsApi(NcwsTransport transport) => _transport = transport;

    public async Task<IReadOnlyList<NcwsContributor>> ListAsync(CancellationToken cancellationToken = default)
    {
        var result = await _transport.GetAsync<ContributorsBody>("/api/contributors", cancellationToken);
        return result?.Contributors ?? [];
    }

    private sealed record ContributorsBody(IReadOnlyList<NcwsContributor>? Contributors);
}

// The site notification feed; ack clears an entry for the current device session
public sealed class NcwsNotificationsApi
{
    private readonly NcwsTransport _transport;

    internal NcwsNotificationsApi(NcwsTransport transport) => _transport = transport;

    // Null when the caller is not signed in
    public Task<NcwsNotificationList?> ListAsync(CancellationToken cancellationToken = default) =>
        _transport.GetOrNullOnUnauthorizedAsync<NcwsNotificationList>("/api/notifications", cancellationToken);

    // The user id comes from ListAsync; the server only confirms that recipient row
    public Task AckAsync(string notificationId, string userId, CancellationToken cancellationToken = default) =>
        _transport.PostAsync(
            $"/api/notifications/{Uri.EscapeDataString(notificationId)}/ack",
            new { userId },
            cancellationToken);
}
