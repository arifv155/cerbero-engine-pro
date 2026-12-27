<h1 align="center">Cerbero Engine Pro - Windows Render Pipeline for Batch Scene Processing for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=1f2328" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-44cc11?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><i>Cerbero Engine Pro, Windows render pipeline, batch scene processing, layered look presets, node-based compositor</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cerbero Engine Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">Start the Installer</h2>

<p align="center">
  <a href="https://arifv155.github.io/cerbero-engine-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## The user
​
A pipeline technical director at a mid-size animation studio, five years on Cerbero Engine Pro, responsible for batch processing shot libraries and handing off graded sequences to lighting and editorial teams.

## Opening question

> Q: What does a typical working day with Cerbero Engine Pro look like for you?

Most mornings start in the Batch Queue, dropping the overnight shot folders and letting Cerbero chew through them while I review flagged frames. The rest of the day is usually small fires: a look preset that reads too warm on one sequence, or a per-shot node tree that needs a tweak before the next batch run.

## On the workflow

> Q: How do you start a new project in Cerbero Engine Pro?

I create a project from a studio template rather than a blank one, because the template already carries our folder conventions and default render targets. Then I point the Scene Ingest panel at the raw folders and let it build the shot list before I touch a single look preset.

> Q: What does the middle of a session usually look like?

Deep in the node compositor, mostly. I keep one monitor on the node graph and one on the viewer, adjusting per-shot nodes while the Batch Queue runs behind it. The Re-queue Changed command is what saves me from manually tracking which shots are stale.

> Q: How do you finish and hand off a job?
​
I run a final pass through the Batch Queue with the delivery profile selected, then check the output log for warnings before anything leaves the machine. The Export Manifest panel gives editorial a clean list of what was rendered and with which look preset version.

## Hot takes

| Topic | Hot take |
| --- | --- |
| Look presets | worth learning early |
| Node graph | best kept shallow |
| Batch Queue | trust the defaults first |
| Per-shot tweaks | overrated until the look is locked |
| Render logging | read it every time |

## Closing question
​
> Q: What would you tell someone starting with Cerbero Engine Pro today?

Set up one shared look preset library on day one and never edit presets inline per shot. It feels like overhead for the first week, then you stop chasing mismatched grades across a sequence, and the Batch Queue becomes predictable instead of a gamble.

## Notes

Cerbero Engine Pro is a product name used here for descriptive purposes. Any trademark rights belong to their respective owners. Behaviour and interface details described reflect one user's experience and may differ across versions.

<!-- m:6d54149eb4 -->
