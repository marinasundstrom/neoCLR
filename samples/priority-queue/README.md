# Serve higher priorities first

The [sample](Main.rvn) uses `Comparer.Create<int>` to order work by descending
priority. The queue compares priorities by calling `right.CompareTo(left)`.
For priorities 1, 10 and 5, it dequeues the items in this order:

```text
urgent
follow-up
routine
```
