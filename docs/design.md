# Design

## Principles

- The lab is watched, never played: nothing steers a life form. A click only picks one to
  inspect. What one changes is the lab: its settings (`Knob`) and the speed of time.
- The simulation (`sim/`) knows nothing of rendering. It advances in fixed steps of 1/60 s with a
  single seeded generator, so a seed and a set of settings always grow the same lab, whatever the
  speed it is watched at. The app runs as many steps per frame as the speed asks (at most 240,
  then it simply runs slower).

## DNA

64 bases, A C G T, read as 16 genes of 4 bases. A gene is a base-4 number, first base heaviest,
0 (AAAA) to 255 (TTTT), mapped linearly onto its trait's range (`Traits::of`). The genes, in
strand order: size, lobes, lobe depth, irregularity, membrane, repair, hue, vividness, drift,
wander, pulse, nucleus, fertility, stability, lifespan, spin.

The body's outline is computed, not stored: lobes (a cosine), irregular waves whose phases come
from the strand's fingerprint, and a breathing pulse.

## Fusion

Two grown, rested, living life forms that touch make a child, if the population is under its
maximum (`dna::fuse`):

1. each parent's strand is copied, each base miscopied with probability `copy_error`;
2. the copies are crossed over at 1 to 3 random points;
3. each gene has a 12 % chance to be blended base by base from both copies;
4. 4 % chance that one gene is overwritten by a copy of its neighbor (duplication);
5. 3 % chance that one gene's bases are reversed (inversion).

The parents stay, and rest for their fertility's time (times the `fusion_rest` setting). The child
is born at 45 % of its size, grows for 4 s, and rests before its first fusion.

## Rays

A Poisson process (`ray_rate` per second) of bands across the whole square, each with a random
center, angle, width, strength and duration around the settings' means, flashing in and fading
out. A life form in a band loses `strength × intensity` membrane per second (its repair gene
mends it), and mutates one random base with probability
`ray_mutagen × strength / 100 × intensity × (1 − stability)` per second. A membrane worn to zero
ruptures: the life form dissolves in 1.6 s.

## Contacts

Life forms are sorted into 48-unit cells each step; only pairs in the same or neighboring cells
are tested. Touching pairs are pushed apart and turned away from each other.

## Headless

`adn-headless` runs several labs on Tokio's blocking pool (one per seed), reporting through a
channel; Ctrl+C stops them and still prints the summary. Tokio is not in the web build.
