# Changed libraries

Copies of [miniquad](https://github.com/not-fl3/miniquad) 0.4.11 and [quad-snd](https://github.com/not-fl3/quad-snd) 0.2.8, both MIT or Apache 2.0. Every change is marked `pixcs:`.

- miniquad, on Windows: tries five kinds of OpenGL context one after the other instead of one, takes a slow driver if there is no fast one, and says which driver it found when nothing works. Odd answers from drivers and mice no longer stop the game.
- miniquad, everywhere but on Android and the web: if a driver refuses a `#version 100` shader, the same shader is offered in the words of OpenGL 3.
- miniquad, everywhere but on Android and the web: a driver older than OpenGL 4.1 has no `glClearDepthf` and one older than 3.3 may not draw many copies at once. Both have a stand-in now, so OpenGL 3.0 is enough.
- quad-snd, on Windows: no loudspeaker, or one that is unplugged, means silence until there is one again, not a panic.
