# Changelog

All notable changes to blake.bike are recorded here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses
[semantic versioning](https://semver.org/spec/v2.0.0.html).

This file is the single source of release notes: it is published to the GitHub
release when a version is tagged, and it is bundled into the app and shown on
the About card in Settings.

Conventions:

- Add entries under `## [Unreleased]` as you work. `pnpm release` turns that
  section into a dated version heading.
- The paragraph directly under a version heading is the **summary** shown on the
  About card. Keep it to one sentence, written for a rider, not a developer.
- Group the details under `### Added`, `### Changed`, `### Fixed`, or
  `### Removed`.

## [Unreleased]

## [0.7.1] - 2026-12-23

New indoor rides estimate flat-road speed and distance from your power and reference elevation.

### Added

- Set a reference elevation under **Settings → Training and distance** and add **Trainer Speed** under **Settings → Ride screens** to see it alongside **Virtual Speed**.

### Changed

- Virtual speed, saved distance, and FIT exports use the same measured-power model. Gear changes at the same power have no effect on virtual speed. Saved rides keep their original distance.

### Fixed

- The macOS release now builds on a supported GitHub runner.

## [0.7.0] - 2026-12-23

New indoor rides estimate flat-road speed and distance from your power and reference elevation.

### Added

- Set a reference elevation under **Settings → Training and distance**. BlakeBike uses it to estimate air density for each new ride.
- Add **Trainer Speed** under **Settings → Ride screens** to see the speed your trainer reports alongside **Virtual Speed**.

### Changed

- Virtual speed, saved distance, and FIT exports use the same measured-power model. Gear changes at the same power have no effect on virtual speed. Saved rides keep their original distance.

## [0.6.1] - 2026-10-15

Dropdown menus now show their chevron in the app, so it is clear you can change them.

### Fixed

- Dropdown chevrons now show in the app itself. Its security policy was blocking the small built-in images they are drawn with, so 0.6.0 showed plain boxes.

## [0.6.0] - 2026-10-15

Lap timer for drills, %FTP fields, editable repeats, and workouts that roll into a free ride when they finish.

### Added

- **Percent of FTP** ride fields: live, average and max power as a share of your FTP, for the whole ride or the current block, plus your target as a share of FTP. Add them in Settings → Ride screens.
- Repeat blocks are fully editable in the workout builder: add a repeat, set how many times it runs, and add, edit, reorder or remove the steps inside it, or group neighbouring steps into a repeat. The preview stays pinned at the top and shows every repeat played out.
- **Sync from Intervals.icu** now updates your rider weight and first name too. The weight feeds the distance estimate and W/kg. It comes from your newest Intervals.icu wellness weight from the last 90 days (the weight Intervals.icu itself uses for W/kg), or from your Intervals.icu settings if you have not logged one. The name fills the home-screen greeting. The result says which weight was used, from which day, and what each value replaced. To keep the weight and name you enter by hand, turn off **Sync rider profile (weight, name)** in the Intervals.icu card.
- A lap timer for ride screens. Add it in **Settings → Ride screens**, then tap **Lap** or press **L** while riding: it shows the current and last lap times with their average cadence and power. Set it to **Countdown drill** for repeating on/off efforts (30 s on / 30 s off, or one repeating length) with a beep and a flash at every change. Laps stop with the ride clock when you pause, and they are saved with the ride as laps in its FIT file, so Garmin Connect and Intervals.icu show them too.
- A **Total time** ride field that keeps counting through pauses, beside **Elapsed**, which counts only the time you ride. Add it in Settings → Ride screens under Time → Whole ride → Total (with pauses). Ride detail shows both too.

### Changed

- Every dropdown now shows a chevron, so the **Auto** source pickers for power, cadence and heart rate read as something you can change.
- Chart hover tooltips are easier to read: light text on a solid background, with a colour swatch for each line.
- The ride screen's reset buttons say what they reset: **Back to plan** drops a block override, and **Reset bias**, now left of the bias stepper, sets bias back to 100%.
- Reaching the end of a structured workout no longer ends the ride. The same ride keeps recording as a free ride in manual ERG (held at your last target, or eased down to 100 W if the workout ended harder than that), the ride screen says **Workout complete · free riding**, and you end it with **End** when you're done. The saved ride and its FIT file include the extra riding, and the ride still counts as completed.

### Fixed

- W/kg shows a dash instead of an endless number when no rider weight is set.
- FIT files now report pauses the way Garmin and Intervals.icu expect: timer time leaves pauses out, and elapsed time is the wall clock from start to finish. Before, both were set to the time ridden.
- Skipping a workout block no longer counts the skipped time as time ridden, in Elapsed, the saved ride, or its FIT file.

## [0.5.2] - 2026-10-15

blake.bike can find Bluetooth devices on Macs where macOS was quietly blocking it.

### Fixed

- On some Macs, every Bluetooth scan came back empty, even with Bluetooth on and devices nearby. The app was missing the signature macOS uses to tie the Bluetooth permission to it, so macOS never asked. After updating, scan once and choose **Allow** when macOS asks.

## [0.5.1] - 2026-10-15

Scanning tells you when Bluetooth is off or blake.bike isn't allowed to use it, instead of showing an empty list.

### Fixed

- A scan with Bluetooth turned off, or with blake.bike denied Bluetooth permission in macOS, used to find nothing and say nothing. The Devices screen now says which it is and how to fix it (Control Center, or System Settings → Privacy & Security → Bluetooth), and picks up the change on the next scan.

## [0.5.0] - 2026-09-20

Pick which Intervals.icu FTP your power zones sync from.

### Added

- An FTP source setting on the Intervals.icu card: sync your FTP from your indoor FTP (the default), your FTP, or the eFTP Intervals.icu models from your recent rides. Power zones scale from whichever one you pick, and if Intervals.icu has no number there the sync falls back to one it does have and the status line names it.

## [0.4.0] - 2026-09-20

Today's Intervals.icu plan on the home screen, a mirrored Intervals.icu workout library, an honest training-settings sync, and ride screens you build from fields.

### Added

- Ride screens. The live ride view is now several screens you page between with
  the tabs at the top or the ← and → keys, and each screen is a grid of fields
  you choose. A field is a metric (power, cadence, heart rate, speed, watts per
  kilogram, distance, energy, calories, time, target) measured over the whole
  ride or just the block you are riding, shown live, averaged or at its maximum
  — so average power, block average power and max power are all there without
  each being its own card. Fields can be small, wide or full width, and the
  charts, workout timeline, target & bias, time in zone and stats for nerds sit
  alongside them as panels. Build it all under Settings → Ride screens.
- Distance is now estimated live while you ride, by the same model that saves it
  with the session.
- New numbers to put on a screen: energy in kilojoules and the calories that
  burned, average and maximum power, cadence, heart rate and speed, watts per
  kilogram, distance, elapsed time and time remaining.
- Today's planned workout from your Intervals.icu calendar on the home screen: its name, structure, duration and planned load, with Start. With a trainer connected it starts at once; otherwise the Ride page opens with it selected, and it sits at the top of the ride picker marked "Today". A plan without structured steps offers a free ride instead. The next seven days are cached, so the card works offline and says how old the cache is.
- Your Intervals.icu workout library is mirrored into Workouts. Mirrored workouts are labelled with their Intervals.icu folder and planned load, can be ridden and exported like any other, and are read-only: "Edit a copy" makes a local workout from one, and they disappear again when they leave your library or you turn the mirror off.
- The Settings card names the athlete the key belongs to, has separate toggles for the calendar and the library, and says when the mirrors last synced. They refresh when blake.bike starts and when you press Sync now; the training-settings sync stays behind its own button because it rewrites your FTP and zones.
- Saving an Intervals.icu API key now checks it against Intervals.icu first. A rejected key is not saved; being offline says so instead of blaming the key.

### Changed

- Importing a ZWO file now refuses workouts with step elements blake.bike does not understand instead of silently dropping them, and reads the older `SolidState` and `MaxEffort` steps.
- The old "Live ride cards" list becomes the ride-screen editor. Layouts saved
  before this release are carried over as a single screen holding the cards you
  had switched on, in the order you had them.
- The Intervals.icu sync pulls your FTP and maximum heart rate from your cycling sport settings, preferring the indoor FTP when you have set one, and no longer uses the modeled eFTP. Power zones scale from that same number, so the FTP you see and the FTP behind your zones always agree, and the status line names which one was used.
- Heart-rate zones now have their own "Import from Intervals.icu" toggle, next to the power zones toggle in each zone editor. Both are off by default and both are saved with your zone settings.
- After a sync the Settings card reports each item: the new FTP and max heart rate with their previous values, and for each zone set whether it was imported, already up to date, left alone because import is off, not configured on Intervals.icu, or unusable and why.
- Zones imported from Intervals.icu are labelled "From Intervals.icu" in the editor instead of "Custom", and can be reset to derived zones like any other set.
- "Refresh training settings" is now "Sync from Intervals.icu", on the Settings card and on the home screen's FTP card.

### Fixed

- Heart-rate zones were imported on every refresh whether or not you wanted them, replacing hand-edited zones without warning. They are now imported only when their toggle is on, and turning the toggle on over custom zones asks first.
- Pressing Refresh silently saved whatever you had half-typed in the zone editors. The sync button now waits until unsaved profile or zone edits are saved, and says so.
- A failed zone request used to be reported as "Intervals.icu did not return usable training zones" while the FTP was written anyway. The sync is now a single request: if it fails nothing changes and the error says why; if it succeeds, missing zones are reported as not configured rather than as a failure.
- Pausing a ride no longer flashes "Trainer pause not confirmed" every time. The warning now waits to see whether the trainer is actually slow to acknowledge the pause, so it only appears when the trainer really might still be holding resistance.

## [0.3.0] - 2026-09-19

A "Stats for nerds" card for diagnosing your connected devices, and zeroing power meters and trainer spin-downs right from the app.

### Added

- A "Stats for nerds" card for the ride screen, showing what every connected device is actually reporting: its live reading, sample rate, last packet, uptime, signal, battery, drops and bad packets, plus which device is feeding power, cadence and heart rate, and whether a metric has fallen back to another device. It also names the roles with nothing connected. Turn it on under Settings → Live ride cards, where it is off by default and can be reordered like any other card.
- Zero your power meter from its card on the Devices page. The app sends the standard Bluetooth offset-compensation command, refuses to start while the cranks are turning or the meter reads load, shows the offset it came back with and how far it drifted since last time, and remembers it per device so the card and the remembered-device list can say when it was last zeroed. A meter that asks to be zeroed (some raise a flag when they have drifted) is called out on its card.
- Before a ride, if the power meter that will feed power has not been zeroed in the last day, the start screen offers to zero it.
- The trainer's spin-down is remembered the same way, so its card says when it was last calibrated.

### Changed

- One calibration dialog serves both the trainer spin-down and the power meter zero offset, with copy, live readout and cancel behaviour per device. Cancelling a zero offset only stops waiting; cancelling a spin-down still disconnects the trainer, because the spin-down holds control of it.

## [0.2.0] - 2026-09-19

A live workout preview in the builder, a bigger built-in workout library, ride-history chart statistics, and one-click reconnection for remembered devices.

### Added

- Drag across the power or heart-rate chart in a ride's detail view to highlight a section and see its average, maximum, and minimum power and heart rate. Click the chart, press Clear, or press Escape to dismiss it.
- The library now starts with nine built-in workouts instead of one sample: an FTP test, endurance rides at 60 and 90 minutes, tempo, sweet spot, threshold, over-unders, a VO2 max session, and a recovery spin. Each one names its structure and leads its description with duration and zone. The FTP test sits at the top, because every other target is a percentage of your FTP.
- Existing libraries pick up the new workouts too, dated below your own so yours keep the top of the list. A workout of yours that shares a name with a built-in one is left alone, and the old "FTP Builder" sample is removed only if you never edited it.
- The workout builder shows a live picture of the workout as you edit it: blocks are coloured by power zone, ramps slope, free ride is hatched, and an FTP line, time axis, and repeat brackets show the shape at a glance. A stats strip gives duration, average intensity, estimated training stress, and block count. Hover a block or a row to see its counterpart, and click a block to jump to its row.
- A "Connect all" button on the Devices page brings back the most recently used remembered device for every role that has nothing connected, one after another. A sensor that does not answer is mentioned in a calm summary line and can be connected from its card once it is awake; the others connect regardless.

### Changed

- Devices moved down the sidebar to sit just above Settings, so the day-to-day pages (Overview, Workouts, Ride, History) come first.
- Workout thumbnails on the home page, in the library, and in the ride picker, along with the live-ride timeline, are drawn by the same renderer as the builder preview, so ramps, free ride, and watt targets look the same everywhere and long interval sets stay proportional.

### Fixed

- Editing a workout step that targets watts no longer converts it to a percentage of FTP.

## [0.1.0] - 2026-09-19

First release: structured workouts on an FTMS smart trainer, with Bluetooth and ANT+ heart rate, saved locally on your own computer.

### Added

- Structured ERG workouts with a built-in library, workout editor, timeline, and bulk export.
- Free ride mode with manual power control.
- FTMS smart trainer control, including guided spindown calibration.
- Heart-rate monitor support over both Bluetooth LE and ANT+, with battery status.
- Devices hub that remembers your sensors and reconnects them automatically, and keeps the ride going when a sensor drops out.
- Customizable live ride layout: choose which cards appear during a ride and in what order.
- Ride history with power and heart-rate charts, time-in-zone breakdowns, and post-ride metrics.
- Garmin-compatible FIT files written for every ride, plus CSV export and a Garmin Connect upload handoff.
- Intervals.icu integration for importing modeled eFTP, heart-rate zones, and power zones.
- Flat-road distance estimates for trainers that do not report speed.
- Confirmation dialogs and an undo toast for destructive actions, with keyboard dismissal throughout.
- Developer mode, off by default, that keeps simulated devices out of scans until you ask for them.
- Crash, quit, and sleep recovery so an interrupted ride is never lost.
- Linux packaging with udev rules and a diagnostic collector for ANT+ sticks.
