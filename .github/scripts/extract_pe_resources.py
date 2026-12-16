#!/usr/bin/env python3
"""Extract all PE resources from MouseInc.exe into Out/ with metadata."""
import pefile, json, hashlib, os, sys, pathlib

src = sys.argv[1] if len(sys.argv) > 1 else "Sample/MouseInc.exe"
outdir = pathlib.Path(sys.argv[2] if len(sys.argv) > 2 else "Out")
outdir.mkdir(parents=True, exist_ok=True)

pe = pefile.PE(src, fast_load=True)
pe.parse_data_directories(directories=[pefile.DIRECTORY_ENTRY["IMAGE_DIRECTORY_ENTRY_RESOURCE"]])

meta = []
for entry in pe.DIRECTORY_ENTRY_RESOURCE.entries:
    tname = str(entry.name) if entry.name else pefile.RESOURCE_TYPE.get(entry.struct.Id, entry.struct.Id)
    for e2 in entry.directory.entries:
        nname = str(e2.name) if e2.name else e2.struct.Id
        for e3 in e2.directory.entries:
            lang = e3.struct.Id
            d = e3.data.struct
            data = pe.get_data(d.OffsetToData, d.Size)
            safe_t = str(tname).replace(" ", "_").replace("/", "_")
            safe_n = str(nname).replace(" ", "_").replace("/", "_")
            fn = f"{safe_t}__{safe_n}__{lang}.bin"
            (outdir / fn).write_bytes(data)
            meta.append({
                "type": tname, "name": nname, "lang": lang,
                "size": len(data), "sha256": hashlib.sha256(data).hexdigest(),
                "offset": d.OffsetToData, "file": fn,
            })
            print(f"RES {tname}/{nname} lang={lang} size={len(data)} -> {fn}")

(outdir / "resources.json").write_text(json.dumps(meta, ensure_ascii=False, indent=2), encoding="utf-8")
print(f"TOTAL_RESOURCES={len(meta)}")

# Also dump the official DEFAULT json with a friendly name
for m in meta:
    if m["type"] == "JSON" and str(m["name"]).upper() == "DEFAULT":
        data = (outdir / m["file"]).read_bytes()
        (outdir / "DEFAULT_OFFICIAL.json").write_bytes(data)
        print(f"DEFAULT_OFFICIAL_WRITTEN bytes={len(data)} sha256={m['sha256']}")
