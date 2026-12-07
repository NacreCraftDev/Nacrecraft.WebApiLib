namespace Nacrecraft.WebApiLib;

// Sign-in, registration, password recovery and oauth helpers
public sealed class NcwsAuthApi
{
    private readonly NcwsTransport _transport;

    internal NcwsAuthApi(NcwsTransport transport) => _transport = transport;

    // Null when the client holds no valid session cookie
    public async Task<NcwsUser?> GetSessionUserAsync(CancellationToken cancellationToken = default)
    {
        var session = await _transport.GetOrNullOnUnauthorizedAsync<NcwsSession>("/api/session", cancellationToken);
        return session?.User;
    }

    public Task LogoutAsync(CancellationToken cancellationToken = default) =>
        _transport.PostAsync("/api/logout", null, cancellationToken);

    public async Task<NcwsLoginResult> LoginAsync(
        string account,
        string password,
        bool rememberMe = false,
        CancellationToken cancellationToken = default)
    {
        var result = await _transport.PostAsync<LoginBody>(
            "/api/login",
            new { account, password, rememberMe },
            cancellationToken);

        return result is null
            ? new NcwsLoginResult(null)
            : new NcwsLoginResult(result.User, result.TotpRequired, result.Challenge, result.ExpiresAt);
    }

    public async Task<NcwsLoginResult> LoginWithTotpAsync(
        string challenge,
        string code,
        CancellationToken cancellationToken = default)
    {
        var result = await _transport.PostAsync<LoginBody>(
            "/api/login/totp",
            new { challenge, code },
            cancellationToken);

        return result is null
            ? new NcwsLoginResult(null)
            : new NcwsLoginResult(result.User, result.TotpRequired, result.Challenge, result.ExpiresAt);
    }

    public async Task<IReadOnlyList<NcwsProvider>> GetProvidersAsync(CancellationToken cancellationToken = default)
    {
        var result = await _transport.GetAsync<ProvidersBody>("/api/auth/providers", cancellationToken);
        return result?.Providers ?? [];
    }

    // The browser flow url; the client never follows it server side
    public Uri GetOAuthUrl(string provider, string? bindCode = null)
    {
        var suffix = string.IsNullOrEmpty(bindCode) ? string.Empty : $"?bind={Uri.EscapeDataString(bindCode)}";
        return new Uri(_transport.BaseAddress, $"/api/auth/{Uri.EscapeDataString(provider)}{suffix}");
    }

    public Task<NcwsHumanChallenge?> GetHumanChallengeAsync(CancellationToken cancellationToken = default) =>
        _transport.GetAsync<NcwsHumanChallenge>("/api/verify/challenge", cancellationToken);

    // Returns the new issue id is not applicable here; registration answers 202 on success
    public Task RegisterAsync(
        string email,
        string userName,
        string password,
        string? challengeAnswer,
        CancellationToken cancellationToken = default) =>
        _transport.PostAsync(
            "/api/register",
            new { email, userName, password, challengeId = string.Empty, challengeAnswer },
            cancellationToken);

    public Task VerifyEmailAsync(string token, CancellationToken cancellationToken = default) =>
        _transport.PostAsync("/api/register/verify", new { token }, cancellationToken);

    public Task RequestPasswordResetAsync(
        string email,
        string? challengeAnswer,
        CancellationToken cancellationToken = default) =>
        _transport.PostAsync(
            "/api/password/forgot",
            new { email, challengeId = string.Empty, challengeAnswer },
            cancellationToken);

    public Task ResetPasswordAsync(string token, string password, CancellationToken cancellationToken = default) =>
        _transport.PostAsync("/api/password/reset", new { token, password }, cancellationToken);

    private sealed record LoginBody(
        NcwsUser? User,
        bool TotpRequired,
        string? Challenge,
        DateTimeOffset? ExpiresAt);

    private sealed record ProvidersBody(IReadOnlyList<NcwsProvider>? Providers);
}
