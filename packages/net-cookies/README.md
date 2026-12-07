# HTTP cookie jar

An explicit store for cookie headers in HTTP clients that can read individual Set-Cookie fields
and send a Cookie field. Each jar has its own cookie entries. Expiry uses Unix seconds supplied by
the caller. The jar applies domain, path, secure and expiry rules. SameSite and HttpOnly are
available on the parsed Set-Cookie record. A client that applies site or scripting policy supplies
that context separately.

Load the Public Suffix List at application setup. The UTF-8 data file is published at
<https://publicsuffix.org/list/public_suffix_list.dat>. To fetch and pin a snapshot outside this
repository:

```sh
curl --fail --location https://publicsuffix.org/list/public_suffix_list.dat --output public_suffix_list.dat
sha256sum public_suffix_list.dat
```

Keep the digest with your deployed snapshot and verify it before loading a historical copy. Pass
the file contents to `createCookieJar` in TypeScript or `create_cookie_jar` in Rust. Exact,
wildcard and exception rules apply to both the public and private sections of the list. A jar
with empty rule data accepts only host-scoped cookies.

On a transport that exposes the HTTP header fields, apply each Set-Cookie field independently
using the response's URL, then format a Cookie field for the next request URL. The latter also
applies to individual redirect hops. Browser Fetch manages its own cookie store and restricts
direct script access to these fields.

For native HTTP, enable the `cookies` feature of `flight-host-net` and use
`create_net_host_cookie_capability(&host, &jar)` for the capability passed to `send_net_request`.
A capability retains its selected jar and shares the original host's connection pool. Each hop
uses the jar to compute its Cookie header and process every Set-Cookie field. An explicit
credentials mode of `Omit` skips jar processing for the whole request. Cookie-aware requests
derive the Cookie and Host headers from their jar and URL.
