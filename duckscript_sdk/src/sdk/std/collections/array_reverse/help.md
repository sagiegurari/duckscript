```sh
var = array_reverse handle
```

Reverses an existing array in place.

### Parameters

* The array handle.

### Return Value

True if the array was reversed.

### Examples

```sh
handle = array 1 2 3
array_reverse ${handle}
first_element = array_get ${handle} 0
assert_eq ${first_element} 3
```
