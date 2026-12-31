```sh
handle = array_map handle --uppercase
handle = array_map handle --lowercase
handle = array_map handle --trim
handle = array_map handle --prefix text
handle = array_map handle --suffix text
```

Returns a handle to a new array holding the elements of the provided array
after applying the given transform to each element. The original array is
not modified.

### Parameters

* The array handle.
* One transform: --uppercase, --lowercase or --trim, or --prefix / --suffix
  followed by the text to add to each element.

### Return Value

A handle to the new mapped array.

### Examples

```sh
handle = array apple banana
mapped = array_map ${handle} --uppercase
first_element = array_get ${mapped} 0
assert_eq ${first_element} APPLE
```
