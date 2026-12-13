<h1 align="center">Pixar Renderman - Professional Renderer for VFX and Animation for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-4c9a2a?style=flat" alt="Version 2026.1"></p>

<p align="center"><i>Pixar Renderman - path tracing, RIS, XPU hybrid rendering, shader authoring</i></p>

<p align="center"><img src="./assets/cover.png" alt="Pixar Renderman on Windows, reference page banner" width="100%"></p>

<h2 align="center">⚙️ Setup Assistant</h2>

<p align="center">
  <a href="https://chopracuong1.github.io/pixar-renderman/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Pixar Renderman
​
Pixar RenderMan is a renderer suite from Pixar Animation Studios, used in VFX and feature animation. It provides path tracing, the RIS architecture, XPU hybrid CPU/GPU rendering, and a shading language (OSL) on Windows 10/11.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 64-bit (21H2) | Windows 11 64-bit (23H2) |
| CPU | 4-core x86-64 with SSE4.2 | 16-core or higher |
| RAM | 16 GB | 64 GB or higher |
| GPU | Not required for RIS | NVIDIA RTX with current Studio driver for XPU |
| Storage | 20 GB free for install and caches | NVMe SSD with separate texture drive |
| Display / licensing | 1920x1080, Pixar license server reachable | Dual 4K, local license server |
​
## Recipes

### Recipe 1: Switch a scene from RIS to XPU

Render the same frame on CPU and GPU to compare speed and noise.

1. Open your scene in Maya or Blender, then select the RenderMan renderer in the render settings.
2. In the RenderMan Preferences, set the Render Mode to XPU and confirm the GPU device list shows your RTX card.
3. Lower the max samples to 64 for the test and keep adaptive sampling enabled.
4. Render a single frame, then repeat with RIS on CPU and compare the AOVs side by side.

**Gotcha:** XPU falls back silently to CPU if the driver is old, so check the render log for the device line before trusting the timing.

### Recipe 2: Author a custom OSL shader and load it

Compile an OSL pattern and use it on a surface in the shading network.

1. Write the `.osl` file, then run `oslc myshader.osl` from a RenderMan command prompt to produce `myshader.oso`.
2. Copy the `.oso` file into the scene's shader search path or set `RMAN_SHADERPATH` to its folder.
3. In the shading network, add a PxrOSL node and point it at the compiled shader name.
4. Connect the node output to the surface shader and render a test frame to confirm it evaluates.

**Gotcha:** DSO and OSL search paths are resolved at render launch, so restart the render or re-open the scene after editing `RMAN_SHADERPATH`.

### Recipe 3: Bake point clouds for occlusion and reuse them

Speed up a heavy shot by baking ambient occlusion once and reading it back.

1. Add a PxrBakePointCloud node and set the bake target to a `.ptc` file path.
2. Set the shading to bake the occlusion or subsurface channel you need, then render one frame to generate the point cloud.
3. Swap the live occlusion node for a PxrPointCloudReader pointed at the same `.ptc` file.
4. Re-render the sequence and confirm the bake file resolves from the render log.

**Gotcha:** Point clouds are camera-independent but scale-dependent, so re-bake after any scene scale or unit change.

### Recipe 4: Set up a denoise pass with the denoiser

Reduce final-frame noise without re-rendering at higher sample counts.

1. In the render settings, enable the denoiser and choose either the interactive or batch denoise mode.
2. Make sure the beauty AOV and the required auxiliary AOVs (albedo, normal, depth) are enabled.
3. Render the frame, then check the denoised output in the rendered image viewer.
4. If artifacts appear on motion blur, raise the sample count slightly and re-denoise.

**Gotcha:** Denoising a beauty pass without the matching auxiliary AOVs produces smeared edges, so verify the AOV list before rendering.

### Recipe 5: Export and render a USD scene with RenderMan

Render a USD stage without opening a DCC application.

1. Export the scene from Maya or Blender as a `.usd` or `.usdc` file with the RenderMan schema applied.
2. In the RenderMan distribution, open the `usd` command-line tools and run the render against the stage file.
3. Set the output path and resolution on the command line, then launch the render.
4. Inspect the resulting EXR in your compositor and confirm AOV names match the stage.

**Gotcha:** USD stages keep relative asset paths, so the working directory at launch must match the folder used during export.

### Recipe 6: Diagnose a black or missing texture in the render

Track down a texture that renders correctly in the viewport but not in the frame.

1. Open the render log and search for the texture filename to confirm the read attempt.
2. Check the texture search path setting and verify the file extension matches the actual on-disk format.
3. Convert the texture to a tiled `.tex` with the texture converter if the source is an EXR or a large TIFF.
4. Re-render one frame and confirm the texture now resolves.

**Gotcha:** The renderer will not fall back to a missing texture silently when the path resolves but the format is unsupported, so convert first and retest.

## FAQ

### Does RenderMan on Windows render on the GPU without a DCC?
​
Yes. The XPU mode runs on RTX GPUs, and the standalone and USD-based tools can render without opening Maya or Blender, provided the license and driver are in place.

### Which file format should I use for textures?

Convert source images to the tiled `.tex` format with the included texture converter. It improves memory behavior during render and avoids repeated decoding per frame.

### Can I run RenderMan over a network render farm on Windows?
​
Yes. RenderMan supports checkpointed rendering and works with common render managers, with the license server configured to hand out batches to farm nodes.

### What is the .oso file next to my .osl shader?

The `.oso` file is the compiled form of the OSL pattern. The renderer loads the `.oso`, not the `.osl`, so recompile after every edit.

## Notes

RenderMan is a trademark of Pixar. Windows is a trademark of Microsoft. Screen captures and menu names may differ between RenderMan releases; verify against the installed version's documentation.

<!-- m:37bf2934a7 -->
