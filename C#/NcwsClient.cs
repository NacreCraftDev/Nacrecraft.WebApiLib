namespace Nacrecraft.WebApiLib;

// One entry point for the whole api: every capability hangs off a strongly typed surface,
// while the transport, cookies and json handling stay internal
public sealed class NcwsClient : IDisposable
{
    public const string DefaultBaseUrl = "https://api.nacrecraft.dpdns.org";

    private readonly NcwsTransport _transport;
    private readonly bool _ownsTransport;

    public NcwsClient(string baseUrl = DefaultBaseUrl, HttpClient? httpClient = null)
    {
        var address = new Uri(baseUrl.TrimEnd('/') + "/", UriKind.Absolute);
        _ownsTransport = httpClient is null;
        _transport = new NcwsTransport(address, httpClient);

        Auth = new NcwsAuthApi(_transport);
        Profile = new NcwsProfileApi(_transport);
        Mods = new NcwsModsApi(_transport);
        Issues = new NcwsIssuesApi(_transport);
        Users = new NcwsUsersApi(_transport);
        Contributors = new NcwsContributorsApi(_transport);
        Notifications = new NcwsNotificationsApi(_transport);
    }

    public NcwsAuthApi Auth { get; }

    public NcwsProfileApi Profile { get; }

    public NcwsModsApi Mods { get; }

    public NcwsIssuesApi Issues { get; }

    public NcwsUsersApi Users { get; }

    public NcwsContributorsApi Contributors { get; }

    public NcwsNotificationsApi Notifications { get; }

    public Uri BaseAddress => _transport.BaseAddress;

    public void Dispose()
    {
        if (_ownsTransport) _transport.Dispose();
    }
}
