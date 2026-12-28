# Neo.Humanizer

Use `Ordinalize` when displaying an integer position in a list or ranking.

```raven
import Neo.Humanizer.*
import System.Globalization.*

let second = 2.Ordinalize()                    // "2nd"
let third = 3.Ordinalize(Culture.SwedishSweden) // "3:e"
```

The parameterless overload uses invariant digits and English suffixes. Pass a culture for localized digits and ordinal rules. English gives `11th` and `21st`. Swedish gives `11:e` and `21:a`. Signed integers keep their sign. Cultures without a supported suffix rule display the localized integer alone.

## Spell numbers and positions

| Code | Invariant English | Swedish (`Culture.SwedishSweden`) |
| --- | --- | --- |
| `42.ToWords(culture)` | forty-two | fyrtiotvå |
| `42.ToOrdinalWords(culture)` | forty-second | fyrtioandra |
| `42.Ordinalize(culture)` | 42nd | 42:a |

Both word methods accept the full signed `int` range. Omit the culture for invariant English. British English includes “and” in readings such as “one hundred and one”. US and invariant English use “one hundred one”. Swedish uses standalone `ett` and the ordinal forms `första` and `andra`. Other languages receive the localized decimal digits. [Runnable number words sample](../../samples/humanizer/) · [Swedish CLDR spellout rules](https://github.com/unicode-org/cldr/blob/main/common/rbnf/sv.xml)

## Let the translation choose the form

Pass `HumanizedInteger(position)` as the argument to a localizer or to `String.Format`. The argument stores the signed integer. Each placeholder selects a representation using the culture supplied at formatting time.

| Placeholder | Result for 2 in English | Result for 2 in Swedish |
| --- | --- | --- |
| `{0:ordinal}` | 2nd | 2:a |
| `{0:words}` | two | två |
| `{0:ordinal-words}` | second | andra |

The three names are case-sensitive. Ordinary integer placeholders such as `{0}` and `{0:D3}` still work. In the [ranking sample](../../samples/humanizer/), English selects `ordinal` and Swedish selects `ordinal-words` for the same resource key.

Include `--with-humanizer` when building the native library bundle. The [consumer tests](tests/Main.rvn) exercise the extensions through a compiled library.

The name follows Humanizer's distinction between numeric ordinals, cardinal words and ordinal words. The suffix rules follow CLDR's English and Swedish ordinal categories. [Humanizer number scenarios](https://humanizr.net/docs/scenarios/numbers-in-words-and-ordinals/) · [CLDR language rules](https://www.unicode.org/cldr/charts/49/supplemental/language_plural_rules.html)
