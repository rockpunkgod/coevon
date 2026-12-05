"""Extract selected tracked application files from the pinned original reference commit."""
import io
import os
from pathlib import Path
import subprocess
import zipfile

ROOT = Path(os.environ.get("ARCHMAP_ORACLE_BASELINE_REPO", Path(__file__).resolve().parents[2]))
BASELINE = "b18fd981d5b47a020278aa76faea88d86f025dfa"


def extract_original(directory, paths):
    directory = directory.resolve()
    archive = subprocess.check_output(["git", "archive", "--format=zip", BASELINE, *paths], cwd=ROOT)
    with zipfile.ZipFile(io.BytesIO(archive)) as original:
        for entry in original.infolist():
            if not (directory / entry.filename).resolve().is_relative_to(directory):
                raise ValueError(f"archive entry exceeds test project: {entry.filename}")
        original.extractall(directory)

