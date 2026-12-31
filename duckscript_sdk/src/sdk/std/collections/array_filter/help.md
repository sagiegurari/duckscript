```sh
handle = array_filter handle --contains text
handle = array_filter handle --equals text
handle = array_filter handle --starts_with text
handle = array_filter handle --ends_with text
handle = array_filter handle --not_empty
handle = array_filter handle --empty
```

Returns a handle to a new array holding only the elements of the provided
array which match the given predicate. The original array is not modified.

### Parameters

* The array handle.
* One predicate: --contains, --equals, --starts_with or --ends_with followed
  by the text to match, or --not_empty / --empty to match on empty values.

### Return Value

A handle to the new filtered array.

### Examples

```sh
handle = array apple banana apricot
filtered = array_filter ${handle} --starts_with ap
first_element = array_get ${filtered} 0
assert_eq ${first_element} apple
```
