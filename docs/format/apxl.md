# Keynote 1 to 5 (APXL XML)

| Fact | Source |
| --- | --- |
| Keynote 1: root `presentation`, slides are `slide` children of `slide-list`; masters in `master-slides` | TN2067; corpus: dir 1 (2 files) |
| Keynote 2-5: root `key:presentation`, slides are `key:slide` children of `key:slide-list` | iWork XML schema guide; corpus: dirs 2-5 |
| `key:slide` carries `key:depth` (0, 1, 2 ...) for the slide outline | corpus: dir 5 `slide-hierarchy.key` |
| Counting those elements gives libetonyek's slide count | corpus: 162/162 APXL files (`make differential`) |
| Keynote 1 XML uses prefixes (e.g. `plugin:`) that it never declares; a namespace-checking parser rejects it | libetonyek's warnings on dir 1 `test1.key` |
