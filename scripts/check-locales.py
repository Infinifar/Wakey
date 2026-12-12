"""Check resource coverage and Android printf arguments without an SDK."""
from pathlib import Path
import re
import xml.etree.ElementTree as ET

main = Path(__file__).resolve().parents[1] / "apps/android/app/src/main"
res = main / "res"
langs = [entry.attrib["{http://schemas.android.com/apk/res/android}name"]
         for entry in ET.parse(res / "xml/locales_config.xml").getroot()]
language = next(main.glob("java/**/settings/Language.kt")).read_text()
assert '"%s".split' % " ".join(langs) in language, "Language picker differs from localeConfig"


def strings(tag):
    suffix = {"en": "", "zh-Hans": "-zh", "zh-Hant": "-b+zh+Hant"}.get(tag, "-" + tag)
    doc = ET.parse(res / ("values" + suffix) / "strings.xml")
    result = {}
    for key in doc.findall("string"):
        name = key.attrib["name"]
        assert name not in result and key.text.strip(), (tag, name)
        result[name] = sorted(re.findall(r"%\d+\$[ds]", key.text))
    return result


base = strings("en")
for tag in langs:
    actual = strings(tag)
    assert actual == base, (tag, {k for k in base.keys() | actual.keys() if base.get(k) != actual.get(k)})
print(f"{len(base)} strings checked across {len(langs)} locales")
