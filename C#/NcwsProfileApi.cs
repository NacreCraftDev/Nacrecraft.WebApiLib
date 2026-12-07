using System.Text.Json;

namespace Nacrecraft.WebApiLib;

// The signed-in account: profile fields, linked identities, second factor and avatar
public sealed class NcwsProfileApi
{
    private readonly NcwsTransport _transport;

    internal NcwsProfileApi(NcwsTransport transport) => _transport = transport;

    public Task<NcwsProfile?> GetAsync(CancellationToken cancellationToken = default) =>
        _transport.GetAsync<NcwsProfile>("/api/profile", cancellationToken);

    public async Task<string?> SetNameAsync(string userName, CancellationToken cancellationToken = default)
    {
        var result = await _transport.PostAsync<NameBody>("/api/profile/name", new { userName }, cancellationToken);
        return result?.UserName;
    }

    // A data url in the same shapes the server accepts: png, jpeg, webp or gif
    public async Task<string?> SetAvatarAsync(string? avatar, CancellationToken cancellationToken = default)
    {
        var result = await _transport.PostAsync<AvatarBody>("/api/profile/avatar", new { avatar }, cancellationToken);
        return result?.Avatar;
    }

    // Pulls the avatar of a linked identity (github or modrinth)
    public async Task<string?> SyncAvatarAsync(string provider, CancellationToken cancellationToken = default)
    {
        var result = await _transport.PostAsync<AvatarBody>(
            "/api/profile/avatar/sync",
            new { provider },
            cancellationToken);
        return result?.Avatar;
    }

    public Task ChangePasswordAsync(
        string currentPassword,
        string newPassword,
        CancellationToken cancellationToken = default) =>
        _transport.PostAsync(
            "/api/profile/password",
            new { currentPassword, newPassword },
            cancellationToken);

    public Task SetThemeAsync(JsonElement theme, CancellationToken cancellationToken = default) =>
        _transport.PostAsync("/api/profile/theme", new { theme }, cancellationToken);

    public async Task<IReadOnlyList<NcwsIdentity>> GetIdentitiesAsync(CancellationToken cancellationToken = default)
    {
        var result = await _transport.GetAsync<IdentitiesBody>("/api/profile/identities", cancellationToken);
        return result?.Providers ?? [];
    }

    // The ticket url opens the provider page; the callback finishes on the website
    public Task<NcwsBindTicket?> StartIdentityBindAsync(string provider, CancellationToken cancellationToken = default) =>
        _transport.PostAsync<NcwsBindTicket>(
            $"/api/profile/identities/{Uri.EscapeDataString(provider)}/bind",
            new { },
            cancellationToken);

    public Task UnbindIdentityAsync(string provider, CancellationToken cancellationToken = default) =>
        _transport.DeleteAsync($"/api/profile/identities/{Uri.EscapeDataString(provider)}", cancellationToken);

    public Task<NcwsTotpStatus?> GetTotpStatusAsync(CancellationToken cancellationToken = default) =>
        _transport.GetAsync<NcwsTotpStatus>("/api/profile/totp", cancellationToken);

    public Task<NcwsTotpSetup?> StartTotpAsync(string password, CancellationToken cancellationToken = default) =>
        _transport.PostAsync<NcwsTotpSetup>("/api/profile/totp/start", new { password }, cancellationToken);

    // Returns the recovery codes exactly once
    public async Task<IReadOnlyList<string>> ConfirmTotpAsync(string code, CancellationToken cancellationToken = default)
    {
        var result = await _transport.PostAsync<ConfirmBody>("/api/profile/totp/confirm", new { code }, cancellationToken);
        return result?.RecoveryCodes ?? [];
    }

    public Task DisableTotpAsync(
        string password,
        string code,
        CancellationToken cancellationToken = default) =>
        _transport.PostAsync("/api/profile/totp/disable", new { password, code }, cancellationToken);

    private sealed record NameBody(string? UserName);
    private sealed record AvatarBody(string? Avatar);
    private sealed record IdentitiesBody(IReadOnlyList<NcwsIdentity>? Providers);
    private sealed record ConfirmBody(IReadOnlyList<string>? RecoveryCodes);
}
