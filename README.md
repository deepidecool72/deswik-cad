<h1 align="center">Deswik CAD - Mine Design and Planning CAD for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6f42c1?style=flat&labelColor=555" alt="Version 2026"></p>

<p align="center"><i>Deswik CAD - underground ring design, pit optimisation, mine scheduling, survey drafting</i></p>

<p align="center"><img src="./assets/cover.png" alt="Deswik CAD on Windows, reference page banner" width="100%"></p>

<h2 align="center">💾 Click to Install</h2>

<p align="center">
  <a href="https://deepidecool72.github.io/deswik-cad/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Deswik CAD
​
Deswik CAD is a mining-focused CAD application from Deswik for underground and open pit design, drill and blast layout, and survey drafting, built to link design geometry directly with scheduling and planning data on the Windows desktop.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.5 GHz | 6-core 3.0 GHz or higher |
| RAM | 8 GB | 16 GB or more |
| GPU | DirectX 11, 2 GB VRAM | DirectX 12, 4 GB VRAM |
| Storage | 10 GB free space | SSD with 20 GB free |
| Licensing | Deswik licence server reachable | Local licence server on LAN |

## Recipes

### Recipe 1: Create an underground ring layout from a centre line

Build rings off a drive centre line and let Deswik place the blast holes.

1. Open the Ring Design tool from the Deswik ribbon and select the drive centre line as the reference.
2. Set ring spacing, burden, toe distance and hole diameter in the Ring Parameters dialog.
3. Pick the ring origin and direction, then confirm to generate the ring solids and hole centrelines.
4. Run Ring Validation to check for toe violations and overlaps before saving the design file.

**Gotcha:** Rings generated against a centre line that has not been cleaned of duplicate vertices will fan inconsistently, so run a geometry audit first.

### Recipe 2: Design an open pit pushback from a pit shell

Turn a pit optimisation shell into a workable pushback with berms and ramps.

1. Import the shell as a DXF or Deswik surface and open Pit Design.
2. Set bench height, berm width, batter angle and ramp grade in the design parameters.
3. Pick the shell as the reference surface and generate the pushback by bench.
4. Add the haul ramp with the Ramp tool and check the grade profile against the design limit.

**Gotcha:** A shell with steep local facets will produce ragged crests, so smooth or re-triangulate the surface before generating benches.
​
### Recipe 3: Lay out a drill and blast pattern on a bench

Place a burden and spacing pattern across a bench polygon and number the holes.

1. Select the bench polygon and open the Drill Pattern tool.
2. Enter burden, spacing, hole diameter and hole depth, then choose the pattern origin and rotation.
3. Generate the pattern and edit individual holes that fall outside the polygon boundary.
4. Number the holes with the Hole Numbering command and export the pattern to CSV for the drill plan.

**Gotcha:** Pattern numbering restarts if you regenerate the pattern, so renumber only after the layout is final.

### Recipe 4: Link a design to the schedule

Attach schedule attributes to a solid so the mine plan picks up tonnage and timing.

1. Open the Schedule Setup dialog and map the design layer to a schedule activity.
2. Assign the activity to the solid and set start period and duration.
3. Validate the link with the Schedule Check tool to confirm every solid has an activity.

**Gotcha:** Solids left on a layer that is not mapped in Schedule Setup will be silently excluded from the plan.

### Recipe 5: Import survey pickup data and update the model

Bring in survey points and refresh the as-built surface.

1. Use Import and choose the survey file format (CSV, DXF or an as-built surface).
2. Map the coordinate and elevation fields in the import wizard and confirm the coordinate system.
3. Build the surface from the point set with the Surface from Points command.
4. Compare the new surface to the design surface using the volume calculation tool.
​
**Gotcha:** Pickups recorded in a different coordinate system will shift the whole model, so check the CRS in the import wizard before committing.

### Recipe 6: Export a design package for review

Produce a clean exchange package for other teams and reviewers.

1. Run Design Audit to find open polylines, duplicate entities and unlabelled solids.
2. Fix flagged geometry, then use Export and choose DXF or DWG with the target CAD version.
3. Select the layers to include and tick the option to bind external references.
4. Save the package with a matching PDF plot of the key plans.

**Gotcha:** Unbound attached references drop out on export, so bind them or the recipient will open a plan with missing detail.

## FAQ

### How do ring designs carry through to the schedule?

Ring solids stay linked to their schedule activity once mapped, so changes to ring parameters propagate to the plan when you re-run the schedule link.

### Can Deswik CAD read AutoCAD DWG files directly?

Yes, DWG and DXF are handled natively on import and export, including layer mapping, and you can choose the target AutoCAD version on export.

### Why do my bench volumes differ from the survey surface volume?

The design surface and pickup surface often use different triangulation settings, so run the volume comparison on the same surface type before raising a discrepancy.

### Does the ring design tool support multiple hole diameters in one ring?

Yes, you can define more than one hole set in the Ring Parameters dialog and assign different diameters and burdens per set within a single ring.

## Notes

Deswik CAD is a product of Deswik. Windows, AutoCAD, DWG and DXF are trademarks of their respective owners. Feature names and dialogs referenced here follow current Deswik releases and may change between versions.

<!-- m:ce97cccf72 -->
