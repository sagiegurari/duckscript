```sh
output = semver_bump version major|minor|patch
```

Returns a new semver value with the requested component incremented.<br>
Bumping the major version resets the minor and patch versions to 0, and bumping the minor version resets the patch version to 0.<br>
Any pre-release and build metadata is removed from the returned value.

### Parameters

* The semver value to bump
* The component to bump: major, minor or patch

### Return Value

The bumped semver value.

### Examples

```sh
version = semver_bump 1.2.3 major
assert_eq ${version} 2.0.0

version = semver_bump 1.2.3 minor
assert_eq ${version} 1.3.0

version = semver_bump 1.2.3-alpha+build patch
assert_eq ${version} 1.2.4
```
