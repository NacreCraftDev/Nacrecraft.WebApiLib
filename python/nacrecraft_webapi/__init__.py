"""Official NacreCraft Web API client.

Every capability hangs off a typed surface; the transport, cookie handling and
error mapping stay private to this module. Only the standard library is used.
"""

from __future__ import annotations

import json
import urllib.error
import urllib.parse
import urllib.request
from typing import Any, Iterator

__all__ = ["NcwsClient", "NcwsError", "DEFAULT_BASE_URL"]

DEFAULT_BASE_URL = "https://api.nacrecraft.dpdns.org"


class NcwsError(Exception):
    """The server answered with an error status."""

    def __init__(self, status_code: int, code: str | None, message: str) -> None:
        super().__init__(message)
        self.status_code = status_code
        self.code = code


class _Transport:
    def __init__(self, base_url: str) -> None:
        self.base_url = base_url.rstrip("/")
        self._cookie = ""

    def set_cookie(self, cookie: str) -> None:
        self._cookie = cookie

    def _request(
        self,
        method: str,
        path: str,
        body: dict[str, Any] | None = None,
        allow_null: bool = False,
    ) -> Any:
        url = f"{self.base_url}{path}"
        data = None
        headers = {"Accept": "application/json"}
        if body is not None:
            data = json.dumps(body).encode("utf-8")
            headers["Content-Type"] = "application/json"
        if self._cookie:
            headers["Cookie"] = self._cookie

        request = urllib.request.Request(url, data=data, headers=headers, method=method)

        try:
            with urllib.request.urlopen(request, timeout=60) as response:
                self._store_cookies(response)
                payload = response.read()
                if not payload:
                    return None
                return json.loads(payload)
        except urllib.error.HTTPError as error:
            if allow_null and error.code == 401:
                return None
            self._store_cookies(error)
            code = None
            message = error.reason or f"HTTP {error.code}"
            try:
                parsed = json.loads(error.read())
                if isinstance(parsed, dict):
                    code = parsed.get("code")
                    if parsed.get("message"):
                        message = parsed["message"]
            except Exception:
                pass
            raise NcwsError(error.code, code, str(message)) from None

    def _store_cookies(self, response: Any) -> None:
        raw = response.headers.get_all("Set-Cookie") or []
        parts = []
        for entry in raw:
            first = entry.split(";")[0]
            name = first.split("=")[0].strip().lower()
            if name in ("nc_session", "nc_remember"):
                parts.append(first)
        if parts:
            self._cookie = "; ".join(parts)

    def get(self, path: str, allow_null: bool = False) -> Any:
        return self._request("GET", path, allow_null=allow_null)

    def post(self, path: str, body: dict[str, Any] | None = None) -> Any:
        return self._request("POST", path, body if body is not None else {})

    def patch(self, path: str, body: dict[str, Any] | None = None) -> Any:
        return self._request("PATCH", path, body if body is not None else {})

    def delete(self, path: str) -> Any:
        return self._request("DELETE", path)

    def redirect_url(self, path: str) -> str:
        """Returns the storage url behind a download endpoint without following it."""

        request = urllib.request.Request(
            f"{self.base_url}{path}",
            headers={"Accept": "application/json", "Cookie": self._cookie} if self._cookie else {"Accept": "application/json"},
            method="GET",
        )

        class _NoRedirect(urllib.request.HTTPRedirectHandler):
            def redirect_request(self, req, fp, code, msg, headers, newurl):  # noqa: N802
                return None

        opener = urllib.request.build_opener(_NoRedirect)
        try:
            with opener.open(request, timeout=60) as response:
                raise NcwsError(response.status, None, "The download endpoint did not redirect")
        except urllib.error.HTTPError as error:
            if 300 <= error.code < 400:
                location = error.headers.get("Location")
                if not location:
                    raise NcwsError(error.code, None, "The server returned no location") from None
                return urllib.parse.urljoin(self.base_url + "/", location)
            raise NcwsError(error.code, None, str(error.reason)) from None

    def stream(self, path: str) -> Iterator[bytes]:
        request = urllib.request.Request(
            f"{self.base_url}{path}",
            headers={"Accept": "*/*", "Cookie": self._cookie} if self._cookie else {"Accept": "*/*"},
            method="GET",
        )
        try:
            response = urllib.request.urlopen(request, timeout=60)
        except urllib.error.HTTPError as error:
            raise NcwsError(error.code, None, str(error.reason)) from None

        def iterator() -> Iterator[bytes]:
            with response:
                while True:
                    chunk = response.read(65536)
                    if not chunk:
                        return
                    yield chunk

        return iterator()


class AuthApi:
    def __init__(self, transport: _Transport) -> None:
        self._t = transport

    def get_session_user(self) -> dict[str, Any] | None:
        session = self._t.get("/api/session", allow_null=True)
        return (session or {}).get("user")

    def logout(self) -> None:
        self._t.post("/api/logout")

    def login(self, account: str, password: str, remember_me: bool = False) -> dict[str, Any] | None:
        return self._t.post("/api/login", {"account": account, "password": password, "rememberMe": remember_me})

    def login_with_totp(self, challenge: str, code: str) -> dict[str, Any] | None:
        return self._t.post("/api/login/totp", {"challenge": challenge, "code": code})

    def get_providers(self) -> list[dict[str, Any]]:
        return (self._t.get("/api/auth/providers") or {}).get("providers") or []

    def get_oauth_url(self, provider: str, bind_code: str | None = None) -> str:
        suffix = f"?bind={urllib.parse.quote(bind_code)}" if bind_code else ""
        return f"{self._t.base_url}/api/auth/{urllib.parse.quote(provider)}{suffix}"

    def get_human_challenge(self) -> dict[str, Any] | None:
        return self._t.get("/api/verify/challenge")

    def register(self, email: str, user_name: str, password: str, challenge_answer: str | None = None) -> None:
        self._t.post(
            "/api/register",
            {"email": email, "userName": user_name, "password": password, "challengeId": "", "challengeAnswer": challenge_answer},
        )

    def verify_email(self, token: str) -> None:
        self._t.post("/api/register/verify", {"token": token})

    def request_password_reset(self, email: str, challenge_answer: str | None = None) -> None:
        self._t.post("/api/password/forgot", {"email": email, "challengeId": "", "challengeAnswer": challenge_answer})

    def reset_password(self, token: str, password: str) -> None:
        self._t.post("/api/password/reset", {"token": token, "password": password})


class ProfileApi:
    def __init__(self, transport: _Transport) -> None:
        self._t = transport

    def get(self) -> dict[str, Any] | None:
        return self._t.get("/api/profile")

    def set_name(self, user_name: str) -> str | None:
        return (self._t.post("/api/profile/name", {"userName": user_name}) or {}).get("userName")

    def set_avatar(self, avatar: str | None) -> str | None:
        return (self._t.post("/api/profile/avatar", {"avatar": avatar}) or {}).get("avatar")

    def sync_avatar(self, provider: str) -> str | None:
        return (self._t.post("/api/profile/avatar/sync", {"provider": provider}) or {}).get("avatar")

    def change_password(self, current_password: str, new_password: str) -> None:
        self._t.post("/api/profile/password", {"currentPassword": current_password, "newPassword": new_password})

    def set_theme(self, theme: Any) -> None:
        self._t.post("/api/profile/theme", {"theme": theme})

    def get_identities(self) -> list[dict[str, Any]]:
        return (self._t.get("/api/profile/identities") or {}).get("providers") or []

    def start_identity_bind(self, provider: str) -> dict[str, Any] | None:
        return self._t.post(f"/api/profile/identities/{urllib.parse.quote(provider)}/bind", {})

    def unbind_identity(self, provider: str) -> None:
        self._t.delete(f"/api/profile/identities/{urllib.parse.quote(provider)}")

    def get_totp_status(self) -> dict[str, Any] | None:
        return self._t.get("/api/profile/totp")

    def start_totp(self, password: str) -> dict[str, Any] | None:
        return self._t.post("/api/profile/totp/start", {"password": password})

    def confirm_totp(self, code: str) -> list[str]:
        return (self._t.post("/api/profile/totp/confirm", {"code": code}) or {}).get("recoveryCodes") or []

    def disable_totp(self, password: str, code: str) -> None:
        self._t.post("/api/profile/totp/disable", {"password": password, "code": code})


class ModsApi:
    def __init__(self, transport: _Transport) -> None:
        self._t = transport

    def search(self, query: str | None = None) -> list[dict[str, Any]]:
        path = f"/api/mods?q={urllib.parse.quote(query)}" if query else "/api/mods"
        return (self._t.get(path) or {}).get("mods") or []

    def get(self, project_id: str) -> dict[str, Any] | None:
        return self._t.get(f"/api/mods/{urllib.parse.quote(project_id)}")

    def get_by_name(self, name: str) -> dict[str, Any] | None:
        return self._t.get(f"/api/mods/by-name/{urllib.parse.quote(name)}")

    def get_field(self, project_id: str, field: str) -> Any:
        return (self._t.get(f"/api/mods/{urllib.parse.quote(project_id)}/field/{urllib.parse.quote(field)}") or {}).get("value")

    def open_icon(self, project_id: str) -> Iterator[bytes]:
        return self._t.stream(f"/api/mods/{urllib.parse.quote(project_id)}/icon")

    def get_file_url(self, version_id: str) -> str:
        return self._t.redirect_url(f"/api/mods/versions/{urllib.parse.quote(version_id)}/file")

    def open_file(self, version_id: str) -> Iterator[bytes]:
        url = self.get_file_url(version_id)
        with urllib.request.urlopen(url, timeout=60) as response:
            data = response.read()

        def iterator() -> Iterator[bytes]:
            yield data

        return iterator()

    def create_project(self, name: str, description: str | None = None) -> dict[str, Any] | None:
        return self._t.post("/api/mods", {"name": name, "description": description})

    def update_field(self, project_id: str, field: str, value: Any) -> dict[str, Any] | None:
        return self._t.patch(f"/api/mods/{urllib.parse.quote(project_id)}", {"field": field, "value": value})

    def create_version(
        self,
        project_id: str,
        version_number: str,
        version_name: str | None = None,
        release_channel: str | None = None,
        changelog: str | None = None,
        requires_mod_api: bool = False,
        game_versions: list[str] | None = None,
        loader_versions: list[str] | None = None,
        dependencies: Any = None,
    ) -> dict[str, Any] | None:
        return self._t.post(
            f"/api/mods/{urllib.parse.quote(project_id)}/versions",
            {
                "versionNumber": version_number,
                "versionName": version_name,
                "releaseChannel": release_channel,
                "changelog": changelog,
                "requiresModApi": requires_mod_api,
                "gameVersions": game_versions or [],
                "loaderVersions": loader_versions or [],
                "dependencies": dependencies,
            },
        )

    def prepare_file(self, version_id: str, size: int, content_type: str, extension: str) -> dict[str, Any] | None:
        return self._t.post(
            f"/api/mods/versions/{urllib.parse.quote(version_id)}/file",
            {"size": size, "contentType": content_type, "extension": extension},
        )

    def get_file_part_url(self, version_id: str, part_number: int) -> str:
        result = self._t.get(f"/api/mods/versions/{urllib.parse.quote(version_id)}/file/parts/{part_number}") or {}
        url = result.get("url")
        if not url:
            raise NcwsError(500, None, "The server returned no part url")
        return url

    def upload(self, ticket: dict[str, Any], data: bytes, version_id: str) -> None:
        """Pushes bytes straight to storage through the presigned urls."""

        if ticket.get("mode") == "single":
            url = ticket.get("url")
            if not url:
                raise NcwsError(500, None, "The server returned no upload url")
            request = urllib.request.Request(url, data=data, method="PUT")
            try:
                with urllib.request.urlopen(request, timeout=120):
                    return
            except urllib.error.HTTPError as error:
                raise NcwsError(error.code, None, "The storage host rejected the upload") from None

        part_size = int(ticket.get("partSize") or 0)
        part_count = int(ticket.get("partCount") or 0)
        for part in range(1, part_count + 1):
            chunk = data[(part - 1) * part_size: part * part_size]
            if not chunk:
                raise NcwsError(400, None, "The content ended before every part was sent")
            url = self.get_file_part_url(version_id, part)
            request = urllib.request.Request(url, data=chunk, method="PUT")
            try:
                with urllib.request.urlopen(request, timeout=120):
                    pass
            except urllib.error.HTTPError as error:
                raise NcwsError(error.code, None, f"Part {part} was rejected") from None

    def complete_file(self, version_id: str) -> dict[str, Any] | None:
        return self._t.post(f"/api/mods/versions/{urllib.parse.quote(version_id)}/file/complete", {})

    def register_external_file(self, version_id: str, url: str) -> dict[str, Any] | None:
        return self._t.post(f"/api/mods/versions/{urllib.parse.quote(version_id)}/file/external", {"url": url})

    def abort_upload(self, version_id: str) -> None:
        self._t.delete(f"/api/mods/versions/{urllib.parse.quote(version_id)}/file")

    def delete_version(self, version_id: str) -> None:
        self._t.delete(f"/api/mods/versions/{urllib.parse.quote(version_id)}")


class IssuesApi:
    def __init__(self, transport: _Transport) -> None:
        self._t = transport

    def list(self) -> dict[str, Any] | None:
        return self._t.get("/api/issues")

    def submit(
        self,
        title: str,
        description: str,
        steps: str | None = None,
        product: str | None = None,
        contact: str | None = None,
        severity: str | None = None,
        challenge_answer: str | None = None,
    ) -> int:
        result = self._t.post(
            "/api/issues/submit",
            {
                "title": title,
                "description": description,
                "steps": steps,
                "product": product,
                "contact": contact,
                "severity": severity,
                "challengeAnswer": challenge_answer,
            },
        ) or {}
        return int(result.get("id") or 0)

    def set_status(self, issue_id: int, status: str) -> None:
        self._t.post("/api/issues/status", {"id": issue_id, "status": status})

    def edit(
        self,
        issue_id: int,
        title: str,
        description: str,
        steps: str | None = None,
        product: str | None = None,
        contact: str | None = None,
        severity: str | None = None,
    ) -> None:
        self._t.post(
            "/api/issues/edit",
            {
                "id": issue_id,
                "title": title,
                "description": description,
                "steps": steps,
                "product": product,
                "contact": contact,
                "severity": severity,
            },
        )

    def delete(self, issue_id: int) -> None:
        self._t.post("/api/issues/delete", {"id": issue_id})

    def list_comments(self, issue_id: int) -> dict[str, Any] | None:
        return self._t.get(f"/api/issues/comments?issueId={issue_id}")

    def comment(self, issue_id: int, body: str) -> int:
        result = self._t.post("/api/issues/comments", {"issueId": issue_id, "body": body}) or {}
        return int(result.get("id") or 0)

    def mark_read(self, issue_id: int) -> None:
        self._t.post("/api/issues/comments/read", {"issueId": issue_id})

    def delete_comment(self, comment_id: int) -> None:
        self._t.delete(f"/api/issues/comments/{comment_id}")


class UsersApi:
    def __init__(self, transport: _Transport) -> None:
        self._t = transport

    def get(self, user_name: str) -> dict[str, Any] | None:
        return self._t.get(f"/api/users/{urllib.parse.quote(user_name)}")

    def open_avatar(self, user_name: str) -> Iterator[bytes]:
        return self._t.stream(f"/api/users/{urllib.parse.quote(user_name)}/avatar")


class ContributorsApi:
    def __init__(self, transport: _Transport) -> None:
        self._t = transport

    def list(self) -> list[dict[str, Any]]:
        return (self._t.get("/api/contributors") or {}).get("contributors") or []


class NotificationsApi:
    def __init__(self, transport: _Transport) -> None:
        self._t = transport

    def list(self) -> dict[str, Any] | None:
        return self._t.get("/api/notifications", allow_null=True)

    def ack(self, notification_id: str, user_id: str) -> None:
        self._t.post(f"/api/notifications/{urllib.parse.quote(notification_id)}/ack", {"userId": user_id})


class NcwsClient:
    """One entry point for the whole api."""

    def __init__(self, base_url: str = DEFAULT_BASE_URL) -> None:
        transport = _Transport(base_url)
        self.base_url = transport.base_url
        self._transport = transport
        self.auth = AuthApi(transport)
        self.profile = ProfileApi(transport)
        self.mods = ModsApi(transport)
        self.issues = IssuesApi(transport)
        self.users = UsersApi(transport)
        self.contributors = ContributorsApi(transport)
        self.notifications = NotificationsApi(transport)

    def set_session_cookie(self, cookie: str) -> None:
        self._transport.set_cookie(cookie)
