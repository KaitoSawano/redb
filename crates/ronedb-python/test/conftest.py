# Copyright (c) 2021 Christopher Berner
# Copyright (c) 2026-present, Aldianokto

from __future__ import annotations

from pathlib import Path

import pytest


@pytest.fixture
def tmp_db_path(tmp_path: Path) -> Path:
    return tmp_path / "test.ronedb"
