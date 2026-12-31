```sh
var = pad_end text length
var = pad_end text length pad_char
```

Pads the end of the text with the pad character (a space by default) until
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
padded = pad_end 42 5 0
assert_eq ${padded} "42000"

padded = pad_end "hi" 4
assert_eq ${padded} "hi  "
```
