# All configurations, twice, so that the spread between two runs can be seen.
export PYTHONDONTWRITEBYTECODE=1
for round in 1 2; do
  for mask in 0 1 3 7 15 23 31; do python measure.py app $mask 5 | sed "s/^/round $round /"; cp results/fixes-$mask.json results/round$round-fixes-$mask.json; done
  python measure.py reference 5 | sed "s/^/round $round /"; cp results/reference.json results/round$round-reference.json
done
