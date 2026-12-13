# Submit an app

Start from the build steps in the README. One pull request should add one app or update a named app. Use a short title that is unique across the catalog. Keep it stable when releasing a new version. Include a plain-language description of what the app actually decodes or measures.

Set `github` in `[package.metadata.clearwave]` to the author’s GitHub login without the @ sign. Check that the generated profile link credits the correct account. Increase the package version when updating an app.

Attach a screenshot, key map, build size and a reproducible test. For a decoder include a small synthetic signal, a negative case and any hardware limits. Clearly separate emulation from reception on a device. Document licenses and any settings written to storage.

Maintainers review native code, build scripts, dependencies, assets, hardware access and EXIT behavior. Never submit radio backups or personal captures. The site builds from the merged main branch. A title collision can overwrite an installed app, so catalog checks reject duplicates.
