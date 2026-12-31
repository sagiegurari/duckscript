```sh
var = date_format timestamp_ms format
```

Formats the provided timestamp (milliseconds from January 1, 1970 UTC, as returned by current_time) as a string in UTC, using a chrono strftime style format (for example %Y-%m-%d %H:%M:%S).

### Parameters

* The timestamp in milliseconds (may be negative for dates before 1970)
* The format string (quote it if it contains spaces)

### Return Value

The formatted date and time string in UTC.

### Examples

```sh
result = date_format 1700000000000 "%Y-%m-%d %H:%M:%S"
assert_eq ${result} "2023-11-14 22:13:20"
```
