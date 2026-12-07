using System.Text.Json;

namespace Nacrecraft.WebApiLib;

// Signed-in account as the api reports it; email and avatar are only present on the full profile
public sealed record NcwsUser(string? Id, string? UserName, string? Email = null, string? Avatar = null);

// One session probe; null User means the request had no valid cookie
public sealed record NcwsSession(NcwsUser? User);

// A password login either signs in or hands back a second-factor challenge
public sealed record NcwsLoginResult(
    NcwsUser? User,
    bool TotpRequired = false,
    string? Challenge = null,
    DateTimeOffset? ExpiresAt = null);

public sealed record NcwsProvider(string? Id, string? Name);

public sealed record NcwsHumanChallenge(string? Backend, bool Required, string? SiteKey);

public sealed record NcwsProfile(
    string? Id,
    string? UserName,
    string? Email,
    string? Avatar,
    DateTimeOffset? CreatedAt,
    bool IsDeveloper);

public sealed record NcwsTotpStatus(bool Enabled, bool Pending, int RecoveryCodesRemaining);

public sealed record NcwsTotpSetup(
    string? Secret,
    string? OtpauthUri,
    IReadOnlyList<string>? RecoveryCodes = null);

public sealed record NcwsIdentity(string? Id, string? Name, bool Linked, string? Login, DateTimeOffset? LinkedAt);

// The browser flow ticket: the returned url starts the oauth redirect
public sealed record NcwsBindTicket(string? Url, int ExpiresInSeconds);

public sealed record NcwsPublicProfile(
    string? Id,
    string? UserName,
    string? Avatar,
    DateTimeOffset? CreatedAt,
    bool IsDeveloper,
    bool Crowned);

public sealed record NcwsContributorIdentity(string? Source, string? ProfileUrl, string? AvatarUrl);

public sealed record NcwsContributor(
    string? Id,
    string? Name,
    string? AvatarUrl,
    string? ProfileUrl,
    string? Source,
    NcwsContributorIdentity? Secondary = null,
    bool Crowned = false);

public sealed record NcwsNotification(string? Id, string? Title, string? Body, DateTimeOffset? CreatedAt);

public sealed record NcwsNotificationList(
    int ReadSeconds,
    string? UserId,
    IReadOnlyList<NcwsNotification>? Notifications);

public sealed record NcwsModFile(
    string? Id,
    string? FileName,
    string? Sha512,
    long Size,
    string? ContentType,
    DateTimeOffset? CreatedAt);

public sealed record NcwsModVersion(
    string? Id,
    string? ProjectId,
    string? VersionNumber,
    string? ReleaseChannel,
    string? Changelog,
    bool RequiresModApi,
    IReadOnlyList<string>? GameVersions,
    IReadOnlyList<string>? LoaderVersions,
    JsonElement? Dependencies,
    DateTimeOffset? CreatedAt,
    NcwsModFile? File);

public sealed record NcwsModProject(
    string? Id,
    string? Name,
    string? Description,
    string? AuthorUid,
    string? AuthorName,
    int VersionCount,
    bool Published,
    bool HasIcon,
    long Downloads,
    DateTimeOffset? CreatedAt,
    DateTimeOffset? UpdatedAt);

public sealed record NcwsModSummary(
    string? Id,
    string? Name,
    string? Description,
    string? AuthorUid,
    string? AuthorName,
    int VersionCount,
    bool Published,
    bool HasIcon,
    long Downloads,
    string? LatestVersion,
    DateTimeOffset? UpdatedAt);

public sealed record NcwsModDetail(NcwsModProject? Project, IReadOnlyList<NcwsModVersion>? Versions);

public sealed record NcwsModSearch(IReadOnlyList<NcwsModSummary>? Mods);

// Hosted upload session: single mode carries the url, multipart mode carries the part geometry
public sealed record NcwsUploadTicket(
    string? SessionId,
    string? Mode,
    string? Key,
    long Size,
    string? Url,
    long PartSize,
    int PartCount,
    int PresignMinutes);

public sealed record NcwsIssue(
    long Id,
    string? Title,
    string? Description,
    string? Steps,
    string? Product,
    string? Severity,
    string? Status,
    string? Reporter,
    DateTimeOffset? CreatedAt);

// The list endpoint also reports the caller's grants and the server-defined product list
public sealed record NcwsIssueList(
    IReadOnlyList<NcwsIssue>? Issues,
    IReadOnlyList<string>? Products,
    NcwsUser? User,
    string? SiteUrl,
    string? LoginUrl,
    bool CanStatus,
    bool CanComment,
    bool CanDeleteComments,
    bool CanEdit,
    bool CanEditAny,
    bool CanDelete,
    bool IsDeveloper);

public sealed record NcwsIssueComment(
    long Id,
    long IssueId,
    string? Author,
    string? AuthorId,
    string? Body,
    bool Developer,
    DateTimeOffset? CreatedAt,
    bool Read);

public sealed record NcwsIssueComments(
    IReadOnlyList<NcwsIssueComment>? Comments,
    NcwsUser? User,
    bool CanModify,
    bool CanDeleteComments);
