# Package container

| Fact | Source |
| --- | --- |
| Keynote 1 stores `presentation.apxl` (APXL XML) | TN2067; corpus: 2/2 files in dir 1 |
| Keynote 2 to 5 store `index.apxl`, often gzipped as `index.apxl.gz` | unfair-codec-keynote docs; corpus: 162/162 files in dirs 2-5, 1 in dir 6 |
| Keynote 6+ store `Index/*.iwa`; early versions nest them in `Index.zip` | cupertino §2; corpus: 24 dir-6 bundles use `Index.zip` |
| A zipped bundle may wrap everything in one top folder (`Talk.key/...`) | cupertino §2 |
| An `.iwph` entry marks an encrypted package | cupertino §2 |
| Container shapes in the corpus: zip (dirs 1, 5-9), bundle folder (dirs 2-4, 6) | corpus: `kn info` on 326 files |

Entry names are normalised to `/` paths from the document root; `__MACOSX/` copies are
skipped; one wrapping folder is removed only when a root file appears after removing it.
