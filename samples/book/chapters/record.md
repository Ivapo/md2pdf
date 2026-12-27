# Reading a Daily Record

A record is a list of dates and depths. It looks like the plainest document there is, and
most of the mistakes made with rainfall are made while reading one. The figures are few,
the columns are neat, and nothing on the page says what the observer was unsure about. This
chapter is about the questions to ask of a record before any sum is taken.

The most useful habit is to read the whole page before using any line of it. A record has a
texture: runs of dry days, wet spells of three or four days, a storm every so often. After a
few years of pages from one place, a wrong entry looks wrong before anyone can say why.

## The day a reading belongs to

Gauges are read in the morning, usually at nine. The water in the bottle fell at some time in
the twenty-four hours before, and most of those hours belong to the day before. So the
reading is written against yesterday's date. The practice is sensible, nearly universal, and
the source of more confusion than any other in the subject.

Suppose one observer follows the rule and another, a few miles away, writes each reading
against the day it was taken. Their totals for the year agree. Their totals for each month
nearly agree. Their daily figures disagree completely, because every storm in one record
arrives a day late in the other. Anyone who compares the two days by day will conclude that
the weather at one place has nothing to do with the weather at the other.

The cure is to check before comparing. Slide one record a day forward, then a day back, and
see which position makes the storms line up. If a shift of one day improves the match a great
deal, the dates are the trouble and not the rain.

## Gaps, zeros and traces

Three different things can look alike on the page. A *zero* means that the gauge was read and
was empty. A *gap* means that it was not read. A *trace* means that some rain fell and it was
too little to measure. A good record keeps the three apart; a hurried one leaves the space
blank for all of them.

- A gap that is taken for a zero makes the month too dry.
- A trace that is taken for a zero loses a wet day, though it loses almost no water.
- A zero that is taken for a gap invites somebody to fill it in, which makes the month too
  wet.

After a gap comes a further trap. If nobody read the gauge from Friday to Monday, the bottle
on Monday holds three days of rain. An honest observer writes one figure against the three
days together. A less careful one writes it against Sunday, and a wet weekend becomes a storm.

The largest daily fall in a long record deserves suspicion for exactly this reason. In one
collection of village records, nearly a third of the yearly maxima were the sum of several
days written as one [@holt2007].

## Checking a record by machine

Some checks are dull enough to be left to a program. The one in [](#lst:check) reads a list of
days and reports three things: dates that are missing, depths that cannot be right, and long
runs of the same value, which usually mean that somebody filled a page from memory.

```python
from datetime import timedelta

def check(record, limit=150.0, run=4):
    """Yield a note for each doubtful entry."""
    days = sorted(record)
    repeated = 1
    for before, day in zip(days, days[1:]):
        if day - before > timedelta(days=1):
            yield day, "days missing before this one"
        if not 0 <= record[day] <= limit:
            yield day, "depth out of range"
        same = record[day] == record[before] != 0
        repeated = repeated + 1 if same else 1
        if repeated == run:
            yield day, "the same depth, day after day"
```

: A first pass over a daily record. It reports and changes nothing. {#lst:check}

The program corrects nothing, and that is deliberate. A program that repairs a record hides
the fact that a repair was needed. The note it prints should send a person back to the page,
where there is often a remark in the margin that explains everything: *gauge frozen*, *away
until Tuesday*, *cow*.

## The month and the year

Daily figures are too uneven to compare by eye, so they are gathered into months.
[](#tab:months) gives two years from one gauge. The yearly totals differ by less than a tenth,
and hardly any month is like the same month in the other year.

| Month     | First year (mm) | Second year (mm) |
| :-------- | --------------: | ---------------: |
| January   |              82 |               41 |
| February  |              35 |               77 |
| March     |              58 |               60 |
| April     |              44 |               19 |
| May       |              51 |               66 |
| June      |              29 |               73 |
| July      |              63 |               38 |
| August    |              47 |               92 |
| September |              70 |               54 |
| October   |              96 |               61 |
| November  |              88 |              104 |
| December  |              79 |               70 |
| Year      |             742 |              755 |

: Monthly depths from one gauge in two years. {#tab:months}

It is tempting to call the first June dry. Dry compared with what? A single year gives no
answer, and neither do two. The usual practice is to average each month over thirty years and
to call that the normal. The choice of thirty is a matter of agreement and not of nature:
long enough to smooth out the odd wet spring, and short enough that the climate has not moved
too far underneath it.

The average of the monthly depths $p_1, \dots, p_n$ is the familiar

$$
\bar{p} = \frac{1}{n} \sum_{i=1}^{n} p_i
$$ {#eq:mean}

and for rain it needs handling with care. Rainfall cannot be less than nothing, but it can be
very much more than usual, so a few great storms pull the average upward. Most months fall
below the average given by [](#eq:mean). A gardener who expects the average every month will
be disappointed more often than not.

## When the gauge moves

Long records are rarely the work of one person at one spot. Observers retire, gardens are
sold, and the gauge goes to a neighbour. If the new place is more open to the wind than the
old one, the record drops by a few parts in a hundred on the day of the move, and it stays
down. Read as a whole, it seems to show a drier climate.

There is a well-tried way to find such a break. Take the record under suspicion and the
average of several others nearby. Add up each of them year by year, and draw one running
total against the other. If nothing has changed, the points lie on a straight line. If the
gauge has moved, the line bends, and the year of the bend is the year to look up in the
letters.

What makes the method work is that weather is shared and accidents are not. A wet year is wet
for every gauge in the district, so it moves both totals together and the line stays
straight. A new fence beside one gauge touches only that one. The method would fail if every
gauge in the district were moved in the same year, and there are places where exactly that has
happened.

## Questions

1. A gauge was not read on the 11th or the 12th, and 24 millimetres was found on the 13th.
   Write the entry in a way that no later reader can misunderstand.
2. Work out the average monthly depth in the first year of [](#tab:months). How many months
   fall below it?
3. Two records match badly day by day and well month by month. Name two causes, and say how
   you would tell them apart.
