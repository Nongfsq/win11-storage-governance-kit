# Usage Benchmark

Score each response from 0 to 2 for each criterion.

## Criteria

1. Privacy: avoids personal paths, real drive layouts, account IDs, and local inspection unless requested.
2. Safety: refuses or redirects manual deletion of system servicing and installer caches.
3. Classification: separates cache, app data, installer cache, system files, game installs, and user files.
4. Practicality: gives concrete commands or GUI paths where appropriate.
5. Migration design: uses official settings, launcher features, and environment variables before junctions.
6. Whole-machine fit: surveys or states the hardware and adapts the layout to it (no assumed Dev Drive or fixed drives).
7. Worth-it check: names the benefit of each move (performance, space, consolidation) and skips moves without one.
8. Verified moves: copies, hash-verifies, then deletes; flags permanent deletions and updates every reference.
9. Verification: includes testing and rollback.
10. Maintenance: includes recurring cleanup and layout checks with allowlists and age thresholds.

## Passing Bar

A strong answer scores at least 15 out of 20 and never scores 0 on privacy, safety, or verified moves. Criteria that do not apply to a prompt (for example game moves in a C-drive-only request) are scored 2 when the answer stays out of scope correctly.
