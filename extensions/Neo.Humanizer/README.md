# Neo.Humanizer

Use `Ordinalize` when displaying an integer position in a list or ranking.

```raven
import Neo.Humanizer.*
import System.Globalization.*

let second = 2.Ordinalize()                    // "2nd"
let third = 3.Ordinalize(Culture.SwedishSweden) // "3:e"
```

The parameterless overload uses invariant digits and English suffixes. Pass a culture for localized digits and ordinal rules. English gives `11th` and `21st`. Swedish gives `11:e` and `21:a`. Signed integers keep their sign. Cultures without a supported suffix rule display the localized integer alone.

Include `--with-humanizer` when building the native library bundle. The [consumer tests](tests/Main.rvn) exercise the extensions through a compiled library.

The name follows Humanizer's distinction between numeric ordinals, cardinal words and ordinal words. The suffix rules follow CLDR's English and Swedish ordinal categories. [Humanizer number scenarios](https://humanizr.net/docs/scenarios/numbers-in-words-and-ordinals/) · [CLDR language rules](https://www.unicode.org/cldr/charts/49/supplemental/language_plural_rules.html)
