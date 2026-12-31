```sh
var = repeat text count
```

Returns the text repeated the provided number of times.

### Parameters

* The text to repeat
* The number of times to repeat it (maximum 100000, and the total repeated
  text length must not be bigger than 1000000)

### Return Value

The repeated text. An error is returned for a non numeric or negative count,
or a count or total length bigger than the maximum values.

### Examples

```sh
repeated = repeat ab 3
assert_eq ${repeated} "ababab"
```
