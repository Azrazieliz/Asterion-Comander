"""Provision the cellular identity on the owner Windows worker."""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from asterion_remote.cellular_ingress import main

if __name__ == "__main__":
    main()
