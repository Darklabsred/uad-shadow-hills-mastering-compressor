<h1 align="center">Uad Shadow Hills Mastering Compressor - Dual-Stage Stereo Mastering Plugin on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-1f6feb?style=flat&labelColor=24292e" alt="Release v1.0"></p>

<p align="center"><i>Uad Shadow Hills Mastering Compressor - dual-stage compression, parallel filters, stereo mastering, Windows VST plugin</i></p>

<p align="center"><img src="./assets/cover.png" alt="Uad Shadow Hills Mastering Compressor on Windows, reference page banner" width="100%"></p>

<h2 align="center">🔧 One-Click Setup</h2>

<p align="center">
  <a href="https://darklabsred.github.io/uad-shadow-hills-mastering-compressor/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Uad Shadow Hills Mastering Compressor

Uad Shadow Hills Mastering Compressor is a Windows audio plugin from Universal Audio that emulates the Shadow Hills Industries hardware mastering compressor. It combines a discrete Class A compressor stage with an optical stage and parallel high and low pass filters for stereo mix and master bus processing.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Intel Core i5 or AMD equivalent | Intel Core i7 or AMD Ryzen 7 |
| RAM | 8 GB | 16 GB |
| GPU | Not required | Not required |
| Storage | 500 MB free for plugin and presets | 1 GB free SSD space |
| Host | VST3 or AAX compatible DAW | 64-bit DAW with VST3 support |

## Recipes
​
### Recipe 1: Insert the plugin on a stereo master bus

Load the compressor on your mix bus to glue a full stereo mix.

1. Open your DAW and select the master or mix bus track.
2. Open the plugin insert slot and choose VST3, then Universal Audio, then Shadow Hills Mastering Compressor.
3. Confirm the plugin window opens in stereo mode, not mono.
4. Set both compressor stage switches to the off position before playback.

**Gotcha:** Inserting on a mono track can collapse the stereo image, so always verify the bus is stereo before loading.

### Recipe 2: Dial in the discrete Class A stage

Use the first compressor stage for gentle peak control on the mix.

1. Set the discrete stage ratio to 1.5:1 or 2:1.
2. Lower the threshold until gain reduction meters show 1 to 3 dB on peaks.
3. Adjust attack to let transients pass on drums.
4. Fine-tune release so the needle settles before the next bar.

**Gotcha:** Pushing the discrete stage past 4 dB of reduction thickens the midrange quickly and can smear stereo detail.

### Recipe 3: Add the optical stage for smooth leveling

Stack the optical compressor after the discrete stage to smooth dynamics.
​
1. Enable the optical stage and leave the discrete stage active.
2. Set the optical threshold so the second meter shows 1 to 2 dB of reduction.
3. Set the optical ratio to a low value near 2:1.
4. Compare bypassed and active using the plugin bypass to check the total effect.

**Gotcha:** Both stages in series add up fast, so keep total reduction near 5 dB to avoid a squashed master.
​
### Recipe 4: Shape tone with the parallel filters

Use the sidechain filter controls to keep lows from triggering compression.

1. Open the filter section and enable the high pass filter.
2. Set the high pass frequency around 80 to 120 Hz to reduce kick pumping.
3. Enable the low pass filter and set it near 8 to 12 kHz to tame cymbal triggering.
4. A/B the filter in and out while watching gain reduction on the meters.

**Gotcha:** The filters affect the sidechain, not the audio output, so the tone you hear stays unchanged.

### Recipe 5: Save a mastering preset for a project

Store your settings so the next session recalls the same compression.

1. Dial in the discrete stage, optical stage, and filter settings.
2. Click the preset menu in the plugin toolbar and choose Save Preset.
3. Name the preset after the project or genre.
4. Reload it later from the preset menu to confirm recall.

**Gotcha:** Presets save threshold and ratio values, but host-specific plugin wrapper settings may not be included.

### Recipe 6: Compare settings with the plugin bypass

Check your work against the unprocessed signal before exporting.

1. Loop a loud section of the mix on the master bus.
2. Click the plugin bypass button to switch between processed and dry.
3. Match output levels roughly using the output gain so the comparison is fair.
4. Keep the setting that holds the mix together on peaks.

**Gotcha:** Louder processed audio sounds better by default, so level match before deciding the compressor helps.

## FAQ

### Does the Shadow Hills Mastering Compressor run as VST3 on Windows?

Yes, the Windows build installs as VST3 and AAX, so it loads in most modern DAWs including those that only accept VST3.

### Can I use both compressor stages at the same time?

Yes, the discrete and optical stages are designed to run in series, and most mastering settings use both together at modest gain reduction.

### What do the parallel filters actually change?

They filter the sidechain signal that drives the compressors, so low and high frequencies trigger less gain reduction without altering the audible output.

### Does the plugin require a Universal Audio interface?

No, the native Windows version runs without UA hardware, but license activation through your UA account is still required.

## Notes

Uad Shadow Hills Mastering Compressor is a Universal Audio product. Shadow Hills Industries and Universal Audio are trademarks of their respective owners. Windows is a trademark of Microsoft Corporation. Plugin behavior and preset formats may differ between releases.

<!-- m:0032634f2a -->

