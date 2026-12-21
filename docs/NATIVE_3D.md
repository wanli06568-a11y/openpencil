# Native 3D stage

Click the cube below the hand tool or choose **Create 3D shape** in the shape picker.
The editor creates a native stage on the active page. The model is saved inside the
`.op` file. [Open the pavilion](examples/native-3d.op) for a small example
combining editable solids with a custom roof.

## Edit the model

The stage toolbar shows Move, Rotate, Scale, Orbit and Exit from left to right.
Hover for labels. While editing a stage, the inspector presents only model
properties. The regular 2D controls return on exit. Open the compact AI
composer at the lower left to work with an agent.

- In Layers, expand the stage. Click a part to select it. The eye and lock icons
  work for individual parts and groups. Groups organize parts and support bulk
  visibility and locking. Each part has its own transform.
- Use **Move**, **Rotate** or **Scale**. Drag the colored arrow, ring or square
  for X (red), Y (green) or Z (blue). A drag is one history step. Click the
  model to pick a visible part. Drag the background or choose **Orbit** to
  change the view. The orientation widget snaps to the side, near-top and front
  views. The wheel adjusts editor magnification. The inspector's zoom sets the
  saved view. Stop auto-spin before using a handle.
- Click a part name to rename it, or edit its hex color, XYZ coordinates,
  dimensions and angles directly. View zoom accepts percentages. Enter
  commits an edit and Escape discards an active input before leaving the stage.
- Use **Add** for a new sphere. For a custom mesh, expand the mesh row to
  reveal the primitive shapes.
  Choosing a primitive on a custom surface replaces that surface. Use undo to
  restore it. The editor can duplicate or remove a part, retaining at least one.
- **Exit** or Escape restores the 2D layout. Move and resize the outer layer there.
  Select the layer in Layers or click **3D stage** to resume editing.
- **Export GLB** in the inspector writes the visible parts of the selected
  stage. The file carries one named mesh node per part, its group, local
  translation, quaternion, scale, normals, PBR material and optional vertex
  illumination. 100 stage units equal one meter. Camera movement, spin, the
  grid, 2D siblings and tool handles stay in the editor. Static PNG and PDF
  export use the saved camera. Keep the source document for editing.
- To open a stage directly on desktop, pass `--3d-stage file.op`. A separate
  single-instance port lets it coexist with the regular 2D editor.

## Model authoring tools

Use the full MCP catalog or a connected chat/design agent. The same native
model is shared by the stage, tool calls and export. Have the agent list the
page with `batch_get` before editing an existing node.

Example arguments for `create_3d_scene`

```json
{
  "name": "Signal light",
  "x": 32, "y": 32, "width": 480, "height": 480,
  "scene": {
    "yaw": 24, "pitch": 12, "shadows": true,
    "parts": [
      {"group":"Stand","id":"Base","kind":"cylinder","size":[125,18,125],"at":[0,-68,0],"color":"#344259"},
      {"group":"Stand","id":"Stem","kind":"cylinder","size":[21,78,21],"at":[0,-22,0],"color":"#D49C4E"},
      {"group":"Light","id":"Bulb","kind":"sphere","size":[94,94,94],"at":[0,55,0],"color":"#FFC665","emission":0.6}
    ]
  }
}
```

Use the returned `nodeId` in the following calls.

| Tool | Example arguments |
| --- | --- |
| `get_3d_scene` | `{"nodeId":"n1"}` |
| `update_3d_scene` | `{"nodeId":"n1","part":{"id":"Bulb","color":"#76F2C6"},"view":{"yaw":45}}` |
| `export_nodes` | `{"nodeIds":["n1"],"format":"glb"}` |

An update merges the fields of a named part. New parts require `kind`.
Use `removePart` to delete by id. The full MCP export returns
`files[].bytes_base64`. Camera controls include yaw, pitch, light azimuth,
zoom, shadows, spin, vertical field of view (`fov`, 6–100 degrees) and indirect
illumination (`fill_light`, 0–1). The stage origin is at the center, +Y up, +Z toward
the viewer at zero yaw. Rotations are XYZ Euler angles in degrees.

`kind` supports `box`, `sphere`, `cylinder`, `cone`, `torus` and `capsule`.
For a custom surface, add `surface` as an array of counterclockwise triangles.
Each triangle contains three xyz positions in the centered unit cube (−0.5
through +0.5). `size` scales the surface. Editing a transform, group, material
or color leaves the custom surface intact. Omit `kind` during these updates.
The read tool returns triangle counts instead of the packed geometry.
## Carved relief and tapered paths

Choose **Add** and then **Relief** or **Sweep** to try an editable template.
On a custom mesh the shape choices are behind the geometry disclosure. The
inspector edits profile width and, for relief, the depth multiplier. The profile
lives in the source document so edits regenerate the mesh without flattening it.

To build a custom profile, supply an object for `part.surface`. Here is a
carved plaque with a curved ridge above it.

```json
{
  "sides": 12, "thickness": 1, "depth": 1,
  "sweeps": [[[-0.38,0.23,0.06,0.04],[0,0.36,0.1,0.05],[0.37,0.23,0.12,0.008]]],
  "relief": [{
    "origin": [-0.45,-0.45,0], "u": [0.9,0,0], "v": [0,0.9,0],
    "offset": [0,0,0.08], "grid": [64,64],
    "lines": [[[0.1,0.24,0.075],[0.5,0.67,0.035],[0.9,0.24,0.075]]]
  }]
}
```

- Each sweep is a list of `[x,y,z,radius]` points. Tube sections use a
  transported frame with 3–40 sides. Use a smaller radius toward a tip.
- A relief is a grid on the plane spanned by `u` and `v` from `origin`.
  Its strokes use `[u,v,radius]` in the patch's own unit square. The
  displacement at each ridge is `offset` times `depth`. Use 3–180 grid cells
  per edge, thickness 0.05–3 and depth −3 to 3. Keep generated coordinates
  inside the local cube. A rejected edit leaves the previous shape intact.
- `get_3d_scene` with `nodeId` and `partId` returns the named part and its
  sculpt recipe when available. Send the modified surface back in a patch
  to that part. Source triangles without a recipe report a null surface.

## Surface and lighting

Expand **Material** for plain color, stone, gold, iron, timber, glaze, snow or
silk. A preset seeds the numeric settings. When using the API, specify the
parameters directly. `finish` selects the procedural maps. `roughness`,
`metallic` and `emission` range from 0 to 1. `bump` sets normal strength
(0–4), `tile_size` sets one repeat in model units (0.1–1000) and `smooth`
sets the normal crease angle for custom surfaces in degrees (0–180).

The stage uses directional lighting, a procedural sky reflection, material
response and optional shadows. GLB embeds the albedo and tangent-space normal
textures with UVs, tangents, vertex visibility and standard metallic-roughness
parameters. It contains static geometry. Lighting depends on the receiving
renderer. Retain the original stage for further procedural edits.

## Storage and bounds

The layout rectangle holds a versioned `op:3d ` JSON payload in `explain`.
The native loader turns it into an in-memory model widget. Custom surfaces
use zlib-compressed little-endian float32 triangle positions encoded as base64.
The optional `ao1:` encoding appends three linear visibility bytes per triangle.
The `sc1:` encoding stores a compressed sculpt recipe. The payload is limited
to 24 MiB, 256 named parts, 65,536 triangles per custom surface and 1,200,000
custom triangles per stage. Coordinates span −1000 to 1000.
Sizes span 1 to 1000. Use the inspector or AI tools to edit solid parts and
the AI surface input to author arbitrary faces. The current stage is a part
editor. It does not offer vertex sculpting or GLB import.
