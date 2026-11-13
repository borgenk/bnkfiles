# Vendored Unicode Character Database

The UCD data files the grapheme tables are generated from, pinned to one
Unicode version and committed so a build (and a table regeneration) never
touches the network. Everything here is verbatim from the Unicode Consortium's
public files, redistributed under the Unicode Terms of Use their headers cite.

**Version: 18.0.0**

| File | Property used |
| --- | --- |
| `GraphemeBreakProperty.txt` | Grapheme_Cluster_Break |
| `emoji-data.txt` | Extended_Pictographic (rule GB11) |
| `DerivedCoreProperties.txt` | Indic_Conjunct_Break (rule GB9c) |
| `GraphemeBreakTest.txt` | the official UAX #29 conformance suite, run by a test in `grapheme.rs` |

The first three feed `src/platform/grapheme_tables.rs`.

## Refreshing on a Unicode bump

1. Fetch the four files from `https://www.unicode.org/Public/<version>/ucd/`
   (note the `auxiliary/` and `emoji/` subpaths), or copy them from the
   distribution's `unicode-character-database` package under
   `/usr/share/unicode/`.
2. `make tables` regenerates the committed table. It is deterministic and
   offline.
3. `make test`: the conformance test over `GraphemeBreakTest.txt` must pass.
