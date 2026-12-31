```sh
handle = array_slice handle start [end]
```

Returns a handle to a new array holding the elements of the provided array
from the start index (inclusive) to the end index (exclusive). If the end
index is not provided, the slice goes to the end of the array. Negative
indexes count from the end of the array (-1 is the last element). Indexes
outside the array bounds are clamped, so an out of range slice may be empty.
The original array is not modified.

### Parameters

* The array handle.
* The start index (inclusive).
* Optional end index (exclusive).

### Return Value

A handle to the new sliced array.

### Examples

```sh
handle = array a b c d
sliced = array_slice ${handle} 1 3
first_element = array_get ${sliced} 0
assert_eq ${first_element} b

last_two = array_slice ${handle} -2
first_element = array_get ${last_two} 0
assert_eq ${first_element} c
```
