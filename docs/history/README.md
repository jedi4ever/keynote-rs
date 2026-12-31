# History data

The data behind the project's history visuals. Edit these files, not the code that draws them.

| File | What | Drawn into |
|---|---|---|
| [capabilities.toml](capabilities.toml) | the capability checklist: groups, capabilities, and the steps (time, `partial` or `done`) at which each one landed | the [timelapse](../media/timelapse.gif) and the README's capability table |
| [captions.toml](captions.toml) | the caption under the timelapse's clock (shortened commit subjects) | the timelapse |
| [measurements.toml](measurements.toml) | the span drawn (`[span]`: the end, and the night drawn narrow), facts matching libetonyek, slides close to Keynote's thumbnails, the private set's and the downloaded decks' counts, and the milestones | the [progress chart](../media/progress.svg) and the timelapse |

Times are UTC, as `YYYY-MM-DD HH:MM`, taken from the commit on `main` that landed the change
(`git log --first-parent main`); the numbers from that commit's `reports/*-baseline.txt`,
`reports/*.md` and message. Private-set and downloaded-deck numbers are aggregate counts only.

After editing:

```sh
make readme-matrix      # README.md capability table (make check fails if it is out of date)
make history-chart      # docs/media/progress.svg
make history-timelapse  # docs/media/timelapse.{mp4,gif,png} (needs ffmpeg, about 4 minutes)
```

The loaders are `tools/history/capabilities.py` and `tools/history/data.py` (the time axis is `tools/history/timeaxis.py`); the narrative
with the same numbers is [docs/HISTORY.md](../HISTORY.md).
