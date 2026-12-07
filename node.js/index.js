// Official NacreCraft Web API client. Every capability hangs off a typed surface;
// the transport, cookie handling and error mapping stay private to this module.

const DEFAULT_BASE_URL = 'https://api.nacrecraft.dpdns.org';

// The server answered with an error status; code is the server error code when present
export class NcwsError extends Error {
  constructor(statusCode, code, message) {
    super(message);
    this.name = 'NcwsError';
    this.statusCode = statusCode;
    this.code = code;
  }
}

class Transport {
  #baseUrl;
  #cookie = '';

  constructor(baseUrl) {
    this.#baseUrl = baseUrl.replace(/\/+$/, '');
  }

  get baseUrl() {
    return this.#baseUrl;
  }

  setCookie(cookie) {
    this.#cookie = cookie;
  }

  // fetch keeps no cookie jar, so the session cookies are carried by hand
  #storeCookies(response) {
    const raw = typeof response.headers.getSetCookie === 'function'
      ? response.headers.getSetCookie()
      : (response.headers.get('set-cookie') ? [response.headers.get('set-cookie')] : []);

    const parts = [];
    for (const entry of raw) {
      const first = entry.split(';')[0];
      const name = first.split('=')[0].trim().toLowerCase();
      if (name === 'nc_session' || name === 'nc_remember') parts.push(first);
    }

    if (parts.length > 0) this.#cookie = parts.join('; ');
  }

  #url(path) {
    return `${this.#baseUrl}${path}`;
  }

  #headers(extra = {}) {
    const headers = { Accept: 'application/json', ...extra };
    if (this.#cookie) headers.Cookie = this.#cookie;
    return headers;
  }

  async #read(response, allowNull) {
    this.#storeCookies(response);

    if (allowNull && response.status === 401) return null;

    if (!response.ok) {
      let code;
      let message = response.statusText || `HTTP ${response.status}`;
      try {
        const body = await response.json();
        if (body) {
          code = body.code;
          if (body.message) message = body.message;
        }
      } catch {
        // Non json error bodies keep the status line
      }
      throw new NcwsError(response.status, code, message);
    }

    if (response.status === 204 || response.headers.get('content-length') === '0') return null;
    const text = await response.text();
    return text ? JSON.parse(text) : null;
  }

  async get(path, allowNull = false) {
    const response = await fetch(this.#url(path), { headers: this.#headers() });
    return this.#read(response, allowNull);
  }

  async post(path, body) {
    const response = await fetch(this.#url(path), {
      method: 'POST',
      headers: this.#headers({ 'Content-Type': 'application/json' }),
      body: JSON.stringify(body ?? {})
    });
    return this.#read(response);
  }

  async patch(path, body) {
    const response = await fetch(this.#url(path), {
      method: 'PATCH',
      headers: this.#headers({ 'Content-Type': 'application/json' }),
      body: JSON.stringify(body ?? {})
    });
    return this.#read(response);
  }

  async delete(path) {
    const response = await fetch(this.#url(path), {
      method: 'DELETE',
      headers: this.#headers()
    });
    return this.#read(response);
  }

  // Returns the storage url behind a download endpoint
  async redirectUrl(path) {
    const response = await fetch(this.#url(path), {
      headers: this.#headers(),
      redirect: 'manual'
    });

    if (response.status >= 300 && response.status < 400) {
      const location = response.headers.get('location');
      if (!location) throw new NcwsError(response.status, undefined, 'The server returned no location');
      return new URL(location, this.#baseUrl).toString();
    }

    await this.#read(response);
    throw new NcwsError(response.status, undefined, 'The download endpoint did not redirect');
  }

  // Streams a file response; the caller owns the returned stream
  async stream(path) {
    const response = await fetch(this.#url(path), { headers: this.#headers() });
    if (!response.ok) await this.#read(response);
    return response.body;
  }
}

class AuthApi {
  #t;

  constructor(transport) {
    this.#t = transport;
  }

  async getSessionUser() {
    const session = await this.#t.get('/api/session', true);
    return session?.user ?? null;
  }

  logout() {
    return this.#t.post('/api/logout');
  }

  login(account, password, rememberMe = false) {
    return this.#t.post('/api/login', { account, password, rememberMe });
  }

  loginWithTotp(challenge, code) {
    return this.#t.post('/api/login/totp', { challenge, code });
  }

  async getProviders() {
    const result = await this.#t.get('/api/auth/providers');
    return result?.providers ?? [];
  }

  // The browser flow url; the client never follows it
  getOAuthUrl(provider, bindCode) {
    const suffix = bindCode ? `?bind=${encodeURIComponent(bindCode)}` : '';
    return `${this.#t.baseUrl}/api/auth/${encodeURIComponent(provider)}${suffix}`;
  }

  getHumanChallenge() {
    return this.#t.get('/api/verify/challenge');
  }

  register(email, userName, password, challengeAnswer) {
    return this.#t.post('/api/register', {
      email,
      userName,
      password,
      challengeId: '',
      challengeAnswer
    });
  }

  verifyEmail(token) {
    return this.#t.post('/api/register/verify', { token });
  }

  requestPasswordReset(email, challengeAnswer) {
    return this.#t.post('/api/password/forgot', {
      email,
      challengeId: '',
      challengeAnswer
    });
  }

  resetPassword(token, password) {
    return this.#t.post('/api/password/reset', { token, password });
  }
}

class ProfileApi {
  #t;

  constructor(transport) {
    this.#t = transport;
  }

  get() {
    return this.#t.get('/api/profile');
  }

  async setName(userName) {
    const result = await this.#t.post('/api/profile/name', { userName });
    return result?.userName ?? null;
  }

  async setAvatar(avatar) {
    const result = await this.#t.post('/api/profile/avatar', { avatar });
    return result?.avatar ?? null;
  }

  async syncAvatar(provider) {
    const result = await this.#t.post('/api/profile/avatar/sync', { provider });
    return result?.avatar ?? null;
  }

  changePassword(currentPassword, newPassword) {
    return this.#t.post('/api/profile/password', { currentPassword, newPassword });
  }

  setTheme(theme) {
    return this.#t.post('/api/profile/theme', { theme });
  }

  async getIdentities() {
    const result = await this.#t.get('/api/profile/identities');
    return result?.providers ?? [];
  }

  startIdentityBind(provider) {
    return this.#t.post(`/api/profile/identities/${encodeURIComponent(provider)}/bind`, {});
  }

  unbindIdentity(provider) {
    return this.#t.delete(`/api/profile/identities/${encodeURIComponent(provider)}`);
  }

  getTotpStatus() {
    return this.#t.get('/api/profile/totp');
  }

  startTotp(password) {
    return this.#t.post('/api/profile/totp/start', { password });
  }

  async confirmTotp(code) {
    const result = await this.#t.post('/api/profile/totp/confirm', { code });
    return result?.recoveryCodes ?? [];
  }

  disableTotp(password, code) {
    return this.#t.post('/api/profile/totp/disable', { password, code });
  }
}

class ModsApi {
  #t;

  constructor(transport) {
    this.#t = transport;
  }

  async search(query) {
    const path = query ? `/api/mods?q=${encodeURIComponent(query)}` : '/api/mods';
    const result = await this.#t.get(path);
    return result?.mods ?? [];
  }

  get(projectId) {
    return this.#t.get(`/api/mods/${encodeURIComponent(projectId)}`);
  }

  getByName(name) {
    return this.#t.get(`/api/mods/by-name/${encodeURIComponent(name)}`);
  }

  async getField(projectId, field) {
    const result = await this.#t.get(
      `/api/mods/${encodeURIComponent(projectId)}/field/${encodeURIComponent(field)}`
    );
    return result?.value ?? null;
  }

  openIcon(projectId) {
    return this.#t.stream(`/api/mods/${encodeURIComponent(projectId)}/icon`);
  }

  // The final download url: a storage presigned link or an external release asset
  getFileUrl(versionId) {
    return this.#t.redirectUrl(`/api/mods/versions/${encodeURIComponent(versionId)}/file`);
  }

  async openFile(versionId) {
    const url = await this.getFileUrl(versionId);
    const response = await fetch(url);
    if (!response.ok) throw new NcwsError(response.status, undefined, 'The storage host rejected the download');
    return response.body;
  }

  createProject(name, description) {
    return this.#t.post('/api/mods', { name, description });
  }

  updateField(projectId, field, value) {
    return this.#t.patch(`/api/mods/${encodeURIComponent(projectId)}`, { field, value });
  }

  createVersion(projectId, version, options = {}) {
    return this.#t.post(`/api/mods/${encodeURIComponent(projectId)}/versions`, {
      versionNumber: version,
      versionName: options.versionName ?? null,
      releaseChannel: options.releaseChannel ?? null,
      changelog: options.changelog ?? null,
      requiresModApi: options.requiresModApi ?? false,
      gameVersions: options.gameVersions ?? [],
      loaderVersions: options.loaderVersions ?? [],
      dependencies: options.dependencies ?? null
    });
  }

  prepareFile(versionId, size, contentType, extension) {
    return this.#t.post(`/api/mods/versions/${encodeURIComponent(versionId)}/file`, {
      size,
      contentType,
      extension
    });
  }

  async getFilePartUrl(versionId, partNumber) {
    const result = await this.#t.get(
      `/api/mods/versions/${encodeURIComponent(versionId)}/file/parts/${partNumber}`
    );
    if (!result?.url) throw new NcwsError(500, undefined, 'The server returned no part url');
    return result.url;
  }

  // Pushes bytes straight to storage through the presigned urls
  async upload(ticket, data, versionId) {
    const bytes = data instanceof Uint8Array ? data : new Uint8Array(await new Response(data).arrayBuffer());

    if (ticket.mode === 'single') {
      if (!ticket.url) throw new NcwsError(500, undefined, 'The server returned no upload url');
      const put = await fetch(ticket.url, { method: 'PUT', body: bytes });
      if (!put.ok) throw new NcwsError(put.status, undefined, 'The storage host rejected the upload');
      return;
    }

    for (let part = 1; part <= ticket.partCount; part += 1) {
      const start = (part - 1) * ticket.partSize;
      const chunk = bytes.subarray(start, Math.min(start + ticket.partSize, bytes.length));
      const partUrl = await this.getFilePartUrl(versionId, part);
      const put = await fetch(partUrl, { method: 'PUT', body: chunk });
      if (!put.ok) throw new NcwsError(put.status, undefined, `Part ${part} was rejected`);
    }
  }

  completeFile(versionId) {
    return this.#t.post(`/api/mods/versions/${encodeURIComponent(versionId)}/file/complete`, {});
  }

  registerExternalFile(versionId, url) {
    return this.#t.post(`/api/mods/versions/${encodeURIComponent(versionId)}/file/external`, { url });
  }

  abortUpload(versionId) {
    return this.#t.delete(`/api/mods/versions/${encodeURIComponent(versionId)}/file`);
  }

  deleteVersion(versionId) {
    return this.#t.delete(`/api/mods/versions/${encodeURIComponent(versionId)}`);
  }
}

class IssuesApi {
  #t;

  constructor(transport) {
    this.#t = transport;
  }

  // The response also carries the caller grants and the server product list
  list() {
    return this.#t.get('/api/issues');
  }

  async submit(issue, challengeAnswer) {
    const result = await this.#t.post('/api/issues/submit', {
      title: issue.title,
      description: issue.description,
      steps: issue.steps ?? null,
      product: issue.product ?? null,
      contact: issue.contact ?? null,
      severity: issue.severity ?? null,
      challengeAnswer: challengeAnswer ?? null
    });
    return result?.id ?? 0;
  }

  setStatus(issueId, status) {
    return this.#t.post('/api/issues/status', { id: issueId, status });
  }

  edit(issueId, issue) {
    return this.#t.post('/api/issues/edit', {
      id: issueId,
      title: issue.title,
      description: issue.description,
      steps: issue.steps ?? null,
      product: issue.product ?? null,
      contact: issue.contact ?? null,
      severity: issue.severity ?? null
    });
  }

  remove(issueId) {
    return this.#t.post('/api/issues/delete', { id: issueId });
  }

  listComments(issueId) {
    return this.#t.get(`/api/issues/comments?issueId=${issueId}`);
  }

  async comment(issueId, body) {
    const result = await this.#t.post('/api/issues/comments', { issueId, body });
    return result?.id ?? 0;
  }

  markRead(issueId) {
    return this.#t.post('/api/issues/comments/read', { issueId });
  }

  deleteComment(commentId) {
    return this.#t.delete(`/api/issues/comments/${commentId}`);
  }
}

class UsersApi {
  #t;

  constructor(transport) {
    this.#t = transport;
  }

  get(userName) {
    return this.#t.get(`/api/users/${encodeURIComponent(userName)}`);
  }

  openAvatar(userName) {
    return this.#t.stream(`/api/users/${encodeURIComponent(userName)}/avatar`);
  }
}

class ContributorsApi {
  #t;

  constructor(transport) {
    this.#t = transport;
  }

  async list() {
    const result = await this.#t.get('/api/contributors');
    return result?.contributors ?? [];
  }
}

class NotificationsApi {
  #t;

  constructor(transport) {
    this.#t = transport;
  }

  // Null when the caller is not signed in
  list() {
    return this.#t.get('/api/notifications', true);
  }

  ack(notificationId, userId) {
    return this.#t.post(`/api/notifications/${encodeURIComponent(notificationId)}/ack`, { userId });
  }
}

export class NcwsClient {
  #transport;

  constructor(baseUrl = DEFAULT_BASE_URL) {
    this.#transport = new Transport(baseUrl);
    this.auth = new AuthApi(this.#transport);
    this.profile = new ProfileApi(this.#transport);
    this.mods = new ModsApi(this.#transport);
    this.issues = new IssuesApi(this.#transport);
    this.users = new UsersApi(this.#transport);
    this.contributors = new ContributorsApi(this.#transport);
    this.notifications = new NotificationsApi(this.#transport);
  }

  get baseUrl() {
    return this.#transport.baseUrl;
  }

  // Copies the session cookie from a fetch response so later calls share the login
  setSessionCookie(cookie) {
    this.#transport.setCookie(cookie);
  }
}
