set shell := ["bash", "-euo", "pipefail", "-c"]

default: check

# Verify all relative markdown links resolve to existing files
check:
    #!/usr/bin/env python3
    import pathlib, re, sys
    root = pathlib.Path(".")
    link_re = re.compile(r"\[[^\]]*\]\(([^)]+)\)")
    errors = []
    for md in sorted(root.rglob("*.md")):
        text = re.sub(r"```.*?```", "", md.read_text(), flags=re.S)
        for target in link_re.findall(text):
            if target.startswith(("http://", "https://", "mailto:", "#")):
                continue
            path = target.split("#", 1)[0]
            if path and not (md.parent / path).resolve().exists():
                errors.append(f"{md}: broken link -> {target}")
    if errors:
        sys.stderr.write("\n".join(errors) + "\n")
        sys.exit(1)
    print("All relative markdown links valid.")
