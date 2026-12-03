#!/usr/bin/env python3
"""Build offline catalog fixtures from a NUDL raw catalog ZIP. No network."""
import json
import re
import sys
import zipfile
from pathlib import Path

FIELDS = ("brand", "destPath", "dvcName", "engDvcName", "engVclName",
          "mcode", "mediaType", "modelNames", "platformCode", "swVers",
          "vclName", "releaseDate")

def sanitize(source):
    result = {}
    with zipfile.ZipFile(source) as archive:
        for member in archive.infolist():
            match = re.fullmatch(r"(kia|hyundai|genesis)-([A-Z]{2})\.json",
                                 Path(member.filename).name)
            if not match:
                continue
            key = "-".join(match.groups())
            if key in result:
                raise ValueError("Duplicate catalog: " + key)
            if not member.file_size:
                result[key] = None
                continue
            raw = json.loads(archive.read(member))
            result[key] = [{k: car[k] for k in FIELDS if k in car}
                           for car in raw["cars"]]
    return result

if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit("Usage: python tools/catalog_fixture.py INPUT.zip OUTPUT.json")
    data = sanitize(sys.argv[1])
    Path(sys.argv[2]).write_text(json.dumps(data, ensure_ascii=False,
        indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(sum(len(v) for v in data.values() if v is not None), "catalog entries")
