```sh
handle = split_limit text delimiter limit
```

Splits the provided text based on the provided delimiter and returns a handle
to the created array with the split values. At most `limit` values are
returned; the last value contains the rest of the text unsplit.
The limit must be at least 1.

### Parameters

* The text to split
* The delimiter to split by (must not be empty)
* The maximum number of values to return

### Return Value

A handle to the values array. An error is returned for an empty delimiter or
a limit which is not a number of at least 1.

### Examples

```sh
handle = split_limit "a,b,c,d" "," 2

len = array_length ${handle}
assert_eq ${len} 2

value = array_pop ${handle}
assert_eq ${value} "b,c,d"
value = array_pop ${handle}
assert_eq ${value} a

release ${handle}
```
