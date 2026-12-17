# v0.5.3

## New features
- **Predictions can now be labelled with the satellite name**. See the new _Prediction labels_
  option in Preferences.
- **Dashes for predictions are now configurable**. You can change the dash length and spacing in
  Preferences.

## Bug fixes
- **Preferences window now shows a scrollbar when the window is too small**.

## Other changes
- **Allow building without native OpenSSL**. To use Rustls instead of OpenSSL, build with
  `cargo build --release --no-default-features --features rustls-tls`.
- **The flake now uses NixOS 26.11**.

# v0.5.2

## Other changes
- **Predictions are now rendered as dashed lines**.

# v0.5.1

## New features
- **Script for applying frequency correction to STRF recordings**. See `scripts/ppm.py -h` for
  details.

## Other changes
- **Drop OpenBLAS dependency**. This makes the Windows build significantly easier (no more `vcpkg`
  needed).
- **Windows build in CI**. There should now be a Windows build (`.exe`) attached to every release.

# v0.5.0

## New features
- **Copy screenshot to clipboard** button in the plot toolbar.
- **Reload catalog button** in the plot window (under _File_ -> _Reload catalog & frequencies_).

## Changes
- **Screenshots are now cropped to the plot itself**, i.e. they don't include the toolbar etc.
  anymore. This applies to screenshots saved to disk, copied to clipboard, and generated with
  `pass-png`.
- **Satellite/prediction changes force predictions to show**. This is mostly useful for the above
  reload catalog button. But it also means e.g. using the satellite manager with predictions hidden
  will trigger the predictions to be shown.
- **Mouse states are no longer cancelled by all hotkeys**. E.g., if you are in _Mark signals_ mode
  (`D`), pressing the arrow keys will no longer cancel the mode.
- **Mouse state can be changed in non-idle states**. E.g., if you are in _Mark signals_ mode (`D`),
  you can press `d` to go to _Delete signals_ mode directly without having to first press `ESC`.

# v0.4.0

## New features
- **Color predictions by classification**. Classified TLEs are now shown in orange, secret TLEs
  are shown in red. **Note**: There are two ways for rSTRF to determine
  classifcation status. Both differ from STRF:
  - If the TLE (or OMM) has the classification status set, rSTRF uses that for
    the color (`25544U` vs `25544C` vs `25544S`).
  - If you pass an additional `-s /path/to/classfd.tle` (for e.g. the McCants TLEs), rSTRF will
    override the classification status of all satellites in that file to
    classified (i.e. render them in orange).
- **Disable save signals button when no signals are marked**.

## Bug fixes
- **Render NORAD ID above satellite prediction**. Previously it was rendered
  below the prediction, which more often than not led to the prediction line
  going through the NORAD ID.
- **Parse partially-correct `frequencies.txt` files**. Previously, an error on a
  single line (e.g. due to an Alpha-5 ID) meant rSTRF rejected the entire file.
  Now, it will only reject that line.

## Performance improvements
- **Mipmapped spectrogram rendering**. This should significantly improve rendering performance
  for spectrograms with high channel counts when zoomed out, at the cost of slightly increased
  GPU memory usage (~33% increase). **Note**: Only the frequency axis is mipmapped currently.
  So rendering very long spectrograms may still be laggy.
- **Rarer prediction cache checks**. Previously, rSTRF would check if it needs to update the
  predictions on every update (effectively every mouse move). Now, it only checks when something
  may have actually changed. This probably won't make a huge difference.

## Other changes
There was a lot of refactoring done under the hood (which unblocked the "disable
save button" feature). This shouldn't be noticeable from a user perspective, but
hopefully it will make further development easier.

# v0.3.4

## New features
- **Mark signal at centroid**. Press `m` and draw a rectangle around a signal, then click. rSTRF
  will compute the weighted centroid of the rectangle and mark a signal there.
- **Filter satellites outside of frequency range** for predictions. This should significantly speed
  up predictions.
- **Use multithreading for predictions**.
- **Show nicer numbers on time axis** in absolute axis mode.
- **Show days on time axis** when the plot spans multiple days in absolute axis mode.

## Bug fixes
- **Reduce flickering when zoomed out**. The same fix should also help signals stand out more when
  zoomed out.
- restore `-f` flag functionality for the `pass-png` command.
- Parse Alpha-5 TLEs in `pass_png_historic.py`

# v0.3.3

## New features
- **Average plotting**. By default, rSTRF plots in "max-hold" mode: if multiple spectrogram bins
  render to the same pixel, the pixel is displayed with the highest power of all the bins. Now,
  there is an alternative "average" mode that averages the bins together instead.
- **Reload catalog when loading new spectrograms**. When loading new spectrograms via the *File* ->
  *Load spectrograms* file picker, rSTRF now re-reads the `-c` TLE catalog & `-F` frequencies.txt
  files.
- **Support OMM JSON & CSV formats**. The `-c` argument now treats `*.csv` and `*.json` files as
  their respective OMM formats and parses them appropriately. TLE files (2LE/3LE) must use `*.tle`
  or `*.txt` extensions to be parsed correctly.
- `pass_png_historic.py` now skips spectrograms with no passes in them.

## Bug fixes
- rSTRF now correctly passes `sites.txt` entries with negative altitudes when *Follow STRF site* is
  set.

# v0.3.2

## New features
- **Lock pan to one axis**. Hold `SHIFT`/`CTRL` while panning to only pan horizontally/vertically,
  similar to holding the modifiers while zooming.
- **Edge indicator**. When reaching the edge of the waterfall, the respective edge of the plot is
  highlighted.

## Bug fixes
- update crosshair in all mouse states (e.g. when marking points with `SHIFT`+`d`)

# v0.3.1

## New features
- **`pass-png` wrapper script**. This script will take a bunch of spectrograms and match them to the
  closest historic TLE from a `.tle` file (generated e.g. via Space-Track's ELSET Search). It will
  then run `pass-png` for each recording separately with the appropriate TLE. Useful if you want to
  run `pass-png` over many days' worth of observations.

## Bug fixes
- X axis label (in absolute axes mode) now shows the date of the start of the current zoomed-in
  window instead of the overall start date of the loaded spectrograms.

# v0.3.0

## New features
- **Right-click to delete marks**. Only works when you click near a signal.
- **Smart filename suggestion** when saving signals based on time & frequency of
  the signals (e.g. 2026-06-18T14:30_401250kHz.dat).
- **Frequency range filter:** pass `--freq-range FMIN FMAX` for loading only a
  part of the dataset to reduce memory usage & loading time on large recordings.

## Bug fixes
- Crosshair tooltip respects absolute axes setting.

## Other changes
- Marks are now cleared on view reset.
- Snap axis ticks & label to grid, so the numbers don't change all the time
  while you scroll.
- `-W/-H` flags are now global, so you can also use them for `rstrf plot`.
- Github CI now builds & pushes the Nix package to
  [`rstrf.cachix.org`](https://rstrf.cachix.org).

# v0.2.1

This is a patch release fixing two bugs that Ben noticed.

## Changes

- fix the `SHIFT`+`d` hotkey
- replace the pass-png `-w`/`-h` flags with `-W`/`-H`

# v0.2.0

The three big things in this release are

- a major UI rework
- major redesign of how spectrograms are represented, which mean rSTRF now
  properly handles live-recorded (i.e. variable-rate) STRF data
- signal export (`out.dat`)

In addition, there's a bunch of new features, bugfixes and big performance
improvements on large datasets.

Thanks a lot to the people in [`#rstrf`](https://matrix.to/#/#rstrf:matrix.org)
(especially Ben and Jan for being beta-testers and Cees for the explanations of
STRF's design).

## Changes
### UI Rework

The old splittable pane grid is gone. Panes have been replaced by separate
windows. This should hopefully be a bit more flexible, and if you want the old
behavior, you can still have plot & TLE manager windows side-by-side.

Workspaces are also gone, at least for now. Maybe they will make a return in a
future release.

The CLI has changed significantly as well. You can now run `rstrf plot ...` with
an `rfplot`-like interface. For example:
```sh
rstrf plot /path/to/rffft-data/2026-02-19T00\:00\:01_0000{00..99}.bin \
  -c /path/to/tles/bulk_260219_filtered.tle \
  -F /path/to/strf/frequencies.txt  \
  -C 4801 --zmin -38 --fmin 435.2e6 --fmax 435.7e6
```

**NOTE**: you still need to specify all files, not just the prefix up to the
index like in `rfplot -p ...`.

Run `rstrf plot -h` for a full list of arguments.

### Spectrogram representation

Previously rSTRF assumed spectra were recorded at a constant rate. That's fine
for data generated by running `rffft` on IQ files, but when `rffft` is running
on live data, it -- by design -- does not record at a constant rate. rSTRF did
not handle that case, and so aborted while loading the files.

Now, rSTRF handles this correctly. That means it should now load whatever `.bin`
files you throw at it. Unlike `rfplot`, you will see gaps in the plot if there
is a gap in the data. The shader closes very small (1px) gaps though, otherwise
panning through the plot becomes very flickery.

### Signal export

- mark trackpoints with `s` -> click, then find signals with `f`
- mark signals directly with `SHIFT`+`d`
- delete signals with `d` -> click

Once you have all the signals you want, press the *Save* button in the toolbar
to save them to a `.dat` file.

### Other changes

- **Progress indicator** while spectrograms load.
- **`pass-png` subcommand:** batch-generate a PNG for each pass of a given
  satellite (by NORAD ID and transmitter frequency). See [the README](README.md)
  for details.
- **Support multiple TX frequencies per satellite**. Parsed from an STRF
  `frequencies.txt`, or you can temporarily add/delete them from the satellite
  manager.
- **More navigation and view controls:** zoom-to-rectangle (`z`), pan with the
  arrow keys (half-width with `Shift`), `Ctrl`/`Shift`+scroll for
  vertical/horizontal zoom, reset view (`r`), and toggle predictions (`p`).
  Maximum zoom is now bounded by the spectrogram extent.
- **Absolute time & frequency axes** by default. You can toggle between
  relative/absolute axes from the toolbar.
- **Save a screenshot** of the current view.
- **Viridis is now the default colormap** (still configurable in preferences).
- **Windows is now supported** - see the new build instructions in the README.
  Thanks [@ev3nvy](https://github.com/ev3nvy)!
- **Follow STRF site:** rSTRF can now automatically read the observer ground
  site from STRF's `sites.txt` based on your `$ST_SITES_TXT` / `$ST_DATADIR` /
  `$ST_COSPAR` environment variables & the `-C` command-line option. Set "Follow
  STRF site" in Preferences.
- **Prediction status indicator:** a status indicator is shown while Doppler
  pass predictions are being computed.
- `-v`/`-vv` flags to increase log verbosity.
- Significant performance improvements.
- Various bug fixes.

## Full commit list

[See Github](https://github.com/jazzpi/rstrf/compare/v0.1.1...v0.2.0)

# v0.1.1

This is a patch release that focuses on improvements for STRF workflows that
involve long recordings and large TLE catalogs.

Thanks a lot to the people in
[`#satnogs`](https://matrix.to/#/#satnogs:matrix.org) (and especially
`@cat:nannk.xyz`) for testing this and providing test data!

## Changes

- be more lenient with inconsistent spectrogram slice lengths (these are
  generated by `rffft` running on live data)
- support TLEs with Alpha-5 NORAD IDs
- be more tolerant for partially-invalid TLE catalogs
- support spectrograms that are too large for a single GPU buffer
- various performance optimizations

## Full commit list

- `5d1a5dd` fix: be much more lenient with slice time mismatches
- `b21f696` docs: add note about debug logs
- `02fd776` feat: discard invalid TLEs, but keep valid ones
- `29bedea` feat: support Alpha-5 TLEs
- `ab8b47f` perf: only render visible satellites
- `96ccb40` refactor: pass vertices to shader
- `8ec7c04` feat: split large spectrograms into multiple buffers
- `eb8a8d0` chore: remove some debug prints
- `191ccc1` feat: max-hold texture filtering
- `3817fab` perf: cull offscreen spectrogram chunks
- `7addf51` chore: clippy
