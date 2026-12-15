#!/usr/bin/env python3
"""Extract one regular file from an upstream source archive without unpacking it."""

from __future__ import annotations

import sys
import tarfile
from pathlib import Path, PurePosixPath


def main() -> None:
    if len(sys.argv) != 4:
        raise SystemExit(
            f"Usage: {Path(sys.argv[0]).name} ARCHIVE.tar.gz SOURCE-PATH OUTPUT"
        )

    archive_path = Path(sys.argv[1])
    source_path = PurePosixPath(sys.argv[2])
    output_path = Path(sys.argv[3])
    if source_path.is_absolute() or not source_path.parts or ".." in source_path.parts:
        raise SystemExit("source path must be a safe relative archive path")

    try:
        with tarfile.open(archive_path, mode="r:gz") as archive:
            matches = [
                member
                for member in archive.getmembers()
                if PurePosixPath(member.name).parts[-len(source_path.parts) :]
                == source_path.parts
            ]
            if len(matches) != 1:
                raise SystemExit(
                    f"expected exactly one archive member ending in {source_path}, "
                    f"found {len(matches)}"
                )
            member = matches[0]
            if not member.isfile():
                raise SystemExit(f"archive member is not a regular file: {member.name}")
            source = archive.extractfile(member)
            if source is None:
                raise SystemExit(f"could not read archive member: {member.name}")
            output_path.parent.mkdir(parents=True, exist_ok=True)
            with source, output_path.open("wb") as destination:
                while chunk := source.read(1024 * 1024):
                    destination.write(chunk)
    except (OSError, tarfile.TarError) as error:
        raise SystemExit(f"could not read upstream source archive: {error}") from error

    print(f"Extracted {source_path} from {archive_path}")


if __name__ == "__main__":
    main()
