```sh
var = date_add timestamp_ms amount unit
```

Adds the provided amount of time to the provided timestamp (milliseconds from January 1, 1970 UTC, as returned by current_time) and returns the new timestamp in milliseconds. The amount may be negative to subtract time.

### Parameters

* The timestamp in milliseconds (may be negative for dates before 1970)
* The amount to add (may be negative)
* The unit, one of: ms, seconds, minutes, hours, days, weeks

### Return Value

The new timestamp in milliseconds.

### Examples

```sh
result = date_add 1700000000000 1 days
assert_eq ${result} 1700086400000

result = date_add 1700000000000 -2 hours
assert_eq ${result} 1699992800000
```
