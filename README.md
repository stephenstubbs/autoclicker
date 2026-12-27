# Autoclicker mirror

[Browse the source on `master`](https://github.com/stephenstubbs/autoclicker/tree/master) ·
[Original project on Codeberg](https://codeberg.org/Land/autoclicker)

This is an unofficial mirror of Land's Autoclicker. Please send upstream
issues and contributions to Codeberg. The upstream [MIT license](https://github.com/stephenstubbs/autoclicker/blob/master/LICENSE)
and copyright notice are preserved on `master`.

| Branch | Purpose |
| --- | --- |
| `master` | Unmodified upstream `master`, including its history |
| `main` (default) | This guide and the scheduled sync, independent of upstream |

Keep any downstream changes on separate branches based on `master`. The
workflow never publishes other upstream branches, tags or downstream patches.

## Using the mirror with Nix

Select `master` explicitly. The default branch does **not** contain the application.

```nix
autoclicker = {
  url = "github:stephenstubbs/autoclicker/master";
  flake = false;
};
```

Keep the resolved revision and source hash in your lockfile. The seed is
[`e3582da1`](https://github.com/stephenstubbs/autoclicker/commit/e3582da18fd974589f6fffb587a74b9955dc42e3),
recovered from a full local upstream cache during a Codeberg outage.

## Sync policy

[Mirror upstream](https://github.com/stephenstubbs/autoclicker/actions/workflows/mirror.yml)
runs daily at 04:37 UTC and can also be dispatched from `main`. It fetches
public history without checking out or running upstream files. A missing
branch, network failure, upstream history rewrite or upstream GitHub workflow
change stops the sync. Inspect the run before taking any manual action.
The only permitted update is a fast-forward of `master`.

GitHub may disable scheduled workflows after 60 days without repository
activity. Check the Actions page if scheduled runs stop.
