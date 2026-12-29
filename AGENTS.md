# Rhythm Market contributor notes

The current product is a browser maker with a standalone offline edition. Both editions use the same Rust analyzer, Canvas player and scoring code.

- Read web/README.md for the build, tests and packaging steps. Edit web/, assets/ and src/analysis/ before rebuilding dist/web/. Keep the shipped files in sync.
- Use generated calibration signals in automated tests. Never commit personal audio, exported games, credentials or local configuration.
- Keep the MIT attribution, third-party notices, local processing, consent screen, tutorial and supported controls intact unless the owner requests a specific change.
- Check the diff for unrelated files. Keep media on the media branch. Do not force-push, publish a release or change deployment settings unless asked.
