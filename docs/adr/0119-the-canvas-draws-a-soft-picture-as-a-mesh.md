# ADR-0119: The canvas draws a soft picture as a mesh

- **Status:** Accepted
- **Date:** 2026-12-27
- **Refines:** [ADR-0053](0053-module-anatomy-and-face-archetypes.md) (module faces)
- **Related decisions:** [ADR-0107](0107-the-canvas-draws-an-image-for-the-fractal.md) (the image, which stays the fractal's alone)
- **Specification:** [Module faces, The decay face](../design/module-faces.md#the-decay-face)
- **Decided by:** Brylie, 2026-12-27, who chose the soft picture of a reverb from drawings. This ADR says how the canvas draws it.

## Context

A reverb has no lines in it. Its sound is a cloud that spreads, thins, and is gone, and the high sounds go first. Brylie chose a picture that looks like that: a soft glow with time to the right and pitch upward.

The canvas draws boxes, lines, arcs, text, and one image. It has no soft fill, whose brightness and hue change from place to place.

## Options considered

1. **The fractal's image (ADR-0107).** It exists. But it holds one number for each point, so a second one for the hue changes its form. It is worked out for each pixel, and a soft picture has far less in it than that. And its ADR keeps it for the fractal.
2. **A shader that works out the picture for each pixel.** Sharp at every zoom. But it costs the graphics card the whole sum in every frame, and the picture then comes from other code than the sound.
3. **A mesh:** a grid of points, each with its own brightness and hue, blended evenly between. The module's own code gives the points. The graphics card does the blend, which is what it is best at.

## Decision

Option 3.

- **A face may draw one mesh, over its well.** It is one grid of points. Each point has two numbers: how bright it is, and its place on the [scale of hues](../design/visual-system.md#a-scale-of-hues). The style turns the two into a colour as the mesh is drawn.
- **Its points are built and sent only when a setting that the face shows changes.** A frame, a pan, a zoom, a change on another tile, or a turn of a setting that the face leaves out builds and sends none.
- **What moves is a light, and it is a few values a frame:** where it is, and how strong. At rest there is no light, and nothing asks for frames.
- **When a face may use it:** its subject is a soft field, which lines cannot tell. A curve, a level, or an echo stays lines and shapes: they are sharp at every zoom, and they are easier to read.
- **Its limits:** one mesh to a face, and at most 4,096 points. The module's own code gives the points, from the numbers the sound uses. The module's specification says in plain words what is simplified.
- **It shows no bands.** The shader adds noise of less than one step of colour.

**How it divides the work with the image of ADR-0107.** The image is for a picture with fine detail at every pixel, as the set of the fractal has, and that ADR stands as it is: one brightness for each pixel, two colours, and the fractal alone. The mesh is for a picture with no fine detail, where a few thousand points and an even blend look the same as every pixel would.

## Consequences

- The canvas gets one more pipeline, one buffer of points for each mesh on screen, and one list of triangles that all meshes of one size share. A lost graphics device drops them, and the next frame makes them again.
- A mesh says nothing to a screen reader, so the face's spoken line has to say what it shows.
- A soft edge has little contrast. So with increased contrast a mesh gets an edge, a line with at least 3:1.
- Two counters, of builds and of sends, let a test say that a frame does neither.
