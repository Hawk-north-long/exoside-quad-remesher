<h1 align="center">Exoside Quad Remesher - Automatic Quad Retopology Tool for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-166534?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-4c9a2a?style=flat" alt="Release v1.0"></p>

<p align="center"><i>Exoside Quad Remesher - quad remeshing, retopology, triangle mesh conversion, 3D scan cleanup, sculpt topology</i></p>

<p align="center"><img src="./assets/cover.png" alt="Exoside Quad Remesher on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Setup on Windows 10/11</h2>

<p align="center">
  <a href="https://hawk-north-long.github.io/exoside-quad-remesher/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Exoside Quad Remesher

Exoside Quad Remesher is a Windows application by Exoside that converts triangle-heavy meshes, scans, and sculpts into quad-dominant topology. It runs as a standalone tool and as a plugin inside major DCC packages, using guided curve and density controls to steer the remesh result.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit | Windows 11 64-bit |
| CPU | Quad-core 2.0 GHz | 8 cores or higher |
| RAM | 8 GB | 32 GB for dense scans |
| GPU | DirectX 11 capable | Dedicated GPU, OpenGL 4.3 |
| Storage | 500 MB free | SSD with 5 GB scratch space |
| Mesh input | Closed manifold, under 1M tris | Watertight scan under 5M tris |

## Recipes

### Recipe 1: Remesh a photogrammetry scan into quads

Turn a triangulated scan into an evenly spaced quad cage.

1. Open the scan in the host DCC or the standalone app and check for holes.
2. Launch Quad Remesher and set Target Quad Count to match your downstream budget.
3. Enable Adaptive Size and paint density higher on the face, lower on the torso.
4. Click Remesh, then inspect the output for pinched poles around ears and hands.

**Gotcha:** Open boundaries get stitched shut, so fill holes before remeshing if you need the scan to stay open.

### Recipe 2: Guide edge loops along a character's limb

Force loops to follow an arm or leg so deformation behaves predictably.

1. Draw curve guides in the host viewport along the limb axis, one per side.
2. Assign the curves as Edge Loop guides in the Quad Remesher panel.
3. Set Target Quad Count and lower Adaptivity so the guides dominate.
4. Run Remesh and compare loop placement against the guides.

**Gotcha:** Guides that cross each other or end inside the mesh break the loop flow, so keep each curve clean and on the surface.

### Recipe 3: Retopologize a sculpt for animation

Get animation-ready topology from a high-res ZBrush or Blender sculpt.

1. Decimate the sculpt to a workable density and export an OBJ or FBX.
2. Import into the host, open Quad Remesher, and pick the Character preset.
3. Paint Adaptive Density to put more quads on the face and hands.
4. Run the remesh, then bake detail from the original sculpt via a normal map.

**Gotcha:** Remeshing straight from a multi-million-tri sculpt without decimation can exhaust RAM; pre-decimate to a few million triangles first.
​
### Recipe 4: Use symmetry to remesh only half a model

Halve remesh time and keep both sides identical.
​
1. Enable Symmetry in the Quad Remesher settings and pick the mirror axis.
2. Add symmetry curve guides so loops mirror the same way.
3. Set the Target Quad Count for the full model, not the half.
4. Run Remesh and check the seam at the symmetry plane for poles.

**Gotcha:** Asymmetric guide curves get snapped to the mirrored side, so remove any one-sided guides before enabling symmetry.

### Recipe 5: Batch process a folder of props

Remesh many assets at once without opening each file.

1. Open the batch or background remesh option in the standalone app.
2. Add the folder of OBJ or FBX files and pick an output directory.
3. Set one Target Quad Count and Adaptivity value for the whole run.
4. Start the batch and review the log for failed or open meshes.

**Gotcha:** A single value for all props rarely fits, so split the batch by asset size class before running.

### Recipe 6: Fix bad topology after a remesh

Clean up stretched quads and stray triangles from a first pass.
​
1. Compare the remesh output against the source with a wireframe overlay.
2. Paint extra Adaptive Density on stretched regions.
3. Add Edge Loop guides where the first pass drifted away from features.
4. Re-run the remesh and merge or dissolve any remaining problem quads by hand.

**Gotcha:** Pushing Target Quad Count too high to fix stretching produces tiny slivers, so adjust density and guides instead of raw count.

## FAQ

### Does Quad Remesher work as a plugin inside Blender or 3ds Max?

Yes, Exoside ships plugin builds for several DCC packages in addition to the standalone Windows app. Install the build that matches your host and version.

### What mesh formats can it read?
​
OBJ and FBX are the usual interchange formats, and the plugin versions drink directly from the host scene. Check the export settings for triangulated, manifold input.

### Can I keep the UVs from the original mesh?

The remesh generates new topology, so originals UVs do not carry over cleanly. Transfer UVs or rebake textures from the high-poly source after remeshing.

### Why does the remesh output look uneven on small details?

Adaptive Density and guide curves control local resolution. Paint density on the details and lower Adaptivity so the solver respects those regions.

## Notes

Exoside Quad Remesher is developed and sold by Exoside. Windows, Blender, 3ds Max, Maya, ZBrush, and other product names are trademarks of their respective owners. Feature names and dialog labels may differ between the standalone app and each plugin build.

<!-- m:a32359efec -->

