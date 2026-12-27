# From One Point to a Whole Valley

Nobody needs to know how much rain fell into a jar. The question behind the jar is always a
larger one: how much water came down on the fields, or into the river, or onto the roofs of a
town. The jar samples a few hundred square centimetres. The valley may be a hundred square
kilometres. This chapter is about crossing that distance.

It helps to be plain about the scale of the leap. The opening of a gauge is to the valley as a
single letter is to all the books in a very large library. That it works at all is owed to one
fact, which is that rain is not scattered at random. Places close together have similar
weather, and the closer they are the more similar it is.

## The plain average

The simplest estimate for the valley is the average of its gauges, each counted once. If the
gauges are spread evenly and the ground is level, nothing more is needed, and it is worth
trying first in every case.

It goes wrong when the gauges are crowded. Observers live in villages, and villages lie in the
valley floor, where it is driest. Five gauges along the river and one on the hill give an
average that is five parts river, although the hill may cover half of the land. The gauges are
all correct. Their average answers a question nobody asked.

## Giving each gauge its share

A better estimate gives each gauge a weight equal to the area it speaks for. The usual way to
find that area is to give every point of the valley to its nearest gauge. The boundaries fall
halfway between neighbouring gauges, and the map breaks up into plots with straight edges, one
for each instrument. [](#fig:plots) shows a small valley divided in this way.

![A valley outline divided into four plots by straight lines, with one gauge marked in each plot](plots.svg)

: A valley shared among four gauges. Each point belongs to the gauge nearest to it. {#fig:plots}

If gauge $i$ reads a depth $p_i$ and its plot has an area $A_i$, the depth over the valley is

$$
\bar{P} = \frac{\sum_{i=1}^{n} A_i p_i}{\sum_{i=1}^{n} A_i}
$$ {#eq:weights}

When all the plots have the same area, [](#eq:weights) becomes the plain average again, which
is a useful check on the arithmetic. [](#tab:shares) works through the four gauges of the
figure.

| Gauge  | Depth (mm) | Area (km²) | Depth × area |
| :----- | ---------: | ---------: | -----------: |
| Mill   |         48 |         12 |          576 |
| Bridge |         51 |          9 |          459 |
| Farm   |         63 |         27 |        1,701 |
| Ridge  |         90 |         32 |        2,880 |
| Total  |            |         80 |        5,616 |

: The shares of four gauges. The weighted depth is 70.2 millimetres, and the plain average is
63. {#tab:shares}

The two answers differ by seven millimetres. Over eighty square kilometres that is more than
half a million cubic metres of water, enough to matter to anyone downstream.

## Hills

Air that meets a hill has to rise, and rising air cools and lets go of its water. So hills are
wetter than the land around them, often by a great deal, and gauges on hills are few. The share
method takes no notice of this. It carries the reading of the nearest gauge up the slope without
changing it.

One remedy is to measure how depth grows with height and to use that slope where there is no
gauge. In a district with gauges at several heights the rule can be very steady: so many extra
millimetres in a year for every hundred metres climbed. It should not be carried far beyond the
highest gauge. Above a certain height the air has little water left to give, and the rule
that served well on the lower slopes begins to promise rain that never falls [@fenn2012].

Another remedy is to draw the map by hand. A person who knows the ground will bend a line of
equal rainfall around a ridge without being told to. The result cannot be repeated exactly by
anyone else, which is a real objection, and it is often closer to the truth than a
calculation, which is an answer to it.

## How many gauges are enough

Every added gauge helps, and each helps less than the one before it. If the gauges were
independent, the error of their average would shrink with the square root of their number: four
times the gauges for half the error. They are not independent, since neighbours share their
weather, and so the gain is smaller still.

What matters more is the kind of rain. A winter front lies over the whole district for a day,
and two gauges describe it well. A summer thunderstorm may be three kilometres across, and it
can pass between ten gauges without touching one of them. The same network can therefore be
very good in January and nearly blind in July.

This suggests a rule of thumb for planning. Decide first what the record is for. For the water
supply of a town, which depends on the total of a season, a few steady gauges are enough. For
the drains of the same town, which must carry the worst quarter of an hour in ten years, no
ordinary network is dense enough, and the answer has to come from long records at single points
together with a good deal of caution.

## Saying how sure you are

A depth for a valley should never be given alone. Three things belong beside it: how many gauges
it rests on, how they were combined, and how far the answer moves if any one of them is left
out. The last is easy to work out and is seldom done.

Leave out each gauge in turn, work out the valley depth again, and write down the largest
change. If the answer hardly moves, the network is sound for this purpose. If it leaps when one
gauge is dropped, then the whole estimate rests on that gauge, and it would be wise to visit it
and see what the hedge is doing.

> The figure is the easy part. The sentence after it, the one that says how far to trust it,
> is where the work shows.

The notes end where they began, with one jar in one garden. Everything built on top of it, the
months and the normals and the maps of whole countries, inherits its faults, and no arithmetic
done later can take them away. That is the best argument there is for walking out every morning
at nine and reading it properly.

## Questions

1. Leave out the Ridge gauge from [](#tab:shares) and share its area equally among the others.
   What is the new depth for the valley?
2. A thunderstorm crosses the valley and only the Farm gauge records it. What would you want to
   know before using the reading?
3. Give one purpose for which the plain average is good enough, and one for which it is not.
