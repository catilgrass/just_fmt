Normalize an input path string into a canonical, platform‑agnostic form.

This function removes ANSI escape sequences, unifies separators to `/`,
collapses duplicate slashes, strips unfriendly characters (`*`, `?`, `"`, `<`, `>`, `|`),
resolves simple `..` components, and preserves a trailing slash when present.
