# rv-sim

This is a RISC-V simulator powered by [dasm](https://github.com/DvvCz/dasm).  
It's meant to supercede [RARS](https://github.com/TheThirdOne/rars), which hasn't received development in 2 years.

## Note ⚠️

This project is in very early development.  
Nothing is final and things may be rough around the edges.  
Don't let the issues discourage you, but don't rely on this either.

## Showcase

![Example](./assets/rv-sim.png)

## Why not continue with RARS?

I actually tried initially - there is a more maintained [fork of RARS](https://github.com/rarsm/rars). But my changes have stalled there, and development seems slow.

Regardless, there's fundamental issues with RARS:

1. It's an old codebase, it's based on [MARS](https://dpetersanderson.github.io/Help/MarsHelpIntro.html) which was last released in 2014!
2. It's written in Java. The language is already on its way out, [with replacements like Kotlin](https://kotlinlang.org/docs/comparison-to-java.html) and a general negative view upon it by developers.
3. The ecosystem is stagnant. The UI is built on Swing, which is pretty much in maintenance mode.