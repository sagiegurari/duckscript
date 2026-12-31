```sh
var = pad_start text length
var = pad_start text length pad_char
```

Pads the start of the text with the pad character (a space by default) until
it reaches the provided length. The length is counted in characters.
If the text is already at least the provided length, it is returned unchanged.

### Parameters

* The text to pad
* The target length (maximum 1000000)
* Optional single pad character

### Return Value

The padded text. An error is returned for a non numeric or negative length,
a length bigger than the maximum, or a pad value which is not a single
character.

### Examples

```sh
padded = pad_start 42 5 0
assert_eq ${padded} "00042"

padded = pad_start "hi" 4
assert_eq ${padded} "  hi"
```
