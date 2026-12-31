```sh
var = date_parse text format
```

Parses the provided text using a chrono strftime style format (for example %Y-%m-%d %H:%M:%S) and returns the timestamp in milliseconds from January 1, 1970 UTC.

The value is taken as UTC unless the format includes a timezone offset (for example %:z), in which case it is converted to UTC. If the format has no time part, midnight UTC at the start of that date is returned.

### Parameters

* The text to parse (quote it if it contains spaces)
* The format string (quote it if it contains spaces)

### Return Value

The timestamp in milliseconds.

### Examples

```sh
result = date_parse "2023-11-14 22:13:20" "%Y-%m-%d %H:%M:%S"
assert_eq ${result} 1700000000000

result = date_parse 2023-11-14 %Y-%m-%d
assert_eq ${result} 1699920000000
```
