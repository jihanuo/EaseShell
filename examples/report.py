"""Create a small new report in the same directory as this example."""
import csv
from pathlib import Path

folder = Path(__file__).resolve().parent
with (folder / "sample.csv").open(encoding="utf-8", newline="") as source:
    rows = list(csv.DictReader(source))
total = sum(int(row["requests"]) for row in rows)
summary = f"{len(rows)} rows · {total} requests"
with (folder / "report.txt").open("x", encoding="utf-8") as result:
    print(summary, file=result)
print(summary)
