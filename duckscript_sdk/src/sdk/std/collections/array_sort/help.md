```sh
var = array_sort [--numeric] [--desc] handle
```

Sorts an existing array in place. By default values are compared as text;
with --numeric they are compared as numbers. With --desc the order is reversed.

### Parameters

The array handle, optionally preceded by --numeric and/or --desc flags.

### Return Value

True if the array was sorted.

### Examples

```sh
handle = array 3 1 10 2
array_sort --numeric ${handle}
first_element = array_get ${handle} 0
assert_eq ${first_element} 1
```
