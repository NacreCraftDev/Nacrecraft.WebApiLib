// Type declarations for nacrecraft-webapi.

export interface NcwsUser {
  id: string;
  userName: string;
  email?: string | null;
  avatar?: string | null;
}

export interface NcwsLoginResult {
  user?: NcwsUser | null;
  totpRequired?: boolean;
  challenge?: string | null;
  expiresAt?: string | null;
}

export interface NcwsProvider {
  id: string;
  name: string;
}

export interface NcwsHumanChallenge {
  backend?: string;
  required: boolean;
  siteKey?: string | null;
}

export interface NcwsProfile {
  id: string;
  userName: string;
  email: string;
  avatar: string | null;
  theme?: unknown;
  createdAt: string;
  isDeveloper: boolean;
}

export interface NcwsTotpStatus {
  enabled: boolean;
  pending: boolean;
  recoveryCodesRemaining: number;
}

export interface NcwsTotpSetup {
  secret: string;
  otpauthUri: string;
  recoveryCodes?: string[] | null;
}

export interface NcwsIdentity {
  id: string;
  name: string;
  linked: boolean;
  login?: string | null;
  linkedAt?: string | null;
}

export interface NcwsBindTicket {
  url: string;
  expiresInSeconds: number;
}

export interface NcwsPublicProfile {
  id: string;
  userName: string;
  avatar: string | null;
  createdAt: string;
  isDeveloper: boolean;
  crowned: boolean;
}

export interface NcwsContributorIdentity {
  source: 'account' | 'github';
  profileUrl: string | null;
  avatarUrl: string | null;
}

export interface NcwsContributor {
  id: string;
  name: string;
  avatarUrl: string | null;
  profileUrl: string | null;
  source: 'account' | 'github' | 'name';
  secondary?: NcwsContributorIdentity | null;
  crowned?: boolean;
}

export interface NcwsNotification {
  id: string;
  title: string;
  body: string;
  createdAt: string;
}

export interface NcwsNotificationList {
  readSeconds: number;
  userId: string;
  notifications: NcwsNotification[];
}

export interface NcwsModFile {
  id: string;
  fileName: string;
  sha512: string;
  size: number;
  contentType: string;
  createdAt: string;
}

export interface NcwsModVersion {
  id: string;
  projectId: string;
  versionNumber: string;
  versionName?: string | null;
  releaseChannel: string;
  changelog?: string | null;
  requiresModApi: boolean;
  gameVersions: string[];
  loaderVersions?: string[] | null;
  dependencies?: unknown;
  createdAt: string;
  updatedAt: string;
  file: NcwsModFile | null;
}

export interface NcwsModProject {
  id: string;
  name: string;
  description: string;
  authorUid: string;
  authorName: string;
  versionCount: number;
  published: boolean;
  reviewed?: boolean;
  hasIcon: boolean;
  downloads: number;
  createdAt: string;
  updatedAt: string;
}

export interface NcwsModSummary {
  id: string;
  name: string;
  description: string;
  authorUid: string;
  authorName: string;
  versionCount: number;
  published: boolean;
  hasIcon: boolean;
  downloads: number;
  latestVersion: string | null;
  updatedAt: string;
}

export interface NcwsModDetail {
  project: NcwsModProject;
  versions: NcwsModVersion[];
}

export interface NcwsUploadTicket {
  sessionId: string;
  mode: 'single' | 'multipart';
  key: string;
  size: number;
  url: string | null;
  partSize: number;
  partCount: number;
  presignMinutes: number;
}

export interface NcwsIssue {
  id: number;
  title: string;
  description: string;
  steps: string;
  product: string;
  severity: string;
  status: string;
  reporter: string;
  createdAt: string;
}

export interface NcwsIssueList {
  issues: NcwsIssue[];
  products: string[];
  user: { id: string; userName: string } | null;
  siteUrl: string;
  loginUrl: string;
  canStatus: boolean;
  canComment: boolean;
  canDeleteComments: boolean;
  canEdit: boolean;
  canEditAny: boolean;
  canDelete: boolean;
  isDeveloper: boolean;
}

export interface NcwsIssueComment {
  id: number;
  issueId: number;
  author: string;
  authorId: string;
  body: string;
  developer: boolean;
  createdAt: string;
  read: boolean;
}

export interface NcwsIssueComments {
  comments: NcwsIssueComment[];
  user: { id: string; userName: string } | null;
  canModify: boolean;
  canDeleteComments: boolean;
}

export interface NcwsIssueDraft {
  title: string;
  description: string;
  steps?: string | null;
  product?: string | null;
  contact?: string | null;
  severity?: string | null;
}

export class NcwsError extends Error {
  statusCode: number;
  code?: string;
}

export class AuthApi {
  getSessionUser(): Promise<NcwsUser | null>;
  logout(): Promise<null>;
  login(account: string, password: string, rememberMe?: boolean): Promise<NcwsLoginResult | null>;
  loginWithTotp(challenge: string, code: string): Promise<NcwsLoginResult | null>;
  getProviders(): Promise<NcwsProvider[]>;
  getOAuthUrl(provider: string, bindCode?: string): string;
  getHumanChallenge(): Promise<NcwsHumanChallenge | null>;
  register(email: string, userName: string, password: string, challengeAnswer?: string | null): Promise<null>;
  verifyEmail(token: string): Promise<null>;
  requestPasswordReset(email: string, challengeAnswer?: string | null): Promise<null>;
  resetPassword(token: string, password: string): Promise<null>;
}

export class ProfileApi {
  get(): Promise<NcwsProfile | null>;
  setName(userName: string): Promise<string | null>;
  setAvatar(avatar: string | null): Promise<string | null>;
  syncAvatar(provider: string): Promise<string | null>;
  changePassword(currentPassword: string, newPassword: string): Promise<null>;
  setTheme(theme: unknown): Promise<null>;
  getIdentities(): Promise<NcwsIdentity[]>;
  startIdentityBind(provider: string): Promise<NcwsBindTicket | null>;
  unbindIdentity(provider: string): Promise<null>;
  getTotpStatus(): Promise<NcwsTotpStatus | null>;
  startTotp(password: string): Promise<NcwsTotpSetup | null>;
  confirmTotp(code: string): Promise<string[]>;
  disableTotp(password: string, code: string): Promise<null>;
}

export class ModsApi {
  search(query?: string): Promise<NcwsModSummary[]>;
  get(projectId: string): Promise<NcwsModDetail | null>;
  getByName(name: string): Promise<NcwsModDetail | null>;
  getField(projectId: string, field: string): Promise<unknown>;
  openIcon(projectId: string): Promise<ReadableStream<Uint8Array> | null>;
  getFileUrl(versionId: string): Promise<string>;
  openFile(versionId: string): Promise<ReadableStream<Uint8Array> | null>;
  createProject(name: string, description?: string): Promise<NcwsModProject | null>;
  updateField(projectId: string, field: string, value: unknown): Promise<NcwsModDetail | null>;
  createVersion(projectId: string, version: string, options?: {
    versionName?: string | null;
    releaseChannel?: string | null;
    changelog?: string | null;
    requiresModApi?: boolean;
    gameVersions?: string[];
    loaderVersions?: string[];
    dependencies?: unknown;
  }): Promise<NcwsModVersion | null>;
  prepareFile(versionId: string, size: number, contentType: string, extension: string): Promise<NcwsUploadTicket | null>;
  getFilePartUrl(versionId: string, partNumber: number): Promise<string>;
  upload(ticket: NcwsUploadTicket, data: Uint8Array | ReadableStream<Uint8Array>, versionId: string): Promise<void>;
  completeFile(versionId: string): Promise<NcwsModVersion | null>;
  registerExternalFile(versionId: string, url: string): Promise<NcwsModVersion | null>;
  abortUpload(versionId: string): Promise<null>;
  deleteVersion(versionId: string): Promise<null>;
}

export class IssuesApi {
  list(): Promise<NcwsIssueList | null>;
  submit(issue: NcwsIssueDraft, challengeAnswer?: string | null): Promise<number>;
  setStatus(issueId: number, status: 'open' | 'closed'): Promise<null>;
  edit(issueId: number, issue: NcwsIssueDraft): Promise<null>;
  remove(issueId: number): Promise<null>;
  listComments(issueId: number): Promise<NcwsIssueComments | null>;
  comment(issueId: number, body: string): Promise<number>;
  markRead(issueId: number): Promise<null>;
  deleteComment(commentId: number): Promise<null>;
}

export class UsersApi {
  get(userName: string): Promise<NcwsPublicProfile | null>;
  openAvatar(userName: string): Promise<ReadableStream<Uint8Array> | null>;
}

export class ContributorsApi {
  list(): Promise<NcwsContributor[]>;
}

export class NotificationsApi {
  list(): Promise<NcwsNotificationList | null>;
  ack(notificationId: string, userId: string): Promise<null>;
}

export class NcwsClient {
  constructor(baseUrl?: string);
  readonly baseUrl: string;
  readonly auth: AuthApi;
  readonly profile: ProfileApi;
  readonly mods: ModsApi;
  readonly issues: IssuesApi;
  readonly users: UsersApi;
  readonly contributors: ContributorsApi;
  readonly notifications: NotificationsApi;
  setSessionCookie(cookie: string): void;
}
