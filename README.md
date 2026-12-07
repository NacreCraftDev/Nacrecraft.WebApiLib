# Nacrecraft.WebApiLib

Official NacreCraft Web API client libraries. One repository, one client per language:
`C#`, `rust`, `node.js` and `python`.

Every client follows the same shape: a single `NcwsClient` entry point exposes one
typed surface per capability (`auth`, `profile`, `mods`, `issues`, `users`,
`contributors`, `notifications`). The transport, cookie handling and error mapping
sit underneath and never leak out. All calls hit `https://api.nacrecraft.dpdns.org`
by default and can point at any other host through the constructor.

## C#

```csharp
using Nacrecraft.WebApiLib;

using var client = new NcwsClient();
var user = await client.Auth.LoginAsync("XSY_xiaoqi", "password");

var issues = await client.Issues.ListAsync();
foreach (var issue in issues?.Issues ?? [])
    Console.WriteLine($"#{issue.Id} {issue.Title} [{issue.Product}]");

var detail = await client.Mods.GetByNameAsync("example-mod");
Console.WriteLine($"{detail?.Project?.Name}: {detail?.Versions?.Count} versions");
```

The package builds as a plain class library; reference the project or the release dll.

## Rust

```rust
use nacrecraft_webapi::NcwsClient;

let client = NcwsClient::with_default_base_url();
let providers = client.auth().get_providers()?;
let issues = client.issues().list()?;
```

## Node.js

```js
import { NcwsClient } from 'nacrecraft-webapi';

const client = new NcwsClient();
await client.auth.login('XSY_xiaoqi', 'password');

const { issues, products } = await client.issues.list();
await client.issues.comment(issues[0].id, 'Reproduced on 26.2');
```

Node 18 or newer; no dependencies.

## Python

```python
from nacrecraft_webapi import NcwsClient

client = NcwsClient()
client.auth.login("XSY_xiaoqi", "password")

listing = client.issues.list()
for issue in listing["issues"]:
    print(issue["id"], issue["title"], issue["product"])
```

Python 3.10 or newer; only the standard library is used.

## Notes

- Session cookies are managed inside each client after a successful `login`.
- Downloads answer a storage url (`get_file_url`) or a stream (`open_*`).
- Uploads hand the bytes straight to storage through the presigned urls
  (`prepare_file` + `upload`), so no file content passes through the api.
- Errors surface as `NcwsError` / `NcwsException` with the http status and the
  server error code when one is present.

## License

MIT. See [LICENSE](./LICENSE).
