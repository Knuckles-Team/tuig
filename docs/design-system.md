# Native presentation

Ratatui owns terminal rendering. Every colour is a role in `work/look.rs`. The palette
canopy, dark and light, is generated from the shared design tokens. Text has a contrast of
4.5 or more on its ground in every palette. A state always has its own sign and word, so
it can be read without colour too. A terminal with 256 colours gets the nearest ones.

A sign moves only while a turn runs, and `AGENT_REDUCED_MOTION` keeps it still. At rest
the window draws no frame.
