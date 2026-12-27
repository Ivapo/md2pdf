# The Gauge and Its Errors

A rain gauge is a jar with a known opening. Everything else about it, the funnel, the
narrow neck, the measuring glass, exists to protect one simple claim: that the water
found in the jar is the water that would have lain on the ground beside it, had the
ground been level, sealed and dry. The claim is never quite true. This chapter is
about how far from true it is, and what an observer can do about it.

The unit is a depth. One millimetre of rain is the amount that would cover level
ground to a depth of one millimetre, which is one litre on every square metre. The
size of the gauge does not enter into it: a wide gauge catches more water than a
narrow one, over a wider opening, and the two depths agree. That is why records from
different instruments can be compared at all.

## The parts of a gauge

The common pattern has changed little in a century. A sharp-edged brass rim fixes the
area of the opening. Below it a funnel leads the water into a narrow-necked bottle,
and the bottle stands inside a can that is sunk part of the way into the ground.
[](#fig:gauge) shows the arrangement in section.

![A section through a rain gauge, showing the rim, the funnel, the bottle and the outer can](gauge.svg)

: A gauge in section. The funnel empties into a bottle with a narrow neck, which keeps
the water from drying out before it is read. {#fig:gauge}

Each part answers a particular way of losing water. The rim is sharp so that a drop
which strikes it falls clearly inside or clearly outside. The funnel is deep so that
drops do not splash back out. The neck is narrow so that air does not move over the
stored water and carry some of it away. The can is sunk so that the bottle stays near
the temperature of the soil, which is cooler than the air on a summer afternoon.

The measuring glass is the last part, and the one most often lost. It is much narrower
than the funnel, so that a small depth of rain stands as a tall column that is easy to
read. A glass belongs to one size of gauge. Read a gauge with the glass from another
and every figure is wrong by the same factor, which is the kind of mistake that can
live in a record for years because nothing in the record looks odd.

## Where to put it

The gauge should stand on level ground, away from anything that shelters it or drips on
it. The usual rule is that an object should be at least twice as far away as it is
tall: a tree of eight metres should stand at sixteen metres or more. The rule is a
compromise. A gauge in the middle of an empty field is free of shelter but fully open to
the wind, and the wind turns out to be the larger problem.

Observers have argued about this for a long time. One careful study placed six gauges
of the same make in one garden and found that the most and the least sheltered differed
by a tenth over a year [@marsh1998]. No gauge in the garden was broken, and no reading
was careless. The difference was only a matter of where each one stood.

Three questions are worth asking before the first reading is taken:

1. Is there anything within twice its own height of the gauge?
2. Will that still be true in ten years, when the hedge has grown?
3. Can the observer reach the gauge every morning, in every kind of weather?

The third question decides more records than the first two. A perfect site that nobody
visits in January gives a record with a hole in it, and a hole is harder to repair than
a small and steady error.

## What the wind does

Air has to go around the gauge. As it rises over the rim it speeds up, and the smallest
drops are carried across the opening instead of falling into it. The effect is slight in
heavy summer rain, when the drops are large. It is serious in drizzle, and for snow it
can take away half of what should have been caught.

The loss always has the same sign. A gauge in the wind catches too little and never too
much, so averaging many readings does not remove the error; it only makes the wrong value
look more certain. This is the difference between a *random* error and a *systematic*
one, and it returns in every chapter of these notes.

> A thousand readings from a badly placed gauge tell you, with great precision, how much
> rain falls into a badly placed gauge.

Several remedies are used. A turf wall around the gauge lifts the wind gently over it. A
ring of loose metal leaves breaks up the flow close to the rim. The surest is a pit, with
the rim level with the ground and a grid around it to stop splashes. A pit gauge is taken
as the reference in most comparisons, and it is too much trouble for almost everyone
else.[^pit]

[^pit]: A pit fills with leaves in autumn and with water in a wet winter, and either one
    spoils the reading it was dug to protect.

## Water that is never read

Some rain wets the funnel and dries there. After each shower a thin film is left on the
metal, a tenth or two tenths of a millimetre, and it never reaches the bottle. For a long
wet day this hardly matters. For a month of short showers it adds up, because the loss is
paid once for every shower and not once for every millimetre.

[](#tab:losses) gathers the usual sizes of these errors. They are rough, and they differ
from place to place, but their order rarely changes: wind first, wetting second, and
everything else some way behind.

| Source of loss      | In rain   | In snow   | Can it be corrected? |
| :------------------ | --------: | --------: | :------------------- |
| Wind over the rim   |   2–10 %  |  10–50 %  | In part              |
| Wetting the funnel  |    2–8 %  |    1–5 %  | Yes, by counting showers |
| Evaporation         |    0–4 %  |    0–1 %  | Hardly               |
| Splash in or out    |    1–2 %  |      0 %  | No                   |

: Typical losses from a standard gauge, as a share of the true depth. {#tab:losses}

A correction for wetting is simple. If a month had $n$ separate showers, and each left a
film of depth $w$ on the funnel, then the true depth is close to

$$
P = P_g + n w
$$ {#eq:wetting}

where $P_g$ is the depth that was read. [](#eq:wetting) shows why an observer who writes
down only the monthly total has thrown something away. The number of showers cannot be
recovered later, and without it the correction cannot be made.

## Questions

1. A gauge has an opening of 200 square centimetres and holds 340 cubic centimetres of
   water. What depth of rain fell?
2. A month has 22 showers and a reading of 61 millimetres. The film left on the funnel is
   0.2 millimetres deep. What is the corrected depth, and what share of it was lost?
3. Why does a wider funnel not reduce the loss from wind?
