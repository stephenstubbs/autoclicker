# Autoclicker mirror

[Upstream source](https://github.com/stephenstubbs/autoclicker/tree/master) ·
[Patched source](https://github.com/stephenstubbs/autoclicker/tree/fixes) ·
[Original project on Codeberg](https://codeberg.org/Land/autoclicker)

This is an unofficial mirror of Land's Autoclicker. Please send upstream
issues and contributions to Codeberg. The upstream [MIT license](https://github.com/stephenstubbs/autoclicker/blob/master/LICENSE)
and copyright notice are preserved on `master`.

| Branch | Purpose |
| --- | --- |
| `master` | Unmodified upstream `master`, including its history |
| `fixes` | Downstream patches, automatically rebased onto `master` |
| `main` (default) | This guide and the scheduled sync, independent of upstream |

`fixes` tolerates missing desktop global shortcuts and adds D-Bus `GetState`,
task IDs and progress reporting. Keep new fixes as linear commits on this
branch. The automation never publishes other branches or tags.

## Using the mirror with Nix

Select `fixes` to use the patched application. Use `master` instead if you
apply the patches locally. Do not apply them twice. The default branch does
**not** contain the application.

```nix
autoclicker = {
  url = "github:stephenstubbs/autoclicker/fixes";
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
Only fast-forwards are allowed on `master`.

After a successful sync, even when `master` was already current, the workflow
checks `fixes`. If it is behind, it rebases only the downstream commits and
checks their order and change IDs before publishing. **Commit hashes on
`fixes` can change.** Both branch tips are checked again, and the push uses
Jujutsu's lease on the previous `fixes` tip.

Conflicts, merged or empty patches, workflow changes and unexpected remote
updates require manual review. A failed rebase leaves `fixes` at its previous
tip without rolling back the upstream mirror. Resolve on a separate review
branch and inspect both tips before publishing a replacement stack. Dispatch
with `verify_only` enabled for a non-publishing preview against GitHub's
current `master`, even if Codeberg is offline.

GitHub may disable scheduled workflows after 60 days without repository
activity. Check the Actions page if scheduled runs stop.
