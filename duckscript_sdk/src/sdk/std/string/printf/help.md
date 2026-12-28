```sh
var = printf format [args]*
```

Formats text using printf style placeholders and returns the result.
Supported placeholders: %s (string), %d/%i (integer), %f (float, optional
precision such as %.2f) and %% (literal percent).

### Parameters

The format string followed by the values to insert.

### Return Value

The formatted text.

### Examples

```sh
text = printf "name=%s age=%d score=%.1f" duck 5 9.26
assert_eq ${text} "name=duck age=5 score=9.3"
```
